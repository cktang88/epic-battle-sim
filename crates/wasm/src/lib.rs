//! WASM bridge with raw C-ABI exports. JS writes the scenario JSON into
//! WASM memory, then reads render buffers as zero-copy Float32Array views.

use battlesim::dots::Dots;
use battlesim::World;
use std::cell::RefCell;

struct State {
    w: World,
    dots: Option<Dots>,
    rbuf: Vec<f32>,
    dbuf: Vec<f32>,
    fbuf: Vec<f32>,
    ebuf: Vec<f32>,
    text: Vec<u8>,
    events_sent: usize,
}

thread_local! {
    static ST: RefCell<Option<State>> = const { RefCell::new(None) };
    static IN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static DEM: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// the lattice render buffer (render_lattice)
    static LBUF: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
}

/// Buffer for the scenario's elevation file (`map.dem`), which JS fetches next to the scenario and
/// writes here before `sim_load`; call with 0 for a scenario without one.
#[no_mangle]
pub extern "C" fn dem_alloc(len: usize) -> *mut u8 {
    DEM.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn input_alloc(len: usize) -> *mut u8 {
    IN.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}

/// Build a world from the JSON in the input buffer. Returns 0 ok, else error text available via text_ptr.
#[no_mangle]
pub extern "C" fn sim_load(seed: u32, dot_budget: u32) -> i32 {
    let src = IN.with(|b| String::from_utf8_lossy(&b.borrow()).to_string());
    let sc = battlesim::scenario::Scenario::parse(&src);
    let sc = sc.and_then(|mut sc| {
        if let Some(d) = sc.map.dem.as_mut() {
            DEM.with(|b| d.attach(&b.borrow()))?;
        }
        Ok(sc)
    });
    let res = sc.and_then(|sc| World::new(sc, if seed == 0 { None } else { Some(seed as u64) }));
    match res {
        Ok(mut w) => {
            // the viewer always runs the cell lattice (docs/design/lattice.md phase 1: the sim reads
            // nothing back from it, so the battle is the CLI's): the men are drawn where their cells are
            if w.tun.lattice_k <= 0.0 {
                w.tun.lattice_k = 1.0;
                w.lattice_init();
            }
            let dots = if dot_budget > 0 { Some(Dots::new(&w, dot_budget as usize)) } else { None };
            ST.with(|s| *s.borrow_mut() = Some(State { w, dots, rbuf: vec![], dbuf: vec![], fbuf: vec![], ebuf: vec![], text: vec![], events_sent: 0 }));
            0
        }
        Err(e) => {
            ST.with(|s| {
                *s.borrow_mut() = None;
            });
            IN.with(|b| *b.borrow_mut() = e.into_bytes());
            1
        }
    }
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    ST.with(|s| s.borrow_mut().as_mut().map(f))
}

/// Advance `secs` of simulated time; dots are updated once per call (render rate).
#[no_mangle]
pub extern "C" fn sim_advance(secs: f32) -> f32 {
    with(|st| {
        let t0 = st.w.t;
        st.w.advance(secs);
        let el = (st.w.t - t0).max(st.w.dt);
        if let Some(d) = st.dots.as_mut() {
            // integrate dots in sub-steps of <= 2s for stability
            let n = (el / 2.0).ceil().clamp(1.0, 8.0) as usize;
            for _ in 0..n {
                d.update(&st.w, el / n as f32);
            }
        }
        st.w.t
    })
    .unwrap_or(-1.0)
}

#[no_mangle]
pub extern "C" fn sim_time() -> f32 {
    with(|st| st.w.t).unwrap_or(0.0)
}
#[no_mangle]
pub extern "C" fn sim_ended() -> i32 {
    with(|st| st.w.ended as i32).unwrap_or(1)
}

#[no_mangle]
pub extern "C" fn render_elements() -> *const f32 {
    with(|st| {
        st.w.render_buffer(&mut st.rbuf);
        st.rbuf.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}
#[no_mangle]
pub extern "C" fn render_elements_len() -> usize {
    with(|st| st.rbuf.len()).unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn render_stride() -> usize {
    battlesim::RENDER_STRIDE
}

/// The cell lattice: battlesim::lattice::LATTICE_STRIDE floats per cell (x, y, facing, cell front,
/// cell depth, element, row | col << 8, live).
#[no_mangle]
pub extern "C" fn render_lattice() -> *const f32 {
    with(|st| LBUF.with(|b| {
        let mut b = b.borrow_mut();
        st.w.lattice_render(&mut b);
        b.as_ptr()
    }))
    .unwrap_or(std::ptr::null())
}
#[no_mangle]
pub extern "C" fn render_lattice_len() -> usize {
    with(|_| LBUF.with(|b| b.borrow().len())).unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn lattice_stride() -> usize {
    battlesim::lattice::LATTICE_STRIDE
}

#[no_mangle]
pub extern "C" fn render_dots() -> *const f32 {
    with(|st| {
        if let Some(d) = &st.dots {
            d.render(&st.w, &mut st.dbuf);
        }
        st.dbuf.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}
#[no_mangle]
pub extern "C" fn render_dots_len() -> usize {
    with(|st| st.dbuf.len()).unwrap_or(0)
}
/// Element index of each dot in `render_dots` order (same filter), so the viewer can colour dots per unit.
#[no_mangle]
pub extern "C" fn render_dot_els() -> *const f32 {
    with(|st| {
        st.ebuf.clear();
        if let Some(d) = &st.dots {
            for (di, &el) in d.el.iter().enumerate() {
                if d.alive[di] && st.w.els[el as usize].present {
                    st.ebuf.push(el as f32);
                }
            }
        }
        st.ebuf.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}
#[no_mangle]
pub extern "C" fn render_fallen() -> *const f32 {
    with(|st| {
        st.fbuf.clear();
        if let Some(d) = &st.dots {
            for (p, s) in &d.fallen {
                st.fbuf.extend_from_slice(&[p.x, p.y, *s as f32]);
            }
        }
        st.fbuf.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}
#[no_mangle]
pub extern "C" fn render_fallen_len() -> usize {
    with(|st| st.fbuf.len()).unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn men_per_dot() -> f32 {
    with(|st| st.dots.as_ref().map(|d| d.men_per_dot).unwrap_or(0.0)).unwrap_or(0.0)
}

fn put_text(st: &mut State, s: String) -> *const u8 {
    st.text = s.into_bytes();
    st.text.as_ptr()
}

/// Static metadata JSON: sides, commands (tree), element names/types, formations, terrain grid info.
#[no_mangle]
pub extern "C" fn meta_json() -> *const u8 {
    with(|st| {
        let w = &st.w;
        let sides: Vec<_> = w.sides.iter().map(|s| serde_json::json!({"id": s.id, "name": s.name, "color": s.color})).collect();
        let cmds: Vec<_> = w
            .cmds
            .iter()
            .map(|c| serde_json::json!({"id": c.id, "name": c.name, "echelon": c.echelon, "side": c.side, "parent": c.parent, "depth": c.depth,
                "leader": c.leader.as_ref().map(|l| l.spec.name.clone())}))
            .collect();
        // read-only unit-type fields for the viewer's symbols (kind, skirmisher, weapon ids)
        let els: Vec<_> = w
            .els
            .iter()
            .map(|e| {
                let ut = &w.reg.unit_types[e.ut];
                let wpn: Vec<&str> = ut.weapons.iter().map(|s| s.weapon.as_str()).collect();
                serde_json::json!({"name": e.name, "type": ut.name, "cmd": e.cmd, "men0": e.men0, "ut": ut.id, "kind": format!("{:?}", ut.kind),
                    "skirm": ut.skirmisher, "wpn": wpn, "reach": ut.reach})
            })
            .collect();
        let forms: Vec<_> = w.reg.formations.iter().map(|f| f.id.clone()).collect();
        let terr: Vec<_> = w.terrain.defs.iter().map(|t| serde_json::json!({"id": t.id, "color": t.color})).collect();
        let zones: Vec<_> = w.zones.iter().map(|z| { let (lo, hi) = z.shape.bbox(); serde_json::json!({"id": z.id, "bbox": [lo.x, lo.y, hi.x, hi.y]}) }).collect();
        let j = serde_json::json!({"name": w.name, "width": w.terrain.width, "height": w.terrain.height, "cell": w.terrain.cell, "gw": w.terrain.w, "gh": w.terrain.h,
            "start": w.start_clock_s, "duration": w.duration, "dt": w.dt, "sides": sides, "cmds": cmds, "els": els, "formations": forms, "terrain": terr, "zones": zones});
        let s = j.to_string();
        put_text(st, s)
    })
    .unwrap_or(std::ptr::null())
}
#[no_mangle]
pub extern "C" fn text_len() -> usize {
    with(|st| st.text.len()).unwrap_or(IN.with(|b| b.borrow().len()))
}
#[no_mangle]
pub extern "C" fn error_ptr() -> *const u8 {
    IN.with(|b| b.borrow().as_ptr())
}

/// Terrain kinds (u8 per cell) and elevation (f32 per cell).
#[no_mangle]
pub extern "C" fn terrain_kinds() -> *const u8 {
    with(|st| st.w.terrain.kind.as_ptr()).unwrap_or(std::ptr::null())
}
#[no_mangle]
pub extern "C" fn terrain_elev() -> *const f32 {
    with(|st| st.w.terrain.elev.as_ptr()).unwrap_or(std::ptr::null())
}

/// New events since last call, as JSON array.
#[no_mangle]
pub extern "C" fn events_json() -> *const u8 {
    with(|st| {
        let evs: Vec<_> = st.w.events[st.events_sent..].iter().map(|e| serde_json::json!({"t": e.t, "kind": e.kind, "side": e.side, "cmd": e.cmd, "el": e.el, "text": e.text})).collect();
        st.events_sent = st.w.events.len();
        let s = serde_json::Value::Array(evs).to_string();
        put_text(st, s)
    })
    .unwrap_or(std::ptr::null())
}

/// Summary + checkpoint results JSON.
#[no_mangle]
pub extern "C" fn summary_json() -> *const u8 {
    with(|st| {
        let s = serde_json::json!({"summary": st.w.summary(), "checks": st.w.evaluate(), "clock": st.w.clock_str(st.w.t)}).to_string();
        put_text(st, s)
    })
    .unwrap_or(std::ptr::null())
}

/// Element detail JSON for the inspector.
#[no_mangle]
pub extern "C" fn element_json(i: u32) -> *const u8 {
    with(|st| {
        let w = &st.w;
        let s = match w.els.get(i as usize) {
            Some(e) => {
                let leader = w.cmds[e.cmd].leader.as_ref().map(|l| format!("{}{}", l.spec.name, if !l.alive { " (killed)" } else if l.fled { " (fled)" } else { "" }));
                let target = e.target.map(|t| w.els[t as usize].name.clone());
                serde_json::json!({"name": e.name, "type": w.reg.unit_types[e.ut].name, "cmd": w.cmds[e.cmd].name, "leader": leader,
                "men": e.men, "men0": e.men0, "killed": e.killed, "wounded": e.wounded, "captured": e.captured,
                "morale": e.morale, "cohesion": e.cohesion, "fatigue": e.fatigue, "suppression": e.suppression, "blown": e.blown,
                "state": format!("{:?}", e.state), "mode": format!("{:?}", e.mode), "act": format!("{:?}", e.act),
                "formation": w.reg.formations[e.form].id, "quality": e.quality, "experience": e.experience, "discipline": e.discipline,
                "ammo": e.ammo, "target": target, "loss_rate": e.loss_rate})
                .to_string()
            }
            None => "{}".into(),
        };
        put_text(st, s)
    })
    .unwrap_or(std::ptr::null())
}
