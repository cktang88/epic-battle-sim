//! Fidelity instrumentation: who fought whom and when (engagement history per command pair, for
//! `engagement` keyframes). Logged while the battle runs and only read by checkpoint evaluation;
//! nothing here feeds back into the simulation.

use crate::scenario::{Cmds, EngState};
use crate::world::World;
use std::collections::HashMap;

/// One minute of contact between two (leaf) commands. `m` is the history index (the minute that
/// ends at `hist.t[m]`), `mask` bits: 1 melee contact; 2 shot lo -> hi; 4 shot hi -> lo; 8 / 16 lo
/// struck on its flank / rear; 32 / 64 hi struck on its flank / rear. `t0` is the first contact
/// time in the minute, `w` the summed contact width (metres x ticks).
#[derive(Clone, Copy, Debug, Default)]
pub struct EngMin {
    pub m: u32,
    pub mask: u8,
    pub t0: f32,
    pub w: f32,
}
#[derive(Clone, Debug, Default)]
pub struct FidLog {
    /// (shooter, target) element pairs hit by fire or artillery this tick (combat::apply_hit)
    pub fire_tick: Vec<(u32, u32)>,
    /// (lo cmd, hi cmd) -> the minutes they were in contact, in order
    pub pairs: HashMap<(u16, u16), Vec<EngMin>>,
}

impl FidLog {
    fn note(&mut self, key: (u16, u16), m: u32, mask: u8, t: f32, w: f32) {
        let v = self.pairs.entry(key).or_default();
        match v.last_mut() {
            Some(l) if l.m == m => {
                l.mask |= mask;
                l.w += w;
            }
            _ => v.push(EngMin { m, mask, t0: t, w }),
        }
    }
}

impl World {
    /// Every tick, after the combat phases: log the contacts and hits of the tick against the
    /// coming history minute.
    pub fn fid_tick(&mut self) {
        let mi = self.hist.t.len() as u32;
        let t = self.t;
        let mut notes: Vec<((u16, u16), u8, f32)> = Vec::new();
        for (i, e) in self.els.iter().enumerate() {
            if e.contacts.is_empty() || !e.active() {
                continue;
            }
            for &(j, asp) in &e.contacts {
                let o = &self.els[j as usize];
                if o.side == e.side {
                    continue;
                }
                let (ci, cj) = (e.cmd as u16, o.cmd as u16);
                // each touching pair is seen from both bodies: half the width each time
                let w: f32 = 0.5 * e.contact_w.iter().filter(|c| c.0 == j).map(|c| c.2).sum::<f32>();
                let lo_is_i = ci <= cj;
                let key = if lo_is_i { (ci, cj) } else { (cj, ci) };
                let mut mask = 1u8;
                if asp == 1 {
                    mask |= if lo_is_i { 8 } else { 32 };
                } else if asp == 2 {
                    mask |= if lo_is_i { 16 } else { 64 };
                }
                let _ = i;
                notes.push((key, mask, w));
            }
        }
        let fire = std::mem::take(&mut self.fid.fire_tick);
        for (s, g) in fire {
            let (a, b) = (&self.els[s as usize], &self.els[g as usize]);
            if a.side == b.side {
                continue;
            }
            let (cs, cg) = (a.cmd as u16, b.cmd as u16);
            if cs <= cg {
                notes.push(((cs, cg), 2, 0.0));
            } else {
                notes.push(((cg, cs), 4, 0.0));
            }
        }
        for (key, mask, w) in notes {
            self.fid.note(key, mi, mask, t, w);
        }
    }

    /// The leaf commands (those elements belong to) of a list of commands, as a mask over `cmds`.
    fn leaf_mask(&self, ids: &Cmds) -> Vec<bool> {
        let mut m = vec![false; self.cmds.len()];
        for id in ids.ids() {
            if let Some(&c) = self.cmd_ix.get(id) {
                m[c] = true;
                for &e in &self.cmds[c].all_elements {
                    m[self.els[e].cmd] = true;
                }
            }
        }
        m
    }

    /// Per history minute: whether the groups `a` and `b` touched (or shot, per `mode`) in that
    /// minute, and the first contact time in it.
    pub fn engagement_series(&self, a: &Cmds, b: &Cmds, mode: Option<&str>, on: Option<&str>) -> (Vec<bool>, Vec<f32>) {
        let n = self.hist.t.len().max(1);
        let (ma, mb) = (self.leaf_mask(a), self.leaf_mask(b));
        let mut raw = vec![false; n];
        let mut t0 = vec![f32::MAX; n];
        for (&(lo, hi), mins) in &self.fid.pairs {
            let (lo, hi) = (lo as usize, hi as usize);
            let a_lo = ma[lo] && mb[hi];
            let a_hi = ma[hi] && mb[lo];
            if !a_lo && !a_hi {
                continue;
            }
            // the faces of b: hi when a is lo
            let (fl, rr) = if a_lo { (32u8, 64u8) } else { (8u8, 16u8) };
            for em in mins {
                let melee = em.mask & 1 != 0;
                let fire = em.mask & 6 != 0;
                let mut ok = match mode.unwrap_or("melee") {
                    "missile" => fire,
                    "any" => melee || fire,
                    _ => melee,
                };
                if ok {
                    if let Some(f) = on {
                        let bits = match f {
                            "flank" => fl,
                            "rear" => rr,
                            _ => fl | rr,
                        };
                        ok = em.mask & bits != 0;
                    }
                }
                if ok {
                    let m = (em.m as usize).min(n - 1);
                    raw[m] = true;
                    t0[m] = t0[m].min(em.t0);
                }
            }
        }
        (raw, t0)
    }

    /// Score an engagement keyframe: (pass, z, what was measured).
    #[allow(clippy::too_many_arguments)]
    pub fn engagement_check(&self, a: &Cmds, b: &Cmds, state: EngState, from: &Option<String>, to: &Option<String>, at: &Option<String>, sd: f32, mode: &Option<String>, on: &Option<String>) -> (bool, f32, String) {
        let n = self.hist.t.len();
        if n == 0 {
            return (false, 4.0, "no history".into());
        }
        let (raw, t0) = self.engagement_series(a, b, mode.as_deref(), on.as_deref());
        // a lull (the engine's bout_lull_s is 90 s) is still the same fight: engaged when touched in
        // the last 3 minutes
        const HOLD: usize = 3;
        let eng: Vec<bool> = (0..n).map(|m| (m.saturating_sub(HOLD)..=m).any(|k| raw[k])).collect();
        let tp = |s: &Option<String>, d: f32| s.as_ref().map(|x| self.parse_t(x)).unwrap_or(d);
        let (fa, fb) = (tp(from, 0.0), tp(to, self.duration));
        let sd = sd.max(1.0);
        let first_any = (0..n).find(|&m| raw[m]).map(|m| t0[m]);
        let fc = first_any.map(|t| self.clock_str(t)).unwrap_or_else(|| "never".into());
        let win: Vec<usize> = (0..n).filter(|&m| self.hist.t[m] >= fa - 1.0 && self.hist.t[m] <= fb + 1.0).collect();
        let span = format!("{}-{}", self.clock_str(fa), self.clock_str(fb));
        match state {
            EngState::Engaged => {
                let l = win.len().max(1) as f32;
                let k = win.iter().filter(|&&m| eng[m]).count() as f32;
                let miss = if k >= l {
                    0.0
                } else if k > 0.0 {
                    l - k
                } else {
                    // nearest contact outside the window, in minutes
                    let g = (0..n).filter(|&m| eng[m]).map(|m| ((fa - self.hist.t[m]).max(self.hist.t[m] - fb).max(0.0)) / 60.0).fold(f32::MAX, f32::min);
                    if g == f32::MAX {
                        f32::MAX
                    } else {
                        l + g
                    }
                };
                let z = (miss / sd).min(4.0);
                (z <= 1.0, z, format!("engaged {:.0}/{:.0} min of {} (first contact {})", k, l, span, fc))
            }
            EngState::NotEngaged => {
                let k = win.iter().filter(|&&m| raw[m]).count() as f32;
                let z = (k / sd).min(4.0);
                let first_in = win.iter().find(|&&m| raw[m]).map(|&m| self.clock_str(t0[m])).unwrap_or_else(|| "-".into());
                (z <= 1.0, z, format!("in contact {:.0} min of {} (first at {})", k, span, first_in))
            }
            EngState::FirstContact => {
                let ta = tp(at, fa);
                let first = (0..n).find(|&m| raw[m] && self.hist.t[m] >= fa - 1.0 && self.hist.t[m] <= fb + 61.0).map(|m| t0[m]);
                let (miss, s) = match first {
                    Some(t1) => ((t1 - ta).abs() / 60.0, format!("first contact {} (expected {})", self.clock_str(t1), self.clock_str(ta))),
                    None => (((self.duration - ta) / 60.0).max(3.0 * sd), format!("no contact in {} (expected {})", span, self.clock_str(ta))),
                };
                let z = (miss / sd).min(4.0);
                (z <= 1.0, z, s)
            }
        }
    }
}
