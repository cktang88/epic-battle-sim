//! The cell lattice (docs/design/lattice.md): every body is a lattice of cells (drill sub-units: a
//! file-group of a few files x the ranks of one depth band) held to their slots in the body's
//! formation by bonds, kept apart from other bodies' cells by contact, and off impassable ground.
//!
//! Phase 1 (`lattice_k` 1): the slots follow the body's frame (the box the march moves: the ordered
//! move) and the engine reads nothing back, so a run is identical with the switch on or off; the
//! viewer draws the men placed by the cells and the audit measures the cells' lines.
//!
//! Integrator: position-based dynamics (Muller et al. 2007), stable at the engine's 2 s tick:
//! predict toward the slot at no more than the cells' pace, then K sweeps of bond and contact
//! projections, then velocity from the displacement. Arrays are flat (SoA) and each body's cells
//! contiguous, for the cache and the WASM viewer.

use crate::data::Kind;
use crate::fmath::DetMath;
use crate::geom::V2;
use crate::world::{World, NSEG};

mod spacing;

/// Men in a foot cell: half a maniple (a century, Polybius 6.24 [S]) or half a company (a section
/// of the Reglement 1791 / a half-company of Dundas 1792 [S]); lattice.md 2.1.
pub const MEN_FOOT: f32 = 60.0;
/// Men in a horse cell: a turma (Polybius 6.25 [S]), half an ile of 64 [S].
pub const MEN_HORSE: f32 = 30.0;
/// Most cells across the front and in depth of one body (perf bound, lattice.md 4) [U].
pub const MAX_NU: usize = 24;
pub const MAX_NV: usize = 4;
/// Constraint sweeps per tick [U]; time constant of re-dressing at full drill x cohesion [U].
const SWEEPS: usize = 4;
const CONTACT_SWEEPS: usize = 6;
const TAU_S: f32 = 2.0;
/// (lattice_k 3) Formed friends' cells overlapping by less than this are left to the lattice step,
/// whose contact sweeps and hard pass part them within the tick (to 0.01 m) without moving the
/// frames; deeper, the cells are squeezed between bodies (a line of maniples closed up, Cannae s4:
/// the hard pass's 16 rounds end with 0.02-0.1 m left) and the bodies give way, to touching
/// (movement.rs give_way, phys.rs resolve_friend_overlaps). It is the invariant's deadlock
/// tolerance (phys.rs `check_invariants`, g < -0.02 held for STUCK_S) [U, numerical].
pub const CELL_SETTLE: f32 = 0.02;
const F_FORMED: u8 = 1;
const F_BEAST: u8 = 2;
const F_OCC: u8 = 4;
const F_RELIEF: u8 = 8;

/// Refine the most promising ground between the half-metre probes below.
/// A formed line meeting a riverbank can leave only a few centimetres of
/// room. Keep every candidate on passable ground and within one probe.
fn refine_loose_gap(origin: V2, mut depth: f32, sample: impl Fn(V2) -> Option<f32>) -> (V2, f32) {
    let mut at = origin;
    let mut step = 0.25;
    while step >= 0.005 && depth > 0.005 {
        let centre = at;
        for k in 0..8 {
            let q = centre + V2::from_bearing(k as f32 * std::f32::consts::FRAC_PI_4) * step;
            if let Some(d) = sample(q) {
                if d < depth {
                    (at, depth) = (q, d);
                }
            }
        }
        step *= 0.5;
    }
    (at, depth)
}

#[derive(Clone, Copy, Default)]
struct Klisis {
    // The command marks a quarter turn for this tick. A transposed cell's
    // reference front then persists for subsequent ticks of this formation.
    sign: i8,
    front: f32,
    form: usize,
}

#[derive(Default, Clone)]
pub struct Lattice {
    /// per cell
    pub px: Vec<f32>,
    pub py: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub fa: Vec<f32>,
    pub col: Vec<u8>,
    pub row: Vec<u8>,
    /// per body: first cell, cell count, cells across and in depth this tick, cell front and depth
    /// (m), the cell front the body was cut into (m), whether its cells stood last tick
    pub start: Vec<u32>,
    pub n: Vec<u16>,
    pub nu: Vec<u8>,
    pub nv: Vec<u8>,
    pub cw: Vec<f32>,
    pub cd: Vec<f32>,
    pub cw0: Vec<f32>,
    klisis: Vec<Klisis>,
    pub live: Vec<bool>,
    /// (lattice_k 3) per body: the frame position the cells' translation stands for (moves made
    /// on the cells by `cell_move` advance it; a move of the frame made any other way is the
    /// difference to `pos`, carried to the cells at the next cell move or tick), and the frame
    /// position at the last lattice tick
    pub fpx: Vec<f32>,
    pub fpy: Vec<f32>,
    pub lpx: Vec<f32>,
    pub lpy: Vec<f32>,
    /// scratch: slot targets, previous positions, cell -> body, contact pairs, hash
    sx: Vec<f32>,
    sy: Vec<f32>,
    fx: Vec<f32>,
    fy: Vec<f32>,
    /// fx, fy are from_bearing(fa) of the cells as they stand (set in lattice_step after the
    /// slots; cleared whenever the slots set fa)
    fx_ok: bool,
    qx: Vec<f32>,
    qy: Vec<f32>,
    ox: Vec<f32>,
    oy: Vec<f32>,
    el: Vec<u32>,
    pairs: Vec<(u32, u32)>,
    bonds: Vec<(u32, u32, f32, u32)>,
}

// A moving friend gives way to a stationary one. Terrain holds have
// priority: never give a blocked cell a positive correction weight.
fn give_way(marching: &[bool], i: usize, j: usize, wa: f32, wb: f32) -> (f32, f32) {
    if wa > 0.0 && wb > 0.0 && !marching.is_empty() && marching[i] != marching[j] {
        if marching[i] { (wa, 0.0) } else { (0.0, wb) }
    } else {
        (wa, wb)
    }
}

impl Lattice {
    /// A bond constrains centre distance. A sideways slip can satisfy it
    /// while two ranks occupy the same ground. Include neighbouring cells
    /// from the same formed body in the contact-only sweeps, before external
    /// contacts so that a stationary neighbour still holds its ground.
    fn internal_pairs(&mut self, formed: &[bool]) {
        for (i, &solid) in formed.iter().enumerate() {
            if !solid || self.n[i] < 2 {
                continue;
            }
            let start = self.start[i] as usize;
            let end = start + self.n[i] as usize;
            // Two circumscribed discs, with the same extra metre as
            // external contacts for displacements during the sweeps.
            let reach = (self.cw[i] * self.cw[i] + self.cd[i] * self.cd[i]).sqrt() + 1.0;
            for a in start..end {
                for b in a + 1..end {
                    if (self.pos(a) - self.pos(b)).len2() <= reach * reach {
                        self.pairs.push((a as u32, b as u32));
                    }
                }
            }
        }
    }

    #[inline]
    fn forward(&self, c: usize) -> V2 {
        if self.fx_ok && self.fx.len() == self.fa.len() {
            V2::new(self.fx[c], self.fy[c])
        } else {
            V2::from_bearing(self.fa[c])
        }
    }

    pub fn cells(&self) -> usize {
        self.px.len()
    }
    #[inline]
    pub fn pos(&self, c: usize) -> V2 {
        V2::new(self.px[c], self.py[c])
    }
}

/// `lattice_bpairs`'s bodies' centres and reach and each body's partners as found (`off` into
/// `flat`), for the `lattice_bpairs_more` that follows it.
#[derive(Default)]
struct BpScratch {
    valid: bool,
    back: bool,
    cen: Vec<(V2, f32)>,
    flat: Vec<u32>,
    off: Vec<(u32, u32)>,
}

thread_local! {
    static BP_SCRATCH: std::cell::RefCell<BpScratch> = std::cell::RefCell::new(BpScratch::default());
}

/// A contact pair's constants for one tick (the cells' facings and sizes do not change during the
/// sweeps): the four SAT axes [ra, fa, rb, fb], the two cells' extents along them as the sweeps and
/// the enemy re-projection each compute them, and the pair's weights before the ground hold. Worked
/// out once instead of once a sweep, with the same expressions: the same bits.
struct PairK {
    ax: [V2; 4],
    ext: [f32; 4],
    ext2: [f32; 4],
    wa: f32,
    wb: f32,
    enemy: bool,
}

/// The pairs' constants (see PairK), in the order of `l.pairs`.
#[allow(clippy::too_many_arguments)]
fn pair_k(l: &Lattice, out: &mut Vec<PairK>, k3: bool, lcore: &[f32], flags: &[u8], imass: &[f32], marching: &[bool], side: &[u8]) {
    out.clear();
    for &(a, b) in &l.pairs {
        let (a, b) = (a as usize, b as usize);
        let (i, j) = (l.el[a] as usize, l.el[b] as usize);
        let (fa, fb) = (V2::new(l.fx[a], l.fy[a]), V2::new(l.fx[b], l.fy[b]));
        let (ra, rb) = (fa.perp(), fb.perp());
        let (hua, hva, hub, hvb) = (0.5 * l.cw[i], 0.5 * l.cd[i], 0.5 * l.cw[j], 0.5 * l.cd[j]);
        let (li, lj) = (k3 && lcore[i] > 0.0 && flags[j] & F_FORMED != 0, k3 && lcore[j] > 0.0 && flags[i] & F_FORMED != 0);
        let (hua, hva) = if li { (hua * lcore[i], hva * lcore[i]) } else { (hua, hva) };
        let (hub, hvb) = if lj { (hub * lcore[j], hvb * lcore[j]) } else { (hub, hvb) };
        let axs = [ra, fa, rb, fb];
        let mut ext = [0.0f32; 4];
        let mut ext2 = [0.0f32; 4];
        for (k, ax) in axs.iter().enumerate() {
            ext[k] = hua * ax.dot(ra).abs() + hva * ax.dot(fa).abs() + hub * ax.dot(rb).abs() + hvb * ax.dot(fb).abs();
            ext2[k] = 0.5 * (l.cw[i] * ax.dot(ra).abs() + l.cd[i] * ax.dot(fa).abs() + l.cw[j] * ax.dot(rb).abs() + l.cd[j] * ax.dot(fb).abs());
        }
        let (wa, wb) = (imass[i], imass[j]);
        let (wa, wb) = if li { (wa, 0.0) } else if lj { (0.0, wb) } else { (wa, wb) };
        let (wa, wb) = if k3 && side[i] == side[j] && marching[i] != marching[j] {
            if marching[i] { (wa, 0.0) } else { (0.0, wb) }
        } else {
            (wa, wb)
        };
        out.push(PairK { ax: axs, ext, ext2, wa, wb, enemy: side[i] != side[j] });
    }
}

/// A sheared bond can be in tension even when the ranks already touch.
/// Both cells move by `corr` in opposite directions, so each can close
/// at most half the free distance. Preserve the sideways correction.
fn limit_axial_tension(d: V2, corr: V2, axis: V2, size: f32) -> V2 {
    let room = 0.5 * (d.dot(axis) - size).max(0.0);
    let excess = corr.dot(axis) - room;
    if excess > 0.0 { corr - axis * excess } else { corr }
}

/// The box (min x, min y, max x, max y) of body j's cells where they stand.
#[inline]
fn cells_box(l: &Lattice, j: usize) -> [f32; 4] {
    let s0 = l.start[j] as usize;
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for c in s0..s0 + l.n[j] as usize {
        b[0] = b[0].min(l.px[c]);
        b[1] = b[1].min(l.py[c]);
        b[2] = b[2].max(l.px[c]);
        b[3] = b[3].max(l.py[c]);
    }
    b
}

/// Whether (x, y) stands farther than m outside the box b on x or on y.
#[inline]
fn far_box(b: &[f32; 4], x: f32, y: f32, m: f32) -> bool {
    x < b[0] - m || x > b[2] + m || y < b[1] - m || y > b[3] + m
}

impl World {
    /// Cut every body into its cells (lattice.md 2.1) and stand them on their slots.
    pub fn lattice_init(&mut self) {
        let mut l = Lattice::default();
        for i in 0..self.els.len() {
            let (nu, nv, cw) = self.lattice_shape(i);
            l.start.push(l.px.len() as u32);
            let n = nu * nv;
            l.n.push(n as u16);
            l.nu.push(nu as u8);
            l.nv.push(nv as u8);
            l.cw.push(cw);
            l.cd.push(1.0);
            l.cw0.push(cw);
            l.live.push(false);
            let p0 = self.els[i].pos;
            l.fpx.push(p0.x);
            l.fpy.push(p0.y);
            l.lpx.push(p0.x);
            l.lpy.push(p0.y);
            for _ in 0..n {
                l.px.push(0.0);
                l.py.push(0.0);
                l.vx.push(0.0);
                l.vy.push(0.0);
                l.fa.push(0.0);
                l.col.push(0);
                l.row.push(0);
                l.el.push(i as u32);
            }
        }
        let nc = l.px.len();
        l.sx = vec![0.0; nc];
        l.fx = vec![0.0; nc];
        l.fy = vec![0.0; nc];
        l.sy = vec![0.0; nc];
        l.ox = vec![0.0; nc];
        l.oy = vec![0.0; nc];
        self.lat = l;
        self.lattice_slots();
        let l = &mut self.lat;
        for c in 0..l.px.len() {
            l.px[c] = l.sx[c];
            l.py[c] = l.sy[c];
        }
    }

    /// Cells across, in depth, and the cell front (m) of body i from its men, ranks and frontage
    /// per man (lattice.md 2.1).
    fn lattice_shape(&self, i: usize) -> (usize, usize, f32) {
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let w = e.width.max(0.5);
        if f.elem_w > 0.0 && matches!(e.kind, Kind::Elephant | Kind::Chariot) || matches!(e.kind, Kind::Artillery | Kind::Engine | Kind::Vehicle) {
            // beasts, cars, guns: a cell per stretch of at least 20 m of front [U]
            let nu = ((w / 20.0).round() as usize).clamp(1, MAX_NU);
            return (nu, 1, w / nu as f32);
        }
        let ranks = e.ranks.max(1.0);
        let band = f.melee_ranks.max(4.0);
        let nv = ((ranks / band).ceil() as usize).clamp(1, MAX_NV);
        let men_cell = if matches!(e.kind, Kind::Cavalry) || f.mounted { MEN_HORSE } else { MEN_FOOT };
        let files = (men_cell / ranks.min(band)).round().max(1.0);
        let cw = (files * f.file_w.max(0.3)).max(1.0);
        let nu = ((w / cw).round() as usize).clamp(1, MAX_NU);
        (nu, nv, cw)
    }

    /// Only a commanded quarter turn by files can transpose a block. Wait for
    /// the final facing and footprint before applying the change of identity.
    pub(crate) fn mark_klisis(&mut self, i: usize, sign: f32) {
        let l = &mut self.lat;
        if !l.live.get(i).copied().unwrap_or(false) {
            return;
        }
        if l.klisis.is_empty() {
            l.klisis.resize(l.n.len(), Klisis::default());
        }
        l.klisis[i].sign = sign as i8;
        l.klisis[i].form = self.els[i].form;
    }

    fn transpose_klisis(l: &mut Lattice, i: usize, e: &crate::world::Element) -> bool {
        let (nu, nv) = (l.nu[i] as usize, l.nv[i] as usize);
        let (s, n) = (l.start[i] as usize, l.n[i] as usize);
        let sign = l.klisis[i].sign;
        // A ragged rear row would become a ragged flank. The row-major
        // layout cannot express that without shifting occupied ground.
        if n < 2 || nu * nv != n || nu > MAX_NV || nv > MAX_NU
            || (e.width - l.cd[i] * nv as f32).abs() > 1e-3
            || (e.depth - l.cw[i] * nu as f32).abs() > 1e-3
            || e.lap_wheel.iter().any(|wing| wing[1] > 0.0)
        {
            return false;
        }
        let before = e.facing - sign as f32 * std::f32::consts::FRAC_PI_2;
        if l.fa[s..s + n].iter().any(|&f| crate::geom::wrap_angle(f - before).abs() > 1e-5) {
            return false;
        }

        // Relabel the cells where they stand. The new right-hand file axis
        // points toward the old rear on a clockwise turn. Old slot positions
        // must follow the same permutation or prediction invents a march.
        let mut old = [0.0; MAX_NU * MAX_NV];
        for field in [&mut l.px, &mut l.py, &mut l.vx, &mut l.vy, &mut l.qx, &mut l.qy] {
            old[..n].copy_from_slice(&field[s..s + n]);
            for (k, &value) in old[..n].iter().enumerate() {
                let (r, c) = (k / nu, k % nu);
                let next = if sign > 0 { (nu - 1 - c) * nv + r } else { c * nv + (nv - 1 - r) };
                field[s + next] = value;
            }
        }
        // Returning to the original grid restores its initial sizing rule.
        // Keep cw0 intact even when a shrunken body turns several times.
        let original = ((e.width / l.cw0[i]).round() as usize).clamp(1, n);
        l.klisis[i].front = if original == nv { 0.0 } else { l.cd[i] };
        true
    }

    /// Slot of every cell in its body's frame this tick (lattice.md 2.4): a grid of nu x nv re-laid
    /// from the current front, or the perimeter of a square; the front row bent by `seg`.
    fn lattice_slots(&mut self) {
        let k3 = self.tun.lattice_k >= 3.0;
        let l = &mut self.lat;
        l.fx_ok = false;
        for i in 0..self.els.len() {
            let e = &self.els[i];
            let s0 = l.start[i] as usize;
            let n = l.n[i] as usize;
            if n == 0 {
                continue;
            }
            let f = &self.reg.formations[e.form];
            let mut front = l.cw0[i];
            if let Some(k) = l.klisis.get(i).copied() {
                if !l.live[i] || !e.present || f.all_round || !f.formed_order() || e.form != k.form
                    || self.tun.klisis_k < 2.0 || (k.sign != 0 && !Self::transpose_klisis(l, i, e))
                {
                    l.klisis[i] = Klisis::default();
                } else if l.klisis[i].front > 0.0 {
                    front = l.klisis[i].front;
                }
            }
            let fwd = V2::from_bearing(e.facing);
            let right = fwd.perp();
            // (sq_rect_k, lattice_k 3) a square's cells round the perimeter of its box as it stands (w x
            // d): in the change of formation the box is a long rectangle for minutes (Waterloo s2, 73rd
            // Foot 'square' 87 x 10 m) and the cells laid on a square of side w stood far outside it
            if f.all_round && k3 && self.tun.sq_rect_k > 0.0 {
                let (w, d) = (e.width.max(1.0), e.depth.max(1.0));
                let per = 2.0 * (w + d);
                let cw = per / n as f32;
                l.nu[i] = n as u8;
                l.nv[i] = 1;
                l.cd[i] = (w.min(d) * 0.5).max(1.0).min(f.rank_d * e.ranks.max(1.0));
                let cd = l.cd[i];
                // a box shallower than a cell's front has no flank a cell could stand on: its cells
                // stand along the front and the rear only, closed along the whole width, those of
                // the rear facing out as the perimeter's do (capped at the shorter side instead, the
                // cells stood a few metres wide with the front's gaps between them)
                let two = d < cw && n >= 2;
                let nf = n.div_ceil(2);
                l.cw[i] = if two { w / nf as f32 } else { cw.min(w.min(d)) };
                for k in 0..n {
                    let s = (k as f32 + 0.5) * cw;
                    // front (w), right flank (d), rear (w), left flank (d)
                    let (u, v, fa) = if two {
                        let (kk, m) = if k < nf { (k, nf) } else { (k - nf, n - nf) };
                        let t = (kk as f32 + 0.5) * w / m as f32 - 0.5 * w;
                        if k < nf { (t, 0.5 * d - 0.5 * cd, e.facing) } else { (-t, -0.5 * d + 0.5 * cd, e.facing + std::f32::consts::PI) }
                    } else if s < w {
                        (s - 0.5 * w, 0.5 * d - 0.5 * cd, e.facing)
                    } else if s < w + d {
                        (0.5 * w - 0.5 * cd, 0.5 * d - (s - w), e.facing + std::f32::consts::FRAC_PI_2)
                    } else if s < 2.0 * w + d {
                        (0.5 * w - (s - w - d), -0.5 * d + 0.5 * cd, e.facing + std::f32::consts::PI)
                    } else {
                        (-0.5 * w + 0.5 * cd, -0.5 * d + (s - 2.0 * w - d), e.facing - std::f32::consts::FRAC_PI_2)
                    };
                    let p = e.pos + right * u + fwd * v;
                    let c = s0 + k;
                    l.sx[c] = p.x;
                    l.sy[c] = p.y;
                    l.fa[c] = fa;
                    l.col[c] = k as u8;
                    l.row[c] = 0;
                }
                continue;
            }
            if f.all_round {
                // square: the cells round the perimeter, each facing out
                let side = e.width.max(1.0);
                let per = 4.0 * side;
                let cw = per / n as f32;
                l.nu[i] = n as u8;
                l.nv[i] = 1;
                l.cw[i] = cw.min(side);
                l.cd[i] = e.depth.min(side * 0.5).max(1.0).min(f.rank_d * e.ranks.max(1.0));
                for k in 0..n {
                    let s = (k as f32 + 0.5) * cw;
                    let side_k = ((s / side) as usize).min(3);
                    let t = s - side_k as f32 * side - side * 0.5;
                    let h = side * 0.5 - l.cd[i] * 0.5;
                    let (u, v, fa) = match side_k {
                        0 => (t, h, e.facing),
                        1 => (h, -t, e.facing + std::f32::consts::FRAC_PI_2),
                        2 => (-t, -h, e.facing + std::f32::consts::PI),
                        _ => (-h, t, e.facing - std::f32::consts::FRAC_PI_2),
                    };
                    let p = e.pos + right * u + fwd * v;
                    let c = s0 + k;
                    l.sx[c] = p.x;
                    l.sy[c] = p.y;
                    l.fa[c] = fa;
                    l.col[c] = k as u8;
                    l.row[c] = 0;
                }
                continue;
            }
            let requested = ((e.width / front).round() as usize).clamp(1, n);
            // Keep an existing rear rank intact as the line narrows. Rounding
            // 20 columns down to 19 in a 40-cell line used to move two
            // cells into a third row, emptying both rear corners. Keep the
            // complete ranks and shrink their cells until another complete
            // layout fits. A change of depth or a commanded turn can re-form.
            let (across, deep) = (l.nu[i] as usize, l.nv[i] as usize);
            let nu = if k3 && f.formed_order() && l.live[i] && deep > 1 && n % requested != 0
                && across * deep == n && requested < across
                && (e.depth - deep as f32 * l.cd[i]).abs() < 1e-3
            {
                across
            } else {
                requested
            };
            let nv = n.div_ceil(nu);
            let cw = e.width.max(0.5) / nu as f32;
            let cd = e.depth.max(0.5) / nv as f32;
            l.nu[i] = nu as u8;
            l.nv[i] = nv as u8;
            l.cw[i] = cw;
            l.cd[i] = cd;
            let segw = e.width.max(0.1) / NSEG as f32;
            for k in 0..n {
                let row = k / nu;
                let in_row = if row + 1 == nv { n - row * nu } else { nu };
                let col = k % nu;
                // a short last row stands centred behind the others
                let u = (col as f32 + 0.5 + (nu - in_row) as f32 * 0.5) * cw - e.width * 0.5;
                let si = (((u + e.width * 0.5) / segw) as usize).min(NSEG - 1);
                let bend = e.seg[si].clamp(-e.depth - 15.0, e.depth);
                // (lattice_k 3) a cell is a block of files: it gives ground by the mean of the bend
                // along its own front, not by the stretch at its centre (the 3.5 m stretch at the centre of a
                // maniple's front driven in 41 m drew its whole column of cells 41 m behind its box,
                // Cannae s4 Hastati C 9, and through the principes' cells behind it)
                let bend = if k3 {
                    let (a, b) = (u - 0.5 * cw + e.width * 0.5, u + 0.5 * cw + e.width * 0.5);
                    let (mut sum, mut wt) = (0.0f32, 0.0f32);
                    for (k, v) in e.seg.iter().enumerate() {
                        let ov = ((k as f32 + 1.0) * segw).min(b) - (k as f32 * segw).max(a);
                        if ov > 0.0 {
                            sum += v * ov;
                            wt += ov;
                        }
                    }
                    if wt > 0.0 { (sum / wt).clamp(-e.depth - 15.0, e.depth) } else { bend }
                } else {
                    bend
                };
                let v = e.depth * 0.5 - (row as f32 + 0.5) * cd - bend;
                let mut p = e.pos + right * u + fwd * v;
                let mut fa = e.facing;
                // (lap_wheel_k) a cell of a wing overlapping an enemy flank wheels forward about the
                // enemy's front corner (the hinge, on my front): the file s beyond the hinge goes s
                // forward along the flank, the rank r behind my front r out from it, facing in
                if e.lap_wheel[0][1] > 0.0 || e.lap_wheel[1][1] > 0.0 {
                    for (wk, sg) in [(0usize, -1.0f32), (1, 1.0)] {
                        let [h, th] = e.lap_wheel[wk];
                        let s = sg * (u - h);
                        // (a cell is a block of files 12 m wide in a deep mass: it wheels when most
                        // of it stands beyond the hinge, its centre)
                        if th > 0.0 && s > 0.0 {
                            let r = (row as f32 + 0.5) * cd;
                            let (sn, cs) = (th.dsin(), th.dcos());
                            let (du, dv) = (sg * (s * cs + r * sn), s * sn - r * cs);
                            p = e.pos + right * (h + du) + fwd * (0.5 * e.depth + dv);
                            fa = e.facing - sg * th;
                        }
                    }
                }
                let c = s0 + k;
                l.sx[c] = p.x;
                l.sy[c] = p.y;
                l.fa[c] = fa;
                l.col[c] = col as u8;
                l.row[c] = row as u8;
            }
        }
    }

    /// One tick of the lattice (lattice.md 2.3). Reads the world, writes only `self.lat`.
    pub fn lattice_step(&mut self) {
        if self.lat.start.len() != self.els.len() {
            return;
        }
        let dt = self.dt;
        // last tick's slots: the ordered move this tick is the slot's displacement
        let l = &mut self.lat;
        l.qx.clone_from(&l.sx);
        l.qy.clone_from(&l.sy);
        self.lattice_slots();
        let nb = self.els.len();
        // a body that faces about turns its men where they stand: the rear rank becomes the front and
        // the left file the right (Caesar's third line facing about, BG 1.25 [S]), so its cells
        // take the slots of the turned frame in reverse order instead of walking through each
        // other to the far side
        {
            let l = &mut self.lat;
            for i in 0..nb {
                let (s0, n) = (l.start[i] as usize, l.n[i] as usize);
                if !l.klisis.is_empty() && std::mem::take(&mut l.klisis[i].sign) != 0 {
                    continue; // already remapped by the quarter turn
                }
                if !l.live[i] || n < 2 || (l.nu[i] as usize) * (l.nv[i] as usize) != n {
                    continue;
                }
                let (mut d_id, mut d_rev) = (0.0f32, 0.0f32);
                for k in 0..n {
                    let (c, r) = (s0 + k, s0 + n - 1 - k);
                    d_id += V2::new(l.px[c] - l.sx[c], l.py[c] - l.sy[c]).len();
                    d_rev += V2::new(l.px[r] - l.sx[c], l.py[r] - l.sy[c]).len();
                }
                if d_rev < 0.5 * d_id {
                    l.px[s0..s0 + n].reverse();
                    l.py[s0..s0 + n].reverse();
                    l.vx[s0..s0 + n].reverse();
                    l.vy[s0..s0 + n].reverse();
                    l.qx[s0..s0 + n].reverse();
                    l.qy[s0..s0 + n].reverse();
                }
            }
        }
        // per body: how fast its cells may go, how firmly they keep their slots, inverse mass
        let mut vmax = vec![0.0f32; nb];
        let mut grip = vec![0.0f32; nb];
        let mut slack = vec![0.0f32; nb];
        let mut imass = vec![0.0f32; nb];
        let mut solid_any = vec![false; nb];
        let mut flags = vec![0u8; nb];
        let mut ground_k = vec![(Kind::Infantry, false); nb];
        for i in 0..nb {
            let e = &self.els[i];
            if !e.present {
                continue;
            }
            vmax[i] = self.speed_bound(i) * 1.25;
            let order = (e.drill.max(0.2) * e.cohesion.clamp(0.05, 1.0)).min(1.5);
            grip[i] = 1.0 - (-dt * order / TAU_S).dexp();
            slack[i] = 0.1 + 0.6 * (1.0 - e.cohesion.clamp(0.0, 1.0));
            imass[i] = 1.0 / (e.men.max(1.0) / self.lat.n[i].max(1) as f32);
            flags[i] = self.lattice_flags(i);
            solid_any[i] = flags[i] & (F_OCC | F_FORMED) != 0;
            let f = &self.reg.formations[e.form];
            ground_k[i] = (e.kind, f.mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot));
        }
        let wet = self.env.wet;
        let k3 = self.tun.lattice_k >= 3.0;
        let latb: Vec<bool> = (0..nb).map(|i| k3 && self.lat_body(i)).collect();
        // (lattice_k 3) a loose body's cell against a formed friend's: its men stand on their own
        // ground only (`loose_core`), and the formed friend's ranks do not give way to them
        let lcore: Vec<f32> = (0..nb).map(|i| if k3 && self.els[i].present && self.loose_men(i) { self.loose_core(i) } else { 0.0 }).collect();
        // (lattice_k 3) a formed body whose march step moved it this tick: against a formed friend that
        // did not march, its cells take the whole of the contact (a column coming up does not shove a
        // standing line forward: Gaugamela s1, the allied hoplites' second line marched onto the first
        // line's ground and the first line, standing, was pushed 30 m by it in five minutes)
        let marching: Vec<bool> = (0..nb).map(|i| k3 && self.lat_marching(i)).collect();
        let mut l = std::mem::take(&mut self.lat);
        // 1. predict
        for i in 0..nb {
            let s0 = l.start[i] as usize;
            let n = l.n[i] as usize;
            let e = &self.els[i];
            if !e.present {
                l.live[i] = false;
                continue;
            }
            let far = (e.width + e.depth) * 2.0 + 60.0;
            for c in s0..s0 + n {
                l.ox[c] = l.px[c];
                l.oy[c] = l.py[c];
                let to = V2::new(l.sx[c] - l.px[c], l.sy[c] - l.py[c]);
                if !l.live[i] || to.len() > far {
                    // arrived, re-formed off the map, or set down by the set-up fit: on the slot
                    l.px[c] = l.sx[c];
                    l.py[c] = l.sy[c];
                    l.vx[c] = 0.0;
                    l.vy[c] = 0.0;
                    continue;
                }
                // carried by the ordered move, then re-dressing toward the slot
                let mv = V2::new(l.sx[c] - l.qx[c], l.sy[c] - l.qy[c]);
                // (lattice_k 3) less the frame's move the cells already made through cell_move
                // (displace): the wheel and the change of shape are still carried
                let mv = if k3 { mv - V2::new(l.fpx[i] - l.lpx[i], l.fpy[i] - l.lpy[i]) } else { mv };
                let mut d = mv + (to - mv) * grip[i];
                let dl = d.len();
                let cap = vmax[i] * dt;
                if dl > cap {
                    d = d * (cap / dl);
                }
                l.px[c] += d.x;
                l.py[c] += d.y;
            }
            l.live[i] = true;
        }
        // (lattice_k 3) loose men walk to their places round their formed friends' ranks, not
        // through them: the step in parts no longer than the men's own ground is deep, each held
        // off the friends' cells (a cell does not tunnel through a maniple into the line behind)
        if k3 {
            for i in 0..nb {
                if lcore[i] > 0.0 && l.live[i] {
                    self.lattice_loose_walk(&mut l, i, lcore[i], &flags);
                }
            }
        }
        // 2. contact candidates: bodies near each other (the engine's body grid, built this tick
        // before the march: + 40 m for the march and the cells' lag), then their cells
        let mut cen = vec![(V2::ZERO, 0.0f32); nb];
        for i in 0..nb {
            if !solid_any[i] || !l.live[i] {
                continue;
            }
            let s0 = l.start[i] as usize;
            let n = l.n[i] as usize;
            let mut c = V2::ZERO;
            for k in s0..s0 + n {
                c += V2::new(l.px[k], l.py[k]);
            }
            c = c * (1.0 / n as f32);
            let mut r = 0.0f32;
            for k in s0..s0 + n {
                r = r.max(c.dist(V2::new(l.px[k], l.py[k])));
            }
            cen[i] = (c, r + 0.5 * (l.cw[i] + l.cd[i]));
        }
        l.pairs.clear();
        let mut bpairs: Vec<(usize, usize)> = Vec::new();
        let mut near: Vec<u32> = Vec::new();
        for i in 0..nb {
            if !solid_any[i] || !l.live[i] {
                continue;
            }
            near.clear();
            self.grid.query(cen[i].0, cen[i].1 + 40.0, |j| near.push(j));
            for &j in &near {
                let j = j as usize;
                if j <= i || !solid_any[j] || !l.live[j] || cen[i].0.dist(cen[j].0) > cen[i].1 + cen[j].1 + 3.0 {
                    continue;
                }
                let sol = self.lattice_solid(i, j, flags[i], flags[j]);
                if !sol {
                    continue;
                }
                bpairs.push((i, j));
                let lim = 0.5 * (l.cw[i] + l.cd[i] + l.cw[j] + l.cd[j]) + 3.0;
                let (si, sj) = (l.start[i] as usize, l.start[j] as usize);
                // (a cell farther than the reach on x or y outside the box of the other body's cells meets
                // none of them: skipped; the box is kept a superset as those cells move; exact)
                let bx = cells_box(&l, j);
                for c in si..si + l.n[i] as usize {
                    if far_box(&bx, l.px[c], l.py[c], lim + 0.01) {
                        continue;
                    }
                    for o in sj..sj + l.n[j] as usize {
                        let dx = l.px[o] - l.px[c];
                        let dy = l.py[o] - l.py[c];
                        if dx * dx + dy * dy <= lim * lim {
                            l.pairs.push((c as u32, o as u32));
                        }
                    }
                }
            }
        }
        // 3. constraint sweeps
        // the bonds this tick, rest length = the two slots' distance in the formation
        l.bonds.clear();
        for i in 0..nb {
            if !l.live[i] || self.reg.formations[self.els[i].form].all_round {
                continue;
            }
            let s0 = l.start[i] as usize;
            let n = l.n[i] as usize;
            let nu = l.nu[i] as usize;
            let nv = n.div_ceil(nu);
            // a short last row stands centred: its cells bond to the cell in front of them
            let off_last = (nu * nv - n) as f32 * 0.5;
            for k in 0..n {
                let (row, col) = (k / nu, k % nu);
                let lat = if col + 1 < nu && k + 1 < n { Some(k + 1) } else { None };
                let dep = if row > 0 {
                    let off = if row + 1 == nv { off_last } else { 0.0 };
                    Some(((row - 1) * nu + ((col as f32 + off).round() as usize).min(nu - 1)).min(n - 1))
                } else {
                    None
                };
                for o in [lat, dep].into_iter().flatten() {
                    let (c, oc) = (s0 + k, s0 + o);
                    let rest = V2::new(l.sx[oc] - l.sx[c], l.sy[oc] - l.sy[c]).len().max(0.1);
                    l.bonds.push((c as u32, oc as u32, rest, i as u32));
                }
            }
        }
        for c in 0..l.px.len() {
            let f = V2::from_bearing(l.fa[c]);
            l.fx[c] = f.x;
            l.fy[c] = f.y;
        }
        l.fx_ok = l.fx.len() == l.fa.len();
        let side: Vec<u8> = self.els.iter().map(|e| e.side).collect();
        let mut pk: Vec<PairK> = Vec::new();
        pair_k(&l, &mut pk, k3, &lcore, &flags, &imass, &marching, &side);
        // (the last sweeps project contact alone, so the bonds' pull leaves no overlap behind)
        let mut held = if k3 { vec![false; l.px.len()] } else { Vec::new() };
        let (mut rx, mut ry): (Vec<f32>, Vec<f32>) = (Vec::new(), Vec::new());
        for sweep in 0..SWEEPS + CONTACT_SWEEPS {
            // (a contact-only sweep that moved no cell leaves the cells as it found them, and the
            // ground hold does nothing to unmoved cells: every later sweep would do the same, so the
            // contact alone has settled; exact)
            let mut moved = false;
            if sweep == SWEEPS {
                // off impassable ground before contact alone settles the cells
                if k3 {
                    let (ox, oy) = (l.ox.clone(), l.oy.clone());
                    self.lattice_ground_hold(&mut l, &ground_k, wet, &ox, &oy, &mut held);
                } else {
                self.lattice_ground(&mut l, &ground_k, wet);
                }
                // (lattice_k 3) the cells' pairs again, from where the bonds have put them (a cell
                // pushed through a press can end several metres from where the pairs were found)
                if k3 {
                    // (and the bodies: a body's cells drawn together by its bonds can reach a friend
                    // they were too far from to be paired when found)
                    bpairs = self.lattice_bpairs(&l, &solid_any, &flags, false);
                    self.lattice_bpairs_more(&l, &solid_any, &flags, false, &mut bpairs);
                    l.pairs.clear();
                    if self.tun.lattice_k >= 4.0 {
                        l.internal_pairs(&latb);
                    }
                    for &(i, j) in &bpairs {
                        let lim = 0.5 * (l.cw[i] + l.cd[i] + l.cw[j] + l.cd[j]) + 1.0;
                        let (si, sj) = (l.start[i] as usize, l.start[j] as usize);
                        // (a cell farther than the reach on x or y outside the box of the other body's cells meets
                        // none of them: skipped; the box is kept a superset as those cells move; exact)
                        let bx = cells_box(&l, j);
                        for c in si..si + l.n[i] as usize {
                            if far_box(&bx, l.px[c], l.py[c], lim + 0.01) {
                                continue;
                            }
                            for o in sj..sj + l.n[j] as usize {
                                let (dx, dy) = (l.px[o] - l.px[c], l.py[o] - l.py[c]);
                                if dx * dx + dy * dy <= lim * lim {
                                    l.pairs.push((c as u32, o as u32));
                                }
                            }
                        }
                    }
                    pair_k(&l, &mut pk, k3, &lcore, &flags, &imass, &marching, &side);
                }
            }
            // bonds: lateral (same row, next column) and depth (to the cell in front)
            if sweep < SWEEPS {
                for &(c, oc, rest, i) in &l.bonds {
                    let (c, oc, i) = (c as usize, oc as usize, i as usize);
                    let sl = slack[i];
                    let stiff = grip[i].max(0.3);
                    let d = V2::new(l.px[oc] - l.px[c], l.py[oc] - l.py[c]);
                    let axial = if self.tun.march_spacing_k >= 2.0 && latb[i] {
                        l.neighbour_axis(i, c, oc)
                    } else { None };
                    let corr = if let Some((axis, size)) = axial.filter(|(axis, size)| d.dot(*axis) < *size - 1e-4) {
                        // Shear must not substitute for rank depth. Open the
                        // compressed axis in place, within the step's pace.
                        let amount = (size - d.dot(axis)) * 0.5;
                        -axis * amount.min(vmax[i] * dt / SWEEPS as f32)
                    } else {
                        let dl = d.len().max(1e-4);
                        let tgt = dl.clamp(rest * (1.0 - 0.5 * sl), rest * (1.0 + sl));
                        if (tgt - dl).abs() < 1e-4 {
                            continue;
                        }
                        let pull = d * ((dl - tgt) / dl * 0.5 * stiff);
                        match axial {
                            Some((axis, size)) => limit_axial_tension(d, pull, axis, size),
                            None => pull,
                        }
                    };
                    // (lattice_k 3) loose men are drawn by their files no faster than the walk in
                    // parts: no deeper than their own ground a sweep
                    let corr = if lcore[i] > 0.0 {
                        let cap = 0.5 * l.cw[i].min(l.cd[i]) * lcore[i];
                        let cl = corr.len();
                        if cl > cap { corr * (cap / cl) } else { corr }
                    } else {
                        corr
                    };
                    l.px[c] += corr.x;
                    l.py[c] += corr.y;
                    l.px[oc] -= corr.x;
                    l.py[oc] -= corr.y;
                }
            }
            if k3 && sweep >= SWEEPS {
                rx.clone_from(&l.px);
                ry.clone_from(&l.py);
            }
            // contact: the cells' rectangles held apart along their least-overlap axis (SAT), split
            // by inverse mass, so lines touch but never cross
            for (q, &(a, b)) in l.pairs.iter().enumerate() {
                let (a, b) = (a as usize, b as usize);
                let p = &pk[q];
                let d = V2::new(l.px[b] - l.px[a], l.py[b] - l.py[a]);
                let mut best = f32::MAX;
                let mut axis = V2::ZERO;
                for k in 0..4 {
                    let ax = p.ax[k];
                    let dd = d.dot(ax);
                    let ov = p.ext[k] - dd.abs();
                    if ov <= 0.0 {
                        best = 0.0;
                        break;
                    }
                    if ov < best {
                        best = ov;
                        axis = if dd >= 0.0 { ax } else { ax * -1.0 };
                    }
                }
                if best <= 0.0 || best == f32::MAX {
                    continue;
                }
                if l.el[a] == l.el[b] {
                    if best <= CELL_SETTLE {
                        continue;
                    }
                    // For parallel blocks abreast the shortest way out of
                    // deep compression can be to stack one behind the other.
                    // Restore their frontage instead, within the pace budget.
                    let slots = V2::new(l.sx[b] - l.sx[a], l.sy[b] - l.sy[a]);
                    let right = p.ax[0];
                    let lateral = right.dot(d);
                    if l.row[a] == l.row[b] && b == a + 1 && l.fa[a] == l.fa[b]
                        && slots.dot(right) > 0.0 && lateral >= 0.0 {
                        let pace = vmax[l.el[a] as usize] * dt;
                        let deficit = p.ext[0] - lateral;
                        if deficit <= pace {
                            axis = right;
                            best = deficit;
                        }
                    }
                    // With coincident centres use the slots to break the tie.
                    // In particular the next rank belongs behind the first.
                    if d.dot(axis).abs() < 1e-4 && slots.dot(axis) < 0.0 {
                        axis = -axis;
                    }
                }
                let (wa, wb) = (p.wa, p.wb);
                // (lattice_k 3) a cell held off impassable ground does not give way: the other does
                let (wa, wb) = if k3 { (if held[a] { 0.0 } else { wa }, if held[b] { 0.0 } else { wb }) } else { (wa, wb) };
                if k3 && wa + wb <= 0.0 {
                    continue;
                }
                let ws = (wa + wb).max(1e-9);
                l.px[a] -= axis.x * best * wa / ws;
                l.py[a] -= axis.y * best * wa / ws;
                l.px[b] += axis.x * best * wb / ws;
                l.py[b] += axis.y * best * wb / ws;
                moved = true;
            }
            // (lattice_k 3) a cell the contact pushed onto impassable ground goes back to where this
            // sweep found it, and holds there
            if k3 && sweep >= SWEEPS {
                self.lattice_ground_hold(&mut l, &ground_k, wet, &rx, &ry, &mut held);
            }
            if sweep >= SWEEPS && !moved {
                break;
            }
        }
        // (lattice_k 3) formed friends' men never stand in each other's ranks: a cell the sweeps
        // leave in a friend's cell (a press from both sides the projections cannot settle) goes
        // back to where it stood before the re-dress, with the friend's, until none is left
        // (lattice_k 3) formed enemies pressed together: their cells' contact projected again on its own
        // (the bonds' pull and the friends' contact leave enemy cells in each other, realism audit
        // xcell_e), as the contact sweeps do, until no two enemy cells overlap by more than a quarter
        // metre (half the audit's 0.5 m) or 8 more sweeps
        if k3 {
            for _ in 0..8 {
                let mut any = false;
                for (q, &(a, b)) in l.pairs.iter().enumerate() {
                    let (a, b) = (a as usize, b as usize);
                    let p = &pk[q];
                    if !p.enemy {
                        continue;
                    }
                    let (i, j) = (l.el[a] as usize, l.el[b] as usize);
                    let d = V2::new(l.px[b] - l.px[a], l.py[b] - l.py[a]);
                    let mut best = f32::MAX;
                    let mut axis = V2::ZERO;
                    for k in 0..4 {
                        let ax = p.ax[k];
                        let dd = d.dot(ax);
                        let ov = p.ext2[k] - dd.abs();
                        if ov < best {
                            best = ov;
                            axis = if dd >= 0.0 { ax } else { ax * -1.0 };
                        }
                    }
                    if best <= 0.25 {
                        continue;
                    }
                    let (wa, wb) = (if held[a] { 0.0 } else { imass[i] }, if held[b] { 0.0 } else { imass[j] });
                    if wa + wb <= 0.0 {
                        continue;
                    }
                    let ws = wa + wb;
                    l.px[a] -= axis.x * best * wa / ws;
                    l.py[a] -= axis.y * best * wa / ws;
                    l.px[b] += axis.x * best * wb / ws;
                    l.py[b] += axis.y * best * wb / ws;
                    any = true;
                }
                if !any {
                    break;
                }
            }
        }
        if k3 {
            // self.lat is on loan until after the hard passes, so lat_marching()
            // would see an empty lattice. Reuse the flags gathered before take().
            // Preserve level 3's equal treatment for replay comparisons.
            let priority: &[bool] = if self.tun.lattice_k >= 4.0 { &marching } else { &[] };
            // (the bodies paired again, within reach of where their cells stood before the re-dress
            // too: a cell put back there can land in a friend never paired, Zama s2 Hastati W 5/6)
            bpairs = self.lattice_bpairs(&l, &solid_any, &flags, true);
            self.lattice_bpairs_more(&l, &solid_any, &flags, true, &mut bpairs);
            for _ in 0..16 {
                let mut any = false;
                for &(i, j) in &bpairs {
                    if !latb[i] || !latb[j] || self.els[i].side != self.els[j].side {
                        continue;
                    }
                    let lim = 0.5 * (l.cw[i] + l.cd[i] + l.cw[j] + l.cd[j]);
                    let (si, sj) = (l.start[i] as usize, l.start[j] as usize);
                    // (a cell farther than the reach on x or y outside the box of the other body's cells meets
                    // none of them: skipped; the box is kept a superset as those cells move; exact)
                    let mut bx = cells_box(&l, j);
                    for a in si..si + l.n[i] as usize {
                        if far_box(&bx, l.px[a], l.py[a], lim + 0.01) {
                            continue;
                        }
                        let mut dirty = false;
                        for b in sj..sj + l.n[j] as usize {
                            let d = V2::new(l.px[b] - l.px[a], l.py[b] - l.py[a]);
                            if d.x.abs() > lim || d.y.abs() > lim {
                                continue;
                            }
                            let (fa, fb) = (V2::new(l.fx[a], l.fy[a]), V2::new(l.fx[b], l.fy[b]));
                            let (ra, rb) = (fa.perp(), fb.perp());
                            let mut ov = f32::MAX;
                            let mut axis = V2::ZERO;
                            for ax in [ra, fa, rb, fb] {
                                let ext = 0.5 * (l.cw[i] * ax.dot(ra).abs() + l.cd[i] * ax.dot(fa).abs() + l.cw[j] * ax.dot(rb).abs() + l.cd[j] * ax.dot(fb).abs());
                                let dd = d.dot(ax);
                                if ext - dd.abs() < ov {
                                    ov = ext - dd.abs();
                                    axis = if dd >= 0.0 { ax } else { ax * -1.0 };
                                }
                            }
                            if ov > 0.01 {
                                dirty = true;
                                let mut back = false;
                                for c in [a, b] {
                                    if l.px[c] != l.ox[c] || l.py[c] != l.oy[c] {
                                        l.px[c] = l.ox[c];
                                        l.py[c] = l.oy[c];
                                        back = true;
                                    }
                                }
                                // (both already where they stood: a cell grown with its body's change
                                // of formation; the two step apart)
                                if !back {
                                    let (wa, wb) = (if held[a] { 0.0 } else { imass[i] }, if held[b] { 0.0 } else { imass[j] });
                                    // (lattice_k 3) the marching one of the two steps out, the standing one stands
                                    let (wa, wb) = give_way(priority, i, j, wa, wb);
                                    // (both held off impassable ground: the two step apart all the same,
                                    // a man's breadth onto the edge of a building rather than into a friend)
                                    let (wa, wb) = if wa + wb <= 0.0 { (imass[i], imass[j]) } else { (wa, wb) };
                                    let ws = wa + wb;
                                    if ws > 0.0 {
                                        let sh = axis * (ov + 0.005);
                                        l.px[a] -= sh.x * wa / ws;
                                        l.py[a] -= sh.y * wa / ws;
                                        l.px[b] += sh.x * wb / ws;
                                        l.py[b] += sh.y * wb / ws;
                                        l.ox[a] = l.px[a];
                                        l.oy[a] = l.py[a];
                                        l.ox[b] = l.px[b];
                                        l.oy[b] = l.py[b];
                                        any = true;
                                    }
                                } else {
                                    any = true;
                                }
                            }
                        }
                        if dirty {
                            bx = cells_box(&l, j);
                        }
                    }
                }
                if !any {
                    break;
                }
            }
            // (a squeeze of several bodies the 16 rounds leave unsettled, Cannae s4 / Thermopylae s4:
            // more rounds, on the bodies the last round moved and their pairs only)
            self.lattice_hard_more(&mut l, &bpairs, &latb, &held, &imass, priority, 64);
            // (enemies too: their cells touch, never cross)
            self.lattice_hard_all(&mut l, &bpairs, &latb, &held, &imass, priority, 32);
            // (a cell wedged between two cells of a friend that both stand held, stepping out of one
            // into the other round after round, Waterloo s3 2nd / 1st Life Guards: the nearest free ground)
            self.lattice_hard_free(&mut l, &bpairs, &latb, &held, &imass, priority, &ground_k, wet);
            self.lattice_loose_hard(&mut l, &bpairs, &lcore, &flags, &ground_k, wet, 32);
        }
        // 4. ground and velocity
        if !k3 {
        self.lattice_ground(&mut l, &ground_k, wet);
        }
        let inv_dt = 1.0 / dt.max(1e-3);
        for i in 0..nb {
            if !l.live[i] {
                continue;
            }
            let s0 = l.start[i] as usize;
            for c in s0..s0 + l.n[i] as usize {
                l.vx[c] = (l.px[c] - l.ox[c]) * inv_dt;
                l.vy[c] = (l.py[c] - l.oy[c]) * inv_dt;
            }
        }
        self.lat = l;
        if k3 {
            // (lattice_k 3) the frame is the fit of the cells: a formed body's frame moves by its
            // cells' mean offset from their slots (cells held off a friend, the ground or an enemy
            // in the re-dress are the body held), as far as its box may go (fit_frame: enemies,
            // ground, the tick's pace), and its slots with it, so the next tick does not carry the
            // cells by it again
            for i in 0..nb {
                // lattice_loose_walk holds these screens off formed friends.
                // Their frame must follow the men on either leg or a screen
                // can finish retiring or open fire while still behind a line.
                if !self.lat.live[i] || self.lat.n[i] == 0 || (!latb[i] && !self.fit_screen_frame(i)) {
                    continue;
                }
                let (s0, n) = (self.lat.start[i] as usize, self.lat.n[i] as usize);
                let mut d = V2::ZERO;
                {
                    let l = &self.lat;
                    for c in s0..s0 + n {
                        d += V2::new(l.px[c] - l.sx[c], l.py[c] - l.sy[c]);
                    }
                }
                let d = d * (1.0 / n as f32);
                if d.len() < 0.05 {
                    continue;
                }
                let m = self.fit_frame(i, d);
                // For a loose screen the cells can cancel the march entirely.
                // Next tick's steering and cavalry threat use the achieved step.
                if !latb[i] && m.len2() > 0.0 {
                    let e = &mut self.els[i];
                    if e.ph.present0 {
                        e.vel = (e.pos - e.ph.p0) * inv_dt;
                    }
                }
                let l = &mut self.lat;
                for c in s0..s0 + n {
                    l.sx[c] += m.x;
                    l.sy[c] += m.y;
                }
            }
            let l = &mut self.lat;
            for i in 0..nb {
                let p = self.els[i].pos;
                l.fpx[i] = p.x;
                l.fpy[i] = p.y;
                l.lpx[i] = p.x;
                l.lpy[i] = p.y;
            }
        }
    }

    /// (lattice_k 3) More rounds of the hard pass (lattice_step) over the body pairs `bpairs` whose
    /// bodies a round moved: a cell left in a formed friend's cell goes back to where it stood before
    /// the re-dress, or, both standing there, the two step apart (by inverse men, a cell held off
    /// impassable ground not moving). Up to `rounds`, until no cell of two friends overlaps by more
    /// than 0.01 m.
    fn lattice_hard_more(&self, l: &mut Lattice, bpairs: &[(usize, usize)], latb: &[bool], held: &[bool], imass: &[f32], priority: &[bool], rounds: usize) {
        let nb = self.els.len();
        let mut hot = vec![true; nb];
        for _ in 0..rounds {
            let mut moved = vec![false; nb];
            let mut any = false;
            for &(i, j) in bpairs {
                // (with a square formed beside a body whose cells are its body: `lat_mixed`)
                if !(hot[i] || hot[j]) || !(latb[i] || latb[j]) || !(self.formed_body(i) && self.formed_body(j)) || self.beast_body(i) || self.beast_body(j) || self.els[i].side != self.els[j].side {
                    continue;
                }
                let lim = 0.5 * (l.cw[i] + l.cd[i] + l.cw[j] + l.cd[j]);
                let (si, sj) = (l.start[i] as usize, l.start[j] as usize);
                // (a cell farther than the reach on x or y outside the box of the other body's cells meets
                // none of them: skipped; the box is kept a superset as those cells move; exact)
                let mut bx = cells_box(l, j);
                for a in si..si + l.n[i] as usize {
                    if far_box(&bx, l.px[a], l.py[a], lim + 0.01) {
                        continue;
                    }
                    let mut dirty = false;
                    for b in sj..sj + l.n[j] as usize {
                        let d = V2::new(l.px[b] - l.px[a], l.py[b] - l.py[a]);
                        if d.x.abs() > lim || d.y.abs() > lim {
                            continue;
                        }
                        let (fa, fb) = (V2::new(l.fx[a], l.fy[a]), V2::new(l.fx[b], l.fy[b]));
                        let (ra, rb) = (fa.perp(), fb.perp());
                        let mut ov = f32::MAX;
                        let mut axis = V2::ZERO;
                        for ax in [ra, fa, rb, fb] {
                            let ext = 0.5 * (l.cw[i] * ax.dot(ra).abs() + l.cd[i] * ax.dot(fa).abs() + l.cw[j] * ax.dot(rb).abs() + l.cd[j] * ax.dot(fb).abs());
                            let dd = d.dot(ax);
                            if ext - dd.abs() < ov {
                                ov = ext - dd.abs();
                                axis = if dd >= 0.0 { ax } else { ax * -1.0 };
                            }
                        }
                        if ov <= 0.01 {
                            continue;
                        }
                        dirty = true;
                        any = true;
                        moved[i] = true;
                        moved[j] = true;
                        let mut back = false;
                        for c in [a, b] {
                            if l.px[c] != l.ox[c] || l.py[c] != l.oy[c] {
                                l.px[c] = l.ox[c];
                                l.py[c] = l.oy[c];
                                back = true;
                            }
                        }
                        if !back {
                            let (wa, wb) = (if held[a] { 0.0 } else { imass[i] }, if held[b] { 0.0 } else { imass[j] });
                            // (lattice_k 3) the marching one of the two steps out, the standing one stands
                            let (wa, wb) = give_way(priority, i, j, wa, wb);
                            let (wa, wb) = if wa + wb <= 0.0 { (imass[i], imass[j]) } else { (wa, wb) };
                            let ws = wa + wb;
                            if ws > 0.0 {
                                let sh = axis * (ov + 0.005);
                                l.px[a] -= sh.x * wa / ws;
                                l.py[a] -= sh.y * wa / ws;
                                l.px[b] += sh.x * wb / ws;
                                l.py[b] += sh.y * wb / ws;
                                l.ox[a] = l.px[a];
                                l.oy[a] = l.py[a];
                                l.ox[b] = l.px[b];
                                l.oy[b] = l.py[b];
                            }
                        }
                    }
                    if dirty {
                        bx = cells_box(l, j);
                    }
                }
            }
            if !any {
                break;
            }
            hot = moved;
        }
    }

    /// (lattice_k 3) After the hard pass's rounds: a cell still in a formed friend's cell by more than
    /// 0.01 m (wedged, so that stepping out of one friend's cell along the least overlap steps it into
    /// another) goes to the nearest ground free of formed cells on both sides, searched in 16
    /// ways out to its own front plus depth twice over (as `lattice_loose_hard`); the cell held off
    /// impassable ground stays and the other moves (both free: the one of fewer men).
    #[allow(clippy::too_many_arguments)]
    fn lattice_hard_free(&self, l: &mut Lattice, bpairs: &[(usize, usize)], latb: &[bool], held: &[bool], imass: &[f32], priority: &[bool], ground_k: &[(Kind, bool)], wet: f32) {
        let (mw, mh) = (self.terrain.width, self.terrain.height);
        let bad = |p: V2, k: (Kind, bool)| p.x >= 0.0 && p.y >= 0.0 && p.x <= mw && p.y <= mh && self.terrain.move_cost(p, k.0, false, k.1, wet) >= 99.0;
        let fp: Vec<(usize, usize)> = bpairs.iter().copied().filter(|&(i, j)| latb[i] && latb[j] && self.els[i].side == self.els[j].side).collect();
        let ov_of = |l: &Lattice, a: usize, i: usize, p: V2, b: usize, j: usize| -> f32 {
            let d = V2::new(l.px[b], l.py[b]) - p;
            let lim = 0.5 * (l.cw[i] + l.cd[i] + l.cw[j] + l.cd[j]);
            if d.x.abs() > lim || d.y.abs() > lim {
                return -1.0;
            }
            let (fa, fb) = (V2::new(l.fx[a], l.fy[a]), V2::new(l.fx[b], l.fy[b]));
            let (ra, rb) = (fa.perp(), fb.perp());
            let mut ov = f32::MAX;
            for ax in [ra, fa, rb, fb] {
                let ext = 0.5 * (l.cw[i] * ax.dot(ra).abs() + l.cd[i] * ax.dot(fa).abs() + l.cw[j] * ax.dot(rb).abs() + l.cd[j] * ax.dot(fb).abs());
                ov = ov.min(ext - d.dot(ax).abs());
            }
            ov
        };
        for &(i, j) in &fp {
            let (si, sj) = (l.start[i] as usize, l.start[j] as usize);
            let lim = 0.5 * (l.cw[i] + l.cd[i] + l.cw[j] + l.cd[j]);
            // (a cell farther than the reach on x or y outside the box of the other body's cells meets
            // none of them: skipped; the box is kept a superset as those cells move; exact)
            let mut bx = cells_box(l, j);
            for a in si..si + l.n[i] as usize {
                if far_box(&bx, l.px[a], l.py[a], lim + 0.01) {
                    continue;
                }
                let mut dirty = false;
                for b in sj..sj + l.n[j] as usize {
                    if ov_of(l, a, i, V2::new(l.px[a], l.py[a]), b, j) <= 0.01 {
                        continue;
                    }
                    dirty = true;
                    // the mover: not held; both free, the cell of fewer men
                    let (c, k) = match (held[a], held[b]) {
                        (true, true) => continue,
                        (true, false) => (b, j),
                        (false, true) => (a, i),
                        (false, false) if !priority.is_empty() && priority[i] != priority[j] => if priority[i] { (a, i) } else { (b, j) },
                        _ => if imass[i] >= imass[j] { (a, i) } else { (b, j) },
                    };
                    // This is the last move after lattice_hard_all. A cell escaping a friend
                    // must clear the enemy line too (Polyb. 18.30.4). Check the cells themselves:
                    // the search can reach beyond the original pairs and a body's frame.
                    let p0 = l.pos(c);
                    let far = 2.0 * (l.cw[k] + l.cd[k]);
                    let fk = self.lattice_flags(k);
                    let mut obs: Vec<(usize, usize)> = Vec::new();
                    for (o, &live) in l.live.iter().enumerate() {
                        if !live || o == k || !self.formed_body(o) || self.beast_body(o)
                            || !self.lattice_solid(k, o, fk, self.lattice_flags(o)) {
                            continue;
                        }
                        let reach = 0.5 * (l.cw[k] + l.cd[k] + l.cw[o] + l.cd[o]);
                        if far_box(&cells_box(l, o), p0.x, p0.y, far + reach + 0.01) {
                            continue;
                        }
                        for q in l.start[o] as usize..(l.start[o] + l.n[o] as u32) as usize {
                            obs.push((q, o));
                        }
                    }
                    let worst = |l: &Lattice, p: V2| obs.iter().fold(0.0f32, |m, &(q, o)| m.max(ov_of(l, c, k, p, q, o)));
                    let mut s = 0.25f32;
                    let mut best: Option<V2> = None;
                    while s <= far && best.is_none() {
                        for d in 0..16 {
                            let q = p0 + V2::from_bearing(d as f32 * std::f32::consts::PI / 8.0) * s;
                            if worst(l, q) <= 0.005 && !bad(q, ground_k[k]) {
                                best = Some(q);
                                break;
                            }
                        }
                        s += 0.25;
                    }
                    if let Some(q) = best {
                        l.px[c] = q.x;
                        l.py[c] = q.y;
                        l.ox[c] = q.x;
                        l.oy[c] = q.y;
                    }
                }
                if dirty {
                    bx = cells_box(l, j);
                }
            }
        }
    }

    /// (lattice_k 3) The hard pass of `lattice_hard_more` over formed enemies as well as friends: a
    /// cell the contact sweeps leave inside an enemy cell (the bonds' pull or a friend's put-back
    /// carrying it there: realism audit xcell_e 0 -> 0.24 a run at k3) goes back to where it stood
    /// before the re-dress, or, both standing there, the two step apart. Up to `rounds`.
    fn lattice_hard_all(&self, l: &mut Lattice, bpairs: &[(usize, usize)], latb: &[bool], held: &[bool], imass: &[f32], priority: &[bool], rounds: usize) {
        let nb = self.els.len();
        let mut hot = vec![true; nb];
        for _ in 0..rounds {
            let mut moved = vec![false; nb];
            let mut any = false;
            for &(i, j) in bpairs {
                // (friends as `lattice_hard_more`; and enemies, both formed: men of one side are not
                // in the other's ranks; locked in the press their fronts touch, Polyb. 18.30.4)
                if !(hot[i] || hot[j]) || !(latb[i] || latb[j]) || !(self.formed_body(i) && self.formed_body(j)) || self.beast_body(i) || self.beast_body(j) {
                    continue;
                }
                let lim = 0.5 * (l.cw[i] + l.cd[i] + l.cw[j] + l.cd[j]);
                let (si, sj) = (l.start[i] as usize, l.start[j] as usize);
                // (a cell farther than the reach on x or y outside the box of the other body's cells meets
                // none of them: skipped; the box is kept a superset as those cells move; exact)
                let mut bx = cells_box(l, j);
                for a in si..si + l.n[i] as usize {
                    if far_box(&bx, l.px[a], l.py[a], lim + 0.01) {
                        continue;
                    }
                    let mut dirty = false;
                    for b in sj..sj + l.n[j] as usize {
                        let d = V2::new(l.px[b] - l.px[a], l.py[b] - l.py[a]);
                        if d.x.abs() > lim || d.y.abs() > lim {
                            continue;
                        }
                        let (fa, fb) = (V2::new(l.fx[a], l.fy[a]), V2::new(l.fx[b], l.fy[b]));
                        let (ra, rb) = (fa.perp(), fb.perp());
                        let mut ov = f32::MAX;
                        let mut axis = V2::ZERO;
                        for ax in [ra, fa, rb, fb] {
                            let ext = 0.5 * (l.cw[i] * ax.dot(ra).abs() + l.cd[i] * ax.dot(fa).abs() + l.cw[j] * ax.dot(rb).abs() + l.cd[j] * ax.dot(fb).abs());
                            let dd = d.dot(ax);
                            if ext - dd.abs() < ov {
                                ov = ext - dd.abs();
                                axis = if dd >= 0.0 { ax } else { ax * -1.0 };
                            }
                        }
                        if ov <= 0.01 {
                            continue;
                        }
                        dirty = true;
                        any = true;
                        moved[i] = true;
                        moved[j] = true;
                        let mut back = false;
                        for c in [a, b] {
                            if l.px[c] != l.ox[c] || l.py[c] != l.oy[c] {
                                l.px[c] = l.ox[c];
                                l.py[c] = l.oy[c];
                                back = true;
                            }
                        }
                        if !back {
                            let (wa, wb) = (if held[a] { 0.0 } else { imass[i] }, if held[b] { 0.0 } else { imass[j] });
                            let (wa, wb) = if self.els[i].side == self.els[j].side {
                                give_way(priority, i, j, wa, wb)
                            } else {
                                (wa, wb)
                            };
                            let (wa, wb) = if wa + wb <= 0.0 { (imass[i], imass[j]) } else { (wa, wb) };
                            let ws = wa + wb;
                            if ws > 0.0 {
                                let sh = axis * (ov + 0.005);
                                l.px[a] -= sh.x * wa / ws;
                                l.py[a] -= sh.y * wa / ws;
                                l.px[b] += sh.x * wb / ws;
                                l.py[b] += sh.y * wb / ws;
                                l.ox[a] = l.px[a];
                                l.oy[a] = l.py[a];
                                l.ox[b] = l.px[b];
                                l.oy[b] = l.py[b];
                            }
                        }
                    }
                    if dirty {
                        bx = cells_box(l, j);
                    }
                }
            }
            if !any {
                break;
            }
            hot = moved;
        }
    }
    /// (lattice_k 3) The share of a loose body's cell, front and depth alike, its men stand on when
    /// pressed among formed friends: men in loose order stand in files three or four times their own
    /// breadth and close into their own intervals to let others through (phys.rs `occ_pair`,
    /// Polybius 15.12.4), so a cell of them needs only its men's own ground, men x elem_w x elem_d
    /// (the need of `loose_room_fp`; docs/research/params/open_order_footprint.md), not its
    /// rectangle. The velites go back through the intervals of the maniples as such small groups
    /// (Polybius 3.113.1-2 [S]; Livy 30.33.3, 30.34.6 [S]).
    pub(crate) fn loose_core(&self, i: usize) -> f32 {
        let l = &self.lat;
        let e = &self.els[i];
        let f = &self.reg.formations[e.form];
        let need = e.men.max(0.0) / l.n[i].max(1) as f32 * f.elem_w * f.elem_d;
        (need / (l.cw[i] * l.cd[i]).max(1e-3)).sqrt().clamp(0.05, 1.0)
    }

    /// (lattice_k 3) Loose men's cells left in a formed friend's cells after the sweeps (pressed from
    /// both sides) step out along the least overlap, the friend's ranks standing, round by round
    /// until none overlaps by more than 0.01 m; a step onto ground its men cannot stand on is not made.
    #[allow(clippy::too_many_arguments)]
    fn lattice_loose_hard(&self, l: &mut Lattice, bpairs: &[(usize, usize)], lcore: &[f32], flags: &[u8], ground_k: &[(Kind, bool)], wet: f32, rounds: usize) {
        let (mw, mh) = (self.terrain.width, self.terrain.height);
        let bad = |p: V2, k: (Kind, bool)| p.x >= 0.0 && p.y >= 0.0 && p.x <= mw && p.y <= mh && self.terrain.move_cost(p, k.0, false, k.1, wet) >= 99.0;
        let lp: Vec<(usize, usize)> = bpairs
            .iter()
            .filter_map(|&(i, j)| {
                if lcore[i] > 0.0 && flags[j] & F_FORMED != 0 {
                    Some((i, j))
                } else if lcore[j] > 0.0 && flags[i] & F_FORMED != 0 {
                    Some((j, i))
                } else {
                    None
                }
            })
            .collect();
        if lp.is_empty() {
            return;
        }
        for _ in 0..rounds {
            let mut any = false;
            for &(i, j) in &lp {
                let (hu, hv) = (0.5 * l.cw[i] * lcore[i], 0.5 * l.cd[i] * lcore[i]);
                let (hub, hvb) = (0.5 * l.cw[j], 0.5 * l.cd[j]);
                let lim = hu + hv + hub + hvb;
                let (si, sj) = (l.start[i] as usize, l.start[j] as usize);
                for a in si..si + l.n[i] as usize {
                    for b in sj..sj + l.n[j] as usize {
                        let d = V2::new(l.px[b] - l.px[a], l.py[b] - l.py[a]);
                        if d.x.abs() > lim || d.y.abs() > lim {
                            continue;
                        }
                        let (fa, fb) = (V2::new(l.fx[a], l.fy[a]), V2::new(l.fx[b], l.fy[b]));
                        let (ra, rb) = (fa.perp(), fb.perp());
                        let mut ov = f32::MAX;
                        let mut axis = V2::ZERO;
                        for ax in [ra, fa, rb, fb] {
                            let ext = hu * ax.dot(ra).abs() + hv * ax.dot(fa).abs() + hub * ax.dot(rb).abs() + hvb * ax.dot(fb).abs();
                            let dd = d.dot(ax);
                            if ext - dd.abs() < ov {
                                ov = ext - dd.abs();
                                axis = if dd >= 0.0 { ax } else { ax * -1.0 };
                            }
                        }
                        if ov > 0.01 {
                            let q = V2::new(l.px[a], l.py[a]) - axis * (ov + 0.005);
                            if !bad(q, ground_k[i]) {
                                l.px[a] = q.x;
                                l.py[a] = q.y;
                                any = true;
                            }
                        }
                    }
                }
            }
            if !any {
                break;
            }
        }
        // (a cell the steps leave inside, among several friends' ranks closed up: the nearest ground
        // free of them, searched in 16 ways out to the reach of two cells, as `uncrowd` searches for
        // a body)
        let mut lbs: Vec<usize> = lp.iter().map(|p| p.0).collect();
        lbs.sort_unstable();
        lbs.dedup();
        for &i in &lbs {
            let mut fr: Vec<(V2, V2, f32, f32)> = Vec::new();
            for &(_, j) in lp.iter().filter(|p| p.0 == i) {
                for b in l.start[j] as usize..(l.start[j] + l.n[j] as u32) as usize {
                    fr.push((V2::new(l.px[b], l.py[b]), V2::new(l.fx[b], l.fy[b]), 0.5 * l.cw[j], 0.5 * l.cd[j]));
                }
            }
            // (and every formed friend's cells within the search's reach, paired or not: a cell sent to
            // free ground must not land in an unpaired friend, Cannae s4 t 2396 Numidian horse 1 /
            // Libyans E 10)
            {
                let (s0, n) = (l.start[i] as usize, l.n[i] as usize);
                let mut c = V2::ZERO;
                for k in s0..s0 + n {
                    c += V2::new(l.px[k], l.py[k]);
                }
                let c = c * (1.0 / n.max(1) as f32);
                let r = (s0..s0 + n).fold(0.0f32, |m, k| m.max(c.dist(V2::new(l.px[k], l.py[k]))));
                let mut nbs: Vec<u32> = Vec::new();
                self.grid.query(c, r + 2.0 * (l.cw[i] + l.cd[i]) + 120.0, |j| nbs.push(j));
                nbs.sort_unstable();
                nbs.dedup();
                for &j in &nbs {
                    let j = j as usize;
                    if j == i || !l.live[j] || flags[j] & F_FORMED == 0 || self.els[j].side != self.els[i].side || lp.contains(&(i, j)) || !self.lattice_solid(i, j, flags[i], flags[j]) {
                        continue;
                    }
                    for b in l.start[j] as usize..(l.start[j] + l.n[j] as u32) as usize {
                        fr.push((V2::new(l.px[b], l.py[b]), V2::new(l.fx[b], l.fy[b]), 0.5 * l.cw[j], 0.5 * l.cd[j]));
                    }
                }
            }
            let (hu, hv) = (0.5 * l.cw[i] * lcore[i], 0.5 * l.cd[i] * lcore[i]);
            for a in l.start[i] as usize..(l.start[i] + l.n[i] as u32) as usize {
                let (fa, ra) = (V2::new(l.fx[a], l.fy[a]), V2::new(l.fx[a], l.fy[a]).perp());
                let ovl = |p: V2| -> f32 {
                    let mut worst = 0.0f32;
                    for &(q, fb, hub, hvb) in &fr {
                        let d = q - p;
                        let lim = hu + hv + hub + hvb;
                        if d.x.abs() > lim || d.y.abs() > lim {
                            continue;
                        }
                        let rb = fb.perp();
                        let mut ov = f32::MAX;
                        for ax in [ra, fa, rb, fb] {
                            let ext = hu * ax.dot(ra).abs() + hv * ax.dot(fa).abs() + hub * ax.dot(rb).abs() + hvb * ax.dot(fb).abs();
                            ov = ov.min(ext - d.dot(ax).abs());
                        }
                        worst = worst.max(ov);
                    }
                    worst
                };
                let p0 = V2::new(l.px[a], l.py[a]);
                if ovl(p0) <= 0.01 {
                    continue;
                }
                let far = 2.0 * (hu + hv) + fr.iter().fold(0.0f32, |m, f| m.max(2.0 * (f.2 + f.3)));
                let mut best: Option<V2> = None;
                // (none free: the least overlap found, a squeeze the men stand in as best they can)
                let (mut least, mut at) = (ovl(p0), p0);
                let mut s = 0.5f32;
                while s <= far && best.is_none() {
                    for k in 0..16 {
                        let dir = V2::from_bearing(k as f32 * std::f32::consts::PI / 8.0);
                        let q = p0 + dir * s;
                        let o = ovl(q);
                        if bad(q, ground_k[i]) {
                            continue;
                        }
                        if o <= 0.005 {
                            best = Some(q);
                            break;
                        }
                        if o < least - 1e-3 {
                            (least, at) = (o, q);
                        }
                    }
                    s += 0.5;
                }
                if best.is_none() && least > CELL_SETTLE {
                    (at, least) = refine_loose_gap(at, least, |q| {
                        if bad(q, ground_k[i]) { None } else { Some(ovl(q)) }
                    });
                }
                // (a pocket closed on it out to that reach, Cannae s2 t 4622 / 4672, 0.4 m left: on out
                // to three times as far, in 32 ways, before standing in the squeeze)
                if best.is_none() && least > 0.25 {
                    let mut s = far + 1.0;
                    while s <= 3.0 * far && best.is_none() {
                        for k in 0..32 {
                            let q = p0 + V2::from_bearing(k as f32 * std::f32::consts::PI / 16.0) * s;
                            if !bad(q, ground_k[i]) && ovl(q) <= 0.005 {
                                best = Some(q);
                                break;
                            }
                        }
                        s += 1.0;
                    }
                }
                let best = best.or(if at != p0 { Some(at) } else { None });
                if let Some(q) = best {
                    l.px[a] = q.x;
                    l.py[a] = q.y;
                }
            }
        }
    }

    /// (lattice_k 3) Loose body i's cells from where they stood (ox, oy) to where the predict put
    /// them, in steps no longer than half the men's own ground is deep (`loose_core`), each step held
    /// off the cells of the formed friends they hold ground against (along the least overlap; the
    /// friends' ranks stand).
    fn lattice_loose_walk(&self, l: &mut Lattice, i: usize, core: f32, flags: &[u8]) {
        let (s0, n) = (l.start[i] as usize, l.n[i] as usize);
        if n == 0 {
            return;
        }
        let (mut lo, mut hi) = (V2::new(f32::MAX, f32::MAX), V2::new(f32::MIN, f32::MIN));
        for c in s0..s0 + n {
            for q in [V2::new(l.px[c], l.py[c]), V2::new(l.ox[c], l.oy[c])] {
                lo = V2::new(lo.x.min(q.x), lo.y.min(q.y));
                hi = V2::new(hi.x.max(q.x), hi.y.max(q.y));
            }
        }
        let (hu, hv) = (0.5 * l.cw[i] * core, 0.5 * l.cd[i] * core);
        let mid = (lo + hi) * 0.5;
        let rad = 0.5 * (hi - lo).len() + hu + hv;
        let mut nbs: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(mid, rad + 40.0, |j| nbs.push(j));
        nbs.sort_unstable();
        nbs.dedup();
        let fi = flags[i];
        let mut fr: Vec<(V2, V2, f32, f32)> = Vec::new();
        for &j in &nbs {
            let j = j as usize;
            if j == i || !l.live[j] || flags[j] & F_FORMED == 0 || self.els[j].side != self.els[i].side || !self.lattice_solid(i, j, fi, flags[j]) {
                continue;
            }
            let (hj, vj) = (0.5 * l.cw[j], 0.5 * l.cd[j]);
            for c in l.start[j] as usize..(l.start[j] + l.n[j] as u32) as usize {
                let q = V2::new(l.px[c], l.py[c]);
                let r = hj + vj + hu + hv;
                if q.x < lo.x - r || q.x > hi.x + r || q.y < lo.y - r || q.y > hi.y + r {
                    continue;
                }
                fr.push((q, V2::from_bearing(l.fa[c]), hj, vj));
            }
        }
        if fr.is_empty() {
            return;
        }
        let stepl = hu.min(hv).max(0.25);
        for c in s0..s0 + n {
            let (fa, ra) = (V2::from_bearing(l.fa[c]), V2::from_bearing(l.fa[c]).perp());
            let t = V2::new(l.px[c], l.py[c]);
            let mut p = V2::new(l.ox[c], l.oy[c]);
            let dl = t.dist(p);
            let m = ((dl / stepl).ceil() as usize).clamp(1, 64);
            let st = (t - p) * (1.0 / m as f32);
            for _ in 0..m {
                p += st;
                for _ in 0..2 {
                    for &(q, fb, hub, hvb) in &fr {
                        let d = q - p;
                        let lim = hu + hv + hub + hvb;
                        if d.x.abs() > lim || d.y.abs() > lim {
                            continue;
                        }
                        let rb = fb.perp();
                        let mut best = f32::MAX;
                        let mut axis = V2::ZERO;
                        for ax in [ra, fa, rb, fb] {
                            let ext = hu * ax.dot(ra).abs() + hv * ax.dot(fa).abs() + hub * ax.dot(rb).abs() + hvb * ax.dot(fb).abs();
                            let dd = d.dot(ax);
                            let ov = ext - dd.abs();
                            if ov <= 0.0 {
                                best = 0.0;
                                break;
                            }
                            if ov < best {
                                best = ov;
                                axis = if dd >= 0.0 { ax } else { ax * -1.0 };
                            }
                        }
                        if best > 0.0 && best < f32::MAX {
                            p = p - axis * best;
                        }
                    }
                }
            }
            l.px[c] = p.x;
            l.py[c] = p.y;
        }
    }

    /// (lattice_k 3) The gap between loose body `lo`'s cells, at their men's own ground
    /// (`loose_core`), and formed body `f`'s cells: the least over them (1e3 when none are near).
    pub(crate) fn loose_cores_gap(&self, lo: usize, f: usize) -> f32 {
        let l = &self.lat;
        let ((ca, ra), (cb, rb)) = (self.cells_circle(lo), self.cells_circle(f));
        if ca.dist(cb) > ra + rb + 1.0 {
            return 1e3;
        }
        let s = self.loose_core(lo);
        let u = self.els[lo].pos - V2::new(l.fpx[lo], l.fpy[lo]);
        let mut cells = Vec::new();
        self.cell_obbs(f, &mut cells);
        let mut g = 1e3f32;
        for c in l.start[lo] as usize..(l.start[lo] + l.n[lo] as u32) as usize {
            let o = crate::geom::Obb::new(V2::new(l.px[c], l.py[c]) + u, l.fa[c], l.cw[lo] * s, l.cd[lo] * s);
            if o.c.dist(cb) > o.hw + o.hd + rb + 1.0 {
                continue;
            }
            for b in &cells {
                if b.c.dist(o.c) > b.hw + b.hd + o.hw + o.hd + 1.0 {
                    continue;
                }
                g = g.min(o.gap(b));
            }
        }
        g
    }

    /// (lat_lean_k, lattice_k 3) Ranks a formed foot friend standing closed up on body x's back
    /// adds to x's weight in the push against enemy y (lattice.md 2.6, phase 3): a friend whose cells
    /// stand within one rank interval of x's rear cells (its front rank where x's next rank would
    /// stand, so its men lean on x's rear rank as x's own ranks lean down the file: Fruin, the
    /// pushes add down the file; Polybius 18.30.4; Livy 22.47.4 "those who formed the rear urging
    /// forward"), facing within 60 degrees of the way to y and on the attack, not fighting itself,
    /// adds its ranks x its cohesion (closed files carry the weight, Polybius 18.31) x the share of
    /// x's rear cells it touches. Replaces the box probe of combat.rs press_friend.
    pub(crate) fn lat_lean_ranks(&self, x: usize, y: usize) -> f32 {
        use crate::world::Mode;
        if !self.lat_body(x) || self.reg.formations[self.els[x].form].file_w >= 2.0 {
            return 0.0;
        }
        let l = &self.lat;
        let ex = &self.els[x];
        let to = (self.els[y].pos - ex.pos).norm();
        let (s0, n, nu) = (l.start[x] as usize, l.n[x] as usize, (l.nu[x] as usize).max(1));
        let nv = n.div_ceil(nu);
        let rear: Vec<usize> = (s0 + (nv - 1) * nu..s0 + n).collect();
        let reach = self.reg.formations[ex.form].rank_d;
        let fx = |c: usize| l.forward(c);
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(ex.pos, ex.width + ex.depth + 40.0, |j| nb.push(j));
        nb.sort_unstable();
        nb.dedup();
        let mut used = vec![false; rear.len()];
        let mut ranks = 0.0f32;
        let ux = ex.pos - V2::new(l.fpx[x], l.fpy[x]);
        for j in nb {
            let j = j as usize;
            let o = &self.els[j];
            if !self.lat_pair(x, j) || o.kind != Kind::Infantry || o.mode != Mode::Attack || o.state.fleeing() || o.melee_any || self.reg.formations[o.form].file_w >= 2.0 || V2::from_bearing(o.facing).dot(to) < 0.5 || (o.pos - ex.pos).dot(to) >= 0.0 {
                continue;
            }
            let uo = o.pos - V2::new(l.fpx[j], l.fpy[j]);
            let lim = 0.5 * (l.cw[x] + l.cd[x] + l.cw[j] + l.cd[j]) + reach;
            let mut touch = 0usize;
            for (k, &a) in rear.iter().enumerate() {
                if used[k] {
                    continue;
                }
                let pa = V2::new(l.px[a], l.py[a]) + ux;
                let (fa, ra) = (fx(a), fx(a).perp());
                let hit = (l.start[j] as usize..(l.start[j] + l.n[j] as u32) as usize).any(|b| {
                    let d = V2::new(l.px[b], l.py[b]) + uo - pa;
                    if d.x.abs() > lim || d.y.abs() > lim {
                        return false;
                    }
                    let (fb, rb) = (fx(b), fx(b).perp());
                    let mut gap = f32::MIN;
                    for ax in [ra, fa, rb, fb] {
                        let ext = 0.5 * (l.cw[x] * ax.dot(ra).abs() + l.cd[x] * ax.dot(fa).abs() + l.cw[j] * ax.dot(rb).abs() + l.cd[j] * ax.dot(fb).abs());
                        gap = gap.max(d.dot(ax).abs() - ext);
                    }
                    gap <= reach
                });
                if hit {
                    used[k] = true;
                    touch += 1;
                }
            }
            if touch > 0 {
                let share = (touch as f32 * l.cw[x] / ex.width.max(1.0)).min(1.0);
                ranks += o.ranks.max(1.0) * o.cohesion.clamp(0.0, 1.0) * share;
            }
        }
        ranks
    }

    /// (lattice_k 3) Body i is a `lat_body` its march step moved this tick: against a formed friend
    /// that did not march, its cells give way in the lattice's contact and hard passes, the standing
    /// friend's stand (lattice_step).
    pub(crate) fn lat_marching(&self, i: usize) -> bool {
        self.lat_body(i) && ((self.els[i].ph.causes & crate::phys::Cause::March as u32 != 0 && self.els[i].pos.dist(self.els[i].ph.p0) > 1e-3) || self.els[i].act == crate::world::Act::Moving)
    }

    /// (lattice_k 3) Body i's cells are its body (lattice.md 5a): a formed body (close order, not a
    /// square) whose cells stood last tick.
    pub(crate) fn lat_body(&self, i: usize) -> bool {
        self.tun.lattice_k >= 3.0 && self.lat.start.len() == self.els.len() && self.lat.live[i] && self.lat.n[i] > 0 && self.formed_body(i) && !self.reg.formations[self.els[i].form].all_round
    }

    pub(crate) fn ordered_march(&self, i: usize) -> bool {
        self.tun.march_spacing_k >= 1.0 && self.lat_body(i) && self.lat.n[i] > 1
    }

    /// (lattice_k 3) Bodies i and j are formed friends whose cells hold each other off (the
    /// friends' rule of `lattice_solid`): their boxes do not (phys.rs solid_for, clear_step).
    pub(crate) fn lat_pair(&self, i: usize, j: usize) -> bool {
        i != j && self.els[i].side == self.els[j].side && self.lat_body(i) && self.lat_body(j) && self.lattice_solid(i, j, self.lattice_flags(i), self.lattice_flags(j))
    }

    /// (lattice_k 3) Whether any of body i's cells moved in the last lattice step (its velocity:
    /// the step from where it stood before the re-dress, over the tick), by more than a centimetre.
    pub(crate) fn lattice_cells_moving(&self, i: usize) -> bool {
        let l = &self.lat;
        let (s0, n) = (l.start[i] as usize, l.n[i] as usize);
        let v = 0.01 / self.dt.max(1e-3);
        (s0..s0 + n).any(|c| l.vx[c] * l.vx[c] + l.vy[c] * l.vy[c] > v * v)
    }

    /// (lattice_k 3) Bodies i and j are formed friends, one a `lat_body` (its cells are its body) and
    /// the other not (a square, all round): their ground is their cells (`mixed_gap`), which the
    /// lattice holds apart (contact sweeps, hard pass). A body that forms square leaves the cells' pairs, and judged by the two boxes
    /// the pair would overlap by what the boxes do (Waterloo s2: Dutch Carabiniers, a 236 m line,
    /// and Landwehr Hildesheim forming square, boxes 14.8 m into each other, cells clear).
    pub(crate) fn lat_mixed(&self, i: usize, j: usize) -> bool {
        i != j && self.els[i].side == self.els[j].side && self.lat_body(i) != self.lat_body(j) && self.formed_body(i) && self.formed_body(j) && !self.beast_body(i) && !self.beast_body(j)
    }

    /// (lattice_k 3) The gap between a `lat_mixed` pair: by their cells.
    pub(crate) fn mixed_gap(&self, i: usize, j: usize) -> f32 {
        self.lattice_gap(i, j, V2::ZERO)
    }

    /// (lattice_k 3) Move body i's cells by `delta` and resolve them in place (lattice.md 5a step
    /// 2): against the cells of its formed friends (`lat_pair`), which do not move (a friend is moved
    /// only by its own moves and the push of phase 3), with the body's own bonds letting it bend
    /// round them, and off impassable ground. Returns the cells' mean displacement (the achieved
    /// move: "held by a friend" is achieved < delta) and the cells' new positions. A move of the
    /// frame made outside the cells since they were last moved is carried first. Writes nothing.
    #[cfg(test)]
    fn cell_resolve(&self, i: usize, delta: V2) -> (V2, Vec<V2>) {
        let (m, p, _) = self.resolve_displacement(i, delta, true);
        (m, p)
    }

    /// A swept march also reports the friend whose cells actually
    /// limited the step. Terrain alone cannot cause a support halt.
    pub(crate) fn resolve_displacement(&self, i: usize, delta: V2, march: bool) -> (V2, Vec<V2>, Option<usize>) {
        self.resolve_cells(i, delta, march && self.ordered_march(i))
    }

    /// Can the body as a whole advance toward its station? With a
    /// flexible march the rear ranks can still move into a stopped
    /// front. Their average displacement is not clearance for the line.
    pub(crate) fn station_clear(&self, i: usize, toward: V2) -> bool {
        let (step, _, _) = self.resolve_cells(i, toward * 0.5, true);
        step.dot(toward) >= 0.05
    }

    fn resolve_cells(&self, i: usize, delta: V2, ordered: bool) -> (V2, Vec<V2>, Option<usize>) {
        let l = &self.lat;
        let e = &self.els[i];
        let (s0, n) = (l.start[i] as usize, l.n[i] as usize);
        let fx = |c: usize| l.forward(c);
        let un = e.pos - V2::new(l.fpx[i], l.fpy[i]);
        let p0: Vec<V2> = (s0..s0 + n).map(|c| V2::new(l.px[c], l.py[c]) + un).collect();
        // Start with the full move. The same buffer serves the bounds, the sweeps and any retries.
        let mut p: Vec<V2> = p0.iter().map(|&q| q + delta).collect();
        let (hu, hv) = (0.5 * l.cw[i], 0.5 * l.cd[i]);
        // friends' cells within reach of the moved cells (body grid built before the march: + 40 m)
        let (mut lo, mut hi) = (V2::new(f32::MAX, f32::MAX), V2::new(f32::MIN, f32::MIN));
        for q in p.iter().chain(&p0) {
            lo = V2::new(lo.x.min(q.x), lo.y.min(q.y));
            hi = V2::new(hi.x.max(q.x), hi.y.max(q.y));
        }
        // Sliding along a sloping face can leave the original sweep box.
        let reach = hu + hv + if ordered { delta.len().max(1.0) } else { 1.0 };
        let mid = (lo + hi) * 0.5;
        let rad = 0.5 * (hi - lo).len() + reach;
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(mid, rad + 40.0, |j| nb.push(j));
        nb.sort_unstable();
        nb.dedup();
        // friend cell: centre, front, half front, half depth, body
        let mut fr = Vec::new();
        for &j in &nb {
            let j = j as usize;
            if !self.lat_pair(i, j) {
                continue;
            }
            let uj = self.els[j].pos - V2::new(l.fpx[j], l.fpy[j]);
            let (hj, vj) = (0.5 * l.cw[j], 0.5 * l.cd[j]);
            let rj = hj + vj;
            for c in l.start[j] as usize..l.start[j] as usize + l.n[j] as usize {
                let q = V2::new(l.px[c], l.py[c]) + uj;
                if q.x < lo.x - reach - rj || q.x > hi.x + reach + rj || q.y < lo.y - reach - rj || q.y > hi.y + reach + rj {
                    continue;
                }
                fr.push((q, fx(c), hj, vj, j));
            }
        }
        let f = &self.reg.formations[e.form];
        let (kind, mounted) = (e.kind, f.mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot));
        let wet = self.env.wet;
        let (mw, mh) = (self.terrain.width, self.terrain.height);
        let bad = |q: V2| q.x >= 0.0 && q.y >= 0.0 && q.x <= mw && q.y <= mh && self.terrain.move_cost(q, kind, false, mounted, wet) >= 99.0;
        if ordered {
            let (step, blocker) = l.march_vector(i, &p0, &fr, delta);
            // Limit the common translation at the first impassable tile
            // along any file. Checking endpoints alone can skip a cliff or
            // shorten a later file's step onto ground an earlier one cleared.
            let terrain = &self.terrain;
            let mut fraction = 1.0f32;
            for &q in &p0 {
                let end = q + step;
                let last = terrain.cell_of(end);
                let inside = terrain.in_bounds(q);
                if (inside && terrain.cell_of(q) == last) || bad(q) {
                    continue;
                }
                // traverse breaks corner ties x-first, which can omit the
                // tile containing the endpoint on a negative x step.
                let mut tiles = terrain.traverse(q, end);
                if tiles.last() != Some(&last) {
                    tiles.push(last);
                }
                for (x, y) in tiles.into_iter().skip(usize::from(inside)) {
                    let lo = V2::new(x as f32 * terrain.cell, y as f32 * terrain.cell);
                    let size = V2::new(terrain.cell.min(mw - lo.x), terrain.cell.min(mh - lo.y));
                    let centre = lo + size * 0.5;
                    if !bad(centre) {
                        continue;
                    }
                    let tile = crate::geom::Obb::new(centre, 0.0, size.x, size.y);
                    let Some((enter, exit)) = tile.clip_segment(q, end) else { continue };
                    // A corner graze counts only if the step ends on that tile.
                    if enter == exit && (last != (x, y) || !terrain.in_bounds(end)) {
                        continue;
                    }
                    let (mut safe, mut hit) = (0.0, enter);
                    for _ in 0..10 {
                        let mid = 0.5 * (safe + hit);
                        if bad(q + step * mid) { hit = mid; } else { safe = mid; }
                    }
                    fraction = fraction.min(safe);
                    break;
                }
            }
            let step = step * fraction;
            for (dst, &old) in p.iter_mut().zip(&p0) {
                *dst = old + step;
            }
            return (step, p, blocker.filter(|_| fraction == 1.0));
        }
        // the body's bonds: lateral and to the cell in front, rest = the slots' distance
        let nu = (l.nu[i] as usize).max(1);
        let nv = n.div_ceil(nu);
        let off_last = (nu * nv - n) as f32 * 0.5;
        let mut bonds: Vec<(usize, usize, f32)> = Vec::with_capacity(2 * n);
        for k in 0..n {
            let (row, col) = (k / nu, k % nu);
            let lat = if col + 1 < nu && k + 1 < n { Some(k + 1) } else { None };
            let dep = if row > 0 {
                let off = if row + 1 == nv { off_last } else { 0.0 };
                Some(((row - 1) * nu + ((col as f32 + off).round() as usize).min(nu - 1)).min(n - 1))
            } else {
                None
            };
            for o in [lat, dep].into_iter().flatten() {
                let rest = V2::new(l.sx[s0 + o] - l.sx[s0 + k], l.sy[s0 + o] - l.sy[s0 + k]).len().max(0.1);
                bonds.push((k, o, rest));
            }
        }
        let order = (e.drill.max(0.2) * e.cohesion.clamp(0.05, 1.0)).min(1.5);
        let stiff = (1.0 - (-self.dt * order / TAU_S).dexp()).max(0.3);
        let sl = 0.1 + 0.6 * (1.0 - e.cohesion.clamp(0.0, 1.0));
        let fa: Vec<V2> = if fr.is_empty() { Vec::new() } else { (s0..s0 + n).map(fx).collect() };
        // the deepest overlap of a cell of this body with a friend's cell
        let ovl = |p: &[V2]| -> f32 {
            let mut worst = 0.0f32;
            for (&pt, &fa_k) in p.iter().zip(&fa) {
                let ra_k = fa_k.perp();
                for &(q, fb, hub, hvb, _) in &fr {
                    let d = q - pt;
                    let lim = hu + hv + hub + hvb;
                    if d.x.abs() > lim || d.y.abs() > lim {
                        continue;
                    }
                    let rb = fb.perp();
                    let mut ov = f32::MAX;
                    for ax in [ra_k, fa_k, rb, fb] {
                        let ext = hu * ax.dot(ra_k).abs() + hv * ax.dot(fa_k).abs() + hub * ax.dot(rb).abs() + hvb * ax.dot(fb).abs();
                        ov = ov.min(ext - d.dot(ax).abs());
                        // Later axes can only reduce this pair's overlap.
                        if ov <= worst {
                            break;
                        }
                    }
                    worst = worst.max(ov);
                }
            }
            worst
        };
        // The friend stands still. Apply corrections to this cell in the original friend order.
        let contact = |pt: &mut V2, fa_k: V2| -> bool {
            let mut moved = false;
            let ra_k = fa_k.perp();
            for &(q, fb, hub, hvb, _) in &fr {
                let d = q - *pt;
                let lim = hu + hv + hub + hvb;
                if d.x.abs() > lim || d.y.abs() > lim {
                    continue;
                }
                let rb = fb.perp();
                let mut best = f32::MAX;
                let mut axis = V2::ZERO;
                for ax in [ra_k, fa_k, rb, fb] {
                    let ext = hu * ax.dot(ra_k).abs() + hv * ax.dot(fa_k).abs() + hub * ax.dot(rb).abs() + hvb * ax.dot(fb).abs();
                    let dd = d.dot(ax);
                    let ov = ext - dd.abs();
                    if ov <= 0.0 {
                        best = 0.0;
                        break;
                    }
                    if ov < best {
                        best = ov;
                        axis = if dd >= 0.0 { ax } else { ax * -1.0 };
                    }
                }
                if best > 0.0 && best < f32::MAX {
                    *pt = *pt - axis * best;
                    moved = true;
                }
            }
            moved
        };
        let solve = |p: &mut [V2]| {
            if fr.is_empty() && bonds.is_empty() {
                return;
            }
            let mut quiet = false;
            for _ in 0..SWEEPS {
                let mut changed = false;
                for &(a, b, rest) in &bonds {
                    let d = p[b] - p[a];
                    let dl = d.len().max(1e-4);
                    let tgt = dl.clamp(rest * (1.0 - 0.5 * sl), rest * (1.0 + sl));
                    if (tgt - dl).abs() < 1e-4 {
                        continue;
                    }
                    let corr = d * ((dl - tgt) / dl * 0.5 * stiff);
                    p[a] += corr;
                    p[b] = p[b] - corr;
                    changed = true;
                }
                for (pt, &f) in p.iter_mut().zip(&fa) {
                    changed |= contact(pt, f);
                }
                if !changed {
                    quiet = true;
                    break;
                }
            }
            // The remaining sweeps have no bonds. Each cell sees only stationary friends and
            // terrain, so it can finish on its own as soon as a contact pass leaves it still.
            for (k, pt) in p.iter_mut().enumerate() {
                let held = bad(*pt) && !bad(p0[k]);
                if held {
                    *pt = p0[k];
                }
                // A quiet bond sweep already tested this point unless the terrain moved it.
                if fr.is_empty() || (quiet && !held) {
                    continue;
                }
                let mut moved = false;
                for _ in 0..CONTACT_SWEEPS {
                    if !contact(pt, fa[k]) {
                        break;
                    }
                    moved = true;
                }
                if moved && bad(*pt) && !bad(p0[k]) {
                    *pt = p0[k];
                }
            }
        };
        // a move that would leave the body's cells deeper in a friend's than they stand (a press the
        // bonds and contact cannot resolve) is cut short: half, a quarter, none (men do not walk
        // into the ranks of a friend)
        let allow = if fr.is_empty() { f32::MAX } else { ovl(&p0).max(0.01) };
        let mut shorter = [0.5f32, 0.25].into_iter();
        loop {
            solve(&mut p);
            if fr.is_empty() || ovl(&p) <= allow + 1e-3 {
                break;
            }
            let Some(sc) = shorter.next() else {
                p.copy_from_slice(&p0);
                break;
            };
            let step = delta * sc;
            for (q, &q0) in p.iter_mut().zip(&p0) {
                *q = q0 + step;
            }
        }
        let mut m = V2::ZERO;
        for k in 0..n {
            m += p[k] - p0[k];
        }
        let m = m * (1.0 / n as f32);
        (m, p, None)
    }

    /// (lattice_k 3) `cell_resolve` and write: the cells stand where they were resolved and the
    /// frame position they stand for moves by the achieved move (the caller moves `pos` by it).
    pub(crate) fn commit_cells(&mut self, i: usize, m: V2, p: &[V2]) {
        let pos = self.els[i].pos;
        let l = &mut self.lat;
        let s0 = l.start[i] as usize;
        for (k, q) in p.iter().enumerate() {
            l.px[s0 + k] = q.x;
            l.py[s0 + k] = q.y;
        }
        l.fpx[i] = pos.x + m.x;
        l.fpy[i] = pos.y + m.y;
    }

    /// (lattice_k 3) The bodies whose cells may touch, found again from where the cells stand (as in
    /// lattice_step's contact candidates: by their cells' centres and reach, from the engine's body
    /// grid, solid to each other by `lattice_solid`); with `back`, within reach of where the cells
    /// stood before the re-dress too (the hard pass may put a cell back there).
    fn lattice_bpairs(&self, l: &Lattice, solid_any: &[bool], flags: &[u8], back: bool) -> Vec<(usize, usize)> {
        let nb = self.els.len();
        let mut cen = vec![(V2::ZERO, 0.0f32); nb];
        for i in 0..nb {
            if !solid_any[i] || !l.live[i] {
                continue;
            }
            let (s0, n) = (l.start[i] as usize, l.n[i] as usize);
            if n == 0 {
                continue;
            }
            let mut c = V2::ZERO;
            for k in s0..s0 + n {
                c += V2::new(l.px[k], l.py[k]);
            }
            c = c * (1.0 / n as f32);
            let mut r = 0.0f32;
            for k in s0..s0 + n {
                r = r.max(c.dist(V2::new(l.px[k], l.py[k])));
                if back {
                    r = r.max(c.dist(V2::new(l.ox[k], l.oy[k])));
                }
            }
            cen[i] = (c, r + 0.5 * (l.cw[i] + l.cd[i]));
        }
        let mut out = Vec::new();
        // (each body's partners as found, kept for `lattice_bpairs_more` right after: BP_SCRATCH)
        let (mut flat, mut off): (Vec<u32>, Vec<(u32, u32)>) = (Vec::new(), vec![(0, 0); nb]);
        let mut near: Vec<u32> = Vec::new();
        for i in 0..nb {
            if !solid_any[i] || !l.live[i] || l.n[i] == 0 {
                continue;
            }
            near.clear();
            self.grid.query(cen[i].0, cen[i].1 + 40.0, |j| near.push(j));
            off[i] = (flat.len() as u32, (flat.len() + near.len()) as u32);
            flat.extend_from_slice(&near);
            for &j in &near {
                let j = j as usize;
                if j <= i || !solid_any[j] || !l.live[j] || l.n[j] == 0 || cen[i].0.dist(cen[j].0) > cen[i].1 + cen[j].1 + 3.0 {
                    continue;
                }
                if self.lattice_solid(i, j, flags[i], flags[j]) {
                    out.push((i, j));
                }
            }
        }
        BP_SCRATCH.with(|c| *c.borrow_mut() = BpScratch { valid: true, back, cen, flat, off });
        out
    }

    /// (lattice_k 3) The pairs `lattice_bpairs` misses: it looks for each body's partners from that
    /// body's cells within its reach plus 40 m by the partners' frame positions, and only for partners
    /// after it in order, so a body whose cells lie far from its frame (a deep body; a loose body whose
    /// cells were held back while its frame went on) was found from neither side (Cannae s4 t 2396:
    /// Numidian horse 1's cells walked into Libyans E 10's, the pair never found). Looked for from the
    /// later body's side too; appended.
    fn lattice_bpairs_more(&self, l: &Lattice, solid_any: &[bool], flags: &[u8], back: bool, out: &mut Vec<(usize, usize)>) {
        let nb = self.els.len();
        // (right after `lattice_bpairs` on the same cells: its centres and partner lists. A pair (j, i),
        // j < i, is in its list iff i was among j's partners found and the pair holds, the same tests
        // as here; so the pairs to add are those that hold where i was not among j's partners; the
        // same pairs in the same order, without the set and the second search)
        let sc = BP_SCRATCH.with(|c| std::mem::take(&mut *c.borrow_mut()));
        if sc.valid && sc.back == back && sc.cen.len() == nb && sc.off.len() == nb {
            let mut sorted = sc.flat;
            for &(a, b) in &sc.off {
                sorted[a as usize..b as usize].sort_unstable();
            }
            for i in 0..nb {
                if !solid_any[i] || !l.live[i] || l.n[i] == 0 {
                    continue;
                }
                let (a, b) = sc.off[i];
                let mut prev = u32::MAX;
                for &j in &sorted[a as usize..b as usize] {
                    if j == prev {
                        continue;
                    }
                    prev = j;
                    let j = j as usize;
                    if j >= i || !solid_any[j] || !l.live[j] || l.n[j] == 0 {
                        continue;
                    }
                    let (c, d) = sc.off[j];
                    if sorted[c as usize..d as usize].binary_search(&(i as u32)).is_ok() || sc.cen[i].0.dist(sc.cen[j].0) > sc.cen[i].1 + sc.cen[j].1 + 3.0 {
                        continue;
                    }
                    if self.lattice_solid(j, i, flags[j], flags[i]) {
                        out.push((j, i));
                    }
                }
            }
            return;
        }
        let mut cen = vec![(V2::ZERO, 0.0f32); nb];
        for i in 0..nb {
            let (s0, n) = (l.start[i] as usize, l.n[i] as usize);
            if !solid_any[i] || !l.live[i] || n == 0 {
                continue;
            }
            let mut c = V2::ZERO;
            for k in s0..s0 + n {
                c += V2::new(l.px[k], l.py[k]);
            }
            c = c * (1.0 / n as f32);
            let mut r = 0.0f32;
            for k in s0..s0 + n {
                r = r.max(c.dist(V2::new(l.px[k], l.py[k])));
                if back {
                    r = r.max(c.dist(V2::new(l.ox[k], l.oy[k])));
                }
            }
            cen[i] = (c, r + 0.5 * (l.cw[i] + l.cd[i]));
        }
        let have: std::collections::HashSet<(usize, usize)> = out.iter().copied().collect();
        let mut near: Vec<u32> = Vec::new();
        for i in 0..nb {
            if !solid_any[i] || !l.live[i] || l.n[i] == 0 {
                continue;
            }
            near.clear();
            self.grid.query(cen[i].0, cen[i].1 + 40.0, |j| near.push(j));
            near.sort_unstable();
            near.dedup();
            for &j in &near {
                let j = j as usize;
                if j >= i || !solid_any[j] || !l.live[j] || l.n[j] == 0 || have.contains(&(j, i)) || cen[i].0.dist(cen[j].0) > cen[i].1 + cen[j].1 + 3.0 {
                    continue;
                }
                if self.lattice_solid(j, i, flags[j], flags[i]) && !out.contains(&(j, i)) {
                    out.push((j, i));
                }
            }
        }
    }

    /// (lattice_k 3) The gap between the rectangle `b` and body j's cells (the least over them).
    pub(crate) fn obb_cells_gap(&self, j: usize, b: &crate::geom::Obb) -> f32 {
        // (none of the cells near: as the per-cell test below finds)
        let (cc, r) = self.cells_circle(j);
        if cc.dist(b.c) > r + b.hw + b.hd + 1.0 {
            return 1e3;
        }
        let mut cells = Vec::new();
        self.cell_obbs(j, &mut cells);
        let mut g = 1e3f32;
        for c in &cells {
            if c.c.dist(b.c) > c.hw + c.hd + b.hw + b.hd + 1.0 {
                continue;
            }
            g = g.min(b.gap(c));
        }
        g
    }

    /// (lattice_k 3) Body j's cells as rectangles where they stand (its frame's move since they
    /// were last moved carried), for the ground tests that read a formed friend's ground (the loose
    /// body's room, `loose_room_fp`; its overlap, `ground_pair`): at lattice_k 3 a formed body's
    /// box is only its cells' fit.
    /// (lattice_k 3) A circle holding all of body j's cells where they stand (`cell_obbs`): its
    /// centre and radius, each cell counted out to its half front plus half depth (at least its
    /// half diagonal), so a rectangle clear of the circle is clear of every cell. No trigonometry:
    /// the cheap test before the cells' rectangles are built.
    pub(crate) fn cells_circle(&self, j: usize) -> (V2, f32) {
        let l = &self.lat;
        let (s0, n) = (l.start[j] as usize, l.n[j] as usize);
        if n == 0 {
            return (self.els[j].pos, 0.0);
        }
        let u = self.els[j].pos - V2::new(l.fpx[j], l.fpy[j]);
        let (mut lo, mut hi) = (V2::new(f32::MAX, f32::MAX), V2::new(f32::MIN, f32::MIN));
        for c in s0..s0 + n {
            lo = V2::new(lo.x.min(l.px[c]), lo.y.min(l.py[c]));
            hi = V2::new(hi.x.max(l.px[c]), hi.y.max(l.py[c]));
        }
        let cc = (lo + hi) * 0.5;
        // (a millimetre over, for rounding)
        let r = 0.5 * (hi - lo).len() + 0.5 * (l.cw[j] + l.cd[j]) + 1e-3;
        (cc + u, r)
    }

    pub(crate) fn cell_obbs(&self, j: usize, out: &mut Vec<crate::geom::Obb>) {
        out.clear();
        let l = &self.lat;
        let u = self.els[j].pos - V2::new(l.fpx[j], l.fpy[j]);
        for c in l.start[j] as usize..(l.start[j] + l.n[j] as u32) as usize {
            out.push(crate::geom::Obb::new(V2::new(l.px[c], l.py[c]) + u, l.fa[c], l.cw[j], l.cd[j]));
        }
    }

    /// (lattice_k 3) The gap (m; negative = the overlap's depth) between bodies a and b by their
    /// cells, a's cells shifted by `shift`: the least separation, along the separating axes, of a
    /// cell of one from a cell of the other; 1e3 when no cells are near; the box gap when either
    /// has no live lattice.
    pub fn lattice_gap(&self, a: usize, b: usize, shift: V2) -> f32 {
        let l = &self.lat;
        if l.fx.len() == l.fa.len() && l.fx_ok {
            return self.lattice_gap_fx(a, b, shift);
        }
        if l.start.len() != self.els.len() || !l.live[a] || !l.live[b] {
            let ea = &self.els[a];
            return crate::geom::Obb::new(ea.pos + shift, ea.facing, ea.width, ea.depth).gap(&self.els[b].obb());
        }
        let ua = self.els[a].pos - V2::new(l.fpx[a], l.fpy[a]) + shift;
        let ub = self.els[b].pos - V2::new(l.fpx[b], l.fpy[b]);
        let mut worst = -1e3f32;
        let lim = 0.5 * (l.cw[a] + l.cd[a] + l.cw[b] + l.cd[b]);
        for x in l.start[a] as usize..(l.start[a] + l.n[a] as u32) as usize {
            for y in l.start[b] as usize..(l.start[b] + l.n[b] as u32) as usize {
                let d = V2::new(l.px[y], l.py[y]) + ub - V2::new(l.px[x], l.py[x]) - ua;
                if d.x.abs() > lim - worst || d.y.abs() > lim - worst {
                    continue;
                }
                let (fa, fb) = (V2::from_bearing(l.fa[x]), V2::from_bearing(l.fa[y]));
                let (ra, rb) = (fa.perp(), fb.perp());
                let mut ov = f32::MAX;
                for ax in [ra, fa, rb, fb] {
                    let ext = 0.5 * (l.cw[a] * ax.dot(ra).abs() + l.cd[a] * ax.dot(fa).abs() + l.cw[b] * ax.dot(rb).abs() + l.cd[b] * ax.dot(fb).abs());
                    ov = ov.min(ext - d.dot(ax).abs());
                }
                worst = worst.max(ov);
            }
        }
        -worst
    }

    /// `lattice_gap` with the cells' fronts as lattice_step left them (`fx`, `fy` = from_bearing(`fa`),
    /// computed there): the same values without trigonometry per cell pair (the gap of formed friends
    /// is asked for every pair of boxes in contact, twice a tick: resolve_friend_overlaps was 12% of a
    /// Waterloo run at lattice_k 3).
    fn lattice_gap_fx(&self, a: usize, b: usize, shift: V2) -> f32 {
        let l = &self.lat;
        // (cells of the two in circles apart: the bodies are apart, by at least that; every caller
        // reads only whether the gap is under a few centimetres, so the bound stands for the gap)
        if l.live[a] && l.live[b] {
            let ((ca, ra), (cb, rb)) = (self.cells_circle(a), self.cells_circle(b));
            let sep = (ca + shift).dist(cb) - ra - rb;
            if sep > 0.0 {
                return sep;
            }
        }
        if l.start.len() != self.els.len() || !l.live[a] || !l.live[b] {
            let ea = &self.els[a];
            return crate::geom::Obb::new(ea.pos + shift, ea.facing, ea.width, ea.depth).gap(&self.els[b].obb());
        }
        let ua = self.els[a].pos - V2::new(l.fpx[a], l.fpy[a]) + shift;
        let ub = self.els[b].pos - V2::new(l.fpx[b], l.fpy[b]);
        let mut worst = -1e3f32;
        let lim = 0.5 * (l.cw[a] + l.cd[a] + l.cw[b] + l.cd[b]);
        for x in l.start[a] as usize..(l.start[a] + l.n[a] as u32) as usize {
            for y in l.start[b] as usize..(l.start[b] + l.n[b] as u32) as usize {
                let d = V2::new(l.px[y], l.py[y]) + ub - V2::new(l.px[x], l.py[x]) - ua;
                if d.x.abs() > lim - worst || d.y.abs() > lim - worst {
                    continue;
                }
                let (fa, fb) = (V2::new(l.fx[x], l.fy[x]), V2::new(l.fx[y], l.fy[y]));
                let (ra, rb) = (fa.perp(), fb.perp());
                let mut ov = f32::MAX;
                for ax in [ra, fa, rb, fb] {
                    let ext = 0.5 * (l.cw[a] * ax.dot(ra).abs() + l.cd[a] * ax.dot(fa).abs() + l.cw[b] * ax.dot(rb).abs() + l.cd[b] * ax.dot(fb).abs());
                    ov = ov.min(ext - d.dot(ax).abs());
                }
                worst = worst.max(ov);
            }
        }
        -worst
    }

    /// Whether `lattice_gap(a, b, 0) + settle < 0` (the cells of a and b overlap by more than
    /// `settle`), answered by the first cell pair that does: the same value as the full gap's, without
    /// the walk through every other pair (resolve_friend_overlaps asks it of every pair of formed
    /// friends whose boxes are not surely apart, twice a tick: 8 s of a Waterloo run at lattice_k 3).
    /// Exact: a pair of rectangles overlapping by `ov` along every separating axis overlaps by at least
    /// `ov` along x and y too, so `lattice_gap_fx`'s skip by the x and y offsets never passes it over.
    /// A negative settle asks about reach outside the cells. At a corner
    /// a gap of r on each axis permits up to sqrt(2) * r of separation.
    /// A circle bound can exclude a pair but cannot prove it is in reach.
    pub(crate) fn lattice_gap_below(&self, a: usize, b: usize, settle: f32) -> bool {
        let l = &self.lat;
        if !(l.fx.len() == l.fa.len() && l.fx_ok) || l.start.len() != self.els.len() || !l.live[a] || !l.live[b] {
            return self.lattice_gap(a, b, V2::ZERO) + settle < 0.0;
        }
        let ((ca, ra), (cb, rb)) = (self.cells_circle(a), self.cells_circle(b));
        let sep = ca.dist(cb) - ra - rb;
        let margin = (-settle).max(0.0) * std::f32::consts::SQRT_2;
        if sep > margin {
            return false;
        }
        let ua = self.els[a].pos - V2::new(l.fpx[a], l.fpy[a]);
        let ub = self.els[b].pos - V2::new(l.fpx[b], l.fpy[b]);
        let lim = 0.5 * (l.cw[a] + l.cd[a] + l.cw[b] + l.cd[b]) + margin;
        let mut bx = cells_box(l, b);
        bx = [bx[0] + ub.x, bx[1] + ub.y, bx[2] + ub.x, bx[3] + ub.y];
        for x in l.start[a] as usize..(l.start[a] + l.n[a] as u32) as usize {
            let px = V2::new(l.px[x], l.py[x]) + ua;
            if far_box(&bx, px.x, px.y, lim + 0.01) {
                continue;
            }
            for y in l.start[b] as usize..(l.start[b] + l.n[b] as u32) as usize {
                let d = V2::new(l.px[y], l.py[y]) + ub - V2::new(l.px[x], l.py[x]) - ua;
                if d.x.abs() > lim || d.y.abs() > lim {
                    continue;
                }
                let (fa, fb) = (V2::new(l.fx[x], l.fy[x]), V2::new(l.fx[y], l.fy[y]));
                let (ra, rb) = (fa.perp(), fb.perp());
                let mut ov = f32::MAX;
                for ax in [ra, fa, rb, fb] {
                    let ext = 0.5 * (l.cw[a] * ax.dot(ra).abs() + l.cd[a] * ax.dot(fa).abs() + l.cw[b] * ax.dot(rb).abs() + l.cd[b] * ax.dot(fb).abs());
                    ov = ov.min(ext - d.dot(ax).abs());
                }
                if -ov + settle < 0.0 {
                    return true;
                }
            }
        }
        false
    }

    fn lattice_flags(&self, i: usize) -> u8 {
        (self.formed_body(i) as u8 * F_FORMED) | (self.beast_body(i) as u8 * F_BEAST) | (self.occ_body(i) as u8 * F_OCC) | (self.relief_passing(i) as u8 * F_RELIEF)
    }

    /// Whether the cells of bodies i and j hold ground against each other: friends as the
    /// invariants count them (phys.rs occ_body + occ_pair, not in a relief passage), enemies both
    /// formed.
    fn lattice_solid(&self, i: usize, j: usize, fi: u8, fj: u8) -> bool {
        if self.els[i].side == self.els[j].side {
            let men_lat = |f: u8| f & F_FORMED == 0 && f & F_BEAST == 0;
            let lat = |f: u8| f & F_FORMED == 0;
            // two loose screens of one side stand apart when neither is marching through the other
            // (two standing screens crossed in an X, the men of both on the same ground)
            if men_lat(fi) && men_lat(fj) && !self.transit(i) && !self.transit(j) && fi & fj & F_OCC != 0 && (fi | fj) & F_RELIEF == 0 {
                return true;
            }
            fi & fj & F_OCC != 0 && !((men_lat(fi) && lat(fj)) || (lat(fi) && men_lat(fj))) && (fi | fj) & F_RELIEF == 0
        } else {
            fi & fj & F_FORMED != 0
        }
    }

    /// The deepest overlap (m) between two cells of different bodies that hold ground against each
    /// other (tests/lattice.rs: lines touch but never cross).
    pub fn lattice_max_overlap(&self) -> f32 {
        let l = &self.lat;
        if l.start.len() != self.els.len() {
            return 0.0;
        }
        let nb = self.els.len();
        let flags: Vec<u8> = (0..nb).map(|i| if self.els[i].present { self.lattice_flags(i) } else { 0 }).collect();
        let mut worst = 0.0f32;
        for i in 0..nb {
            for j in i + 1..nb {
                if !l.live[i] || !l.live[j] || self.els[i].pos.dist(self.els[j].pos) > self.els[i].width + self.els[i].depth + self.els[j].width + self.els[j].depth + 60.0 || !self.lattice_solid(i, j, flags[i], flags[j]) {
                    continue;
                }
                for a in l.start[i] as usize..(l.start[i] + l.n[i] as u32) as usize {
                    for b in l.start[j] as usize..(l.start[j] + l.n[j] as u32) as usize {
                        let (fa, fb) = (V2::from_bearing(l.fa[a]), V2::from_bearing(l.fa[b]));
                        let (ra, rb) = (fa.perp(), fb.perp());
                        let d = V2::new(l.px[b] - l.px[a], l.py[b] - l.py[a]);
                        let mut ov = f32::MAX;
                        for ax in [ra, fa, rb, fb] {
                            let ext = 0.5 * (l.cw[i] * ax.dot(ra).abs() + l.cd[i] * ax.dot(fa).abs() + l.cw[j] * ax.dot(rb).abs() + l.cd[j] * ax.dot(fb).abs());
                            ov = ov.min(ext - d.dot(ax).abs());
                        }
                        worst = worst.max(ov);
                    }
                }
            }
        }
        worst
    }

    /// A cell on ground its men cannot stand on (terrain move_cost >= 99 for its kind: cliffs, deep
    /// water, buildings for horse) goes back to where it stood last tick; off the map is open ground
    /// (bodies march on and off it).
    fn lattice_ground(&self, l: &mut Lattice, ground_k: &[(Kind, bool)], wet: f32) {
        let (mw, mh) = (self.terrain.width, self.terrain.height);
        let on_map = |p: V2| p.x >= 0.0 && p.y >= 0.0 && p.x <= mw && p.y <= mh;
        for i in 0..self.els.len() {
            if !l.live[i] {
                continue;
            }
            let s0 = l.start[i] as usize;
            let (kind, mounted) = ground_k[i];
            for c in s0..s0 + l.n[i] as usize {
                let p = V2::new(l.px[c], l.py[c]);
                if on_map(p) && self.terrain.move_cost(p, kind, false, mounted, wet) >= 99.0 {
                    let o = V2::new(l.ox[c], l.oy[c]);
                    if !on_map(o) || self.terrain.move_cost(o, kind, false, mounted, wet) < 99.0 {
                        l.px[c] = o.x;
                        l.py[c] = o.y;
                    }
                }
            }
        }
    }

    /// (lattice_k 3) As `lattice_ground`, against reference positions (rx, ry): a cell on ground its
    /// men cannot stand on goes back to its reference unless that is such ground too, and is
    /// marked held (it does not give way in the contact sweeps that follow).
    #[allow(clippy::too_many_arguments)]
    fn lattice_ground_hold(&self, l: &mut Lattice, ground_k: &[(Kind, bool)], wet: f32, rx: &[f32], ry: &[f32], held: &mut [bool]) {
        let (mw, mh) = (self.terrain.width, self.terrain.height);
        let on_map = |p: V2| p.x >= 0.0 && p.y >= 0.0 && p.x <= mw && p.y <= mh;
        for i in 0..self.els.len() {
            if !l.live[i] {
                continue;
            }
            let s0 = l.start[i] as usize;
            let (kind, mounted) = ground_k[i];
            for c in s0..s0 + l.n[i] as usize {
                let p = V2::new(l.px[c], l.py[c]);
                if (p.x - rx[c]).abs() + (p.y - ry[c]).abs() < 1e-6 {
                    continue;
                }
                if on_map(p) && self.terrain.move_cost(p, kind, false, mounted, wet) >= 99.0 {
                    let o = V2::new(rx[c], ry[c]);
                    if !on_map(o) || self.terrain.move_cost(o, kind, false, mounted, wet) < 99.0 {
                        l.px[c] = o.x;
                        l.py[c] = o.y;
                        held[c] = true;
                    }
                }
            }
        }
    }

    /// Where the point (u across the front, v toward the front) of body i's formation stands, by
    /// the cell that holds it (dots.rs: the men drawn where their cell is); None without a lattice.
    pub fn in_cell(&self, i: usize, u: f32, v: f32) -> Option<V2> {
        let l = &self.lat;
        if l.start.len() != self.els.len() || !l.live[i] || l.n[i] == 0 {
            return None;
        }
        let e = &self.els[i];
        if self.reg.formations[e.form].all_round {
            return None;
        }
        let (n, nu) = (l.n[i] as usize, l.nu[i] as usize);
        let nv = n.div_ceil(nu);
        let (cw, cd) = (l.cw[i], l.cd[i]);
        let row = (((e.depth * 0.5 - v) / cd).floor().max(0.0) as usize).min(nv - 1);
        let in_row = if row + 1 == nv { n - row * nu } else { nu };
        let off = (nu - in_row) as f32 * 0.5;
        let col = (((u + e.width * 0.5) / cw - off).floor().max(0.0) as usize).min(in_row - 1);
        let c = l.start[i] as usize + row * nu + col;
        let su = (col as f32 + 0.5 + off) * cw - e.width * 0.5;
        let sv = e.depth * 0.5 - (row as f32 + 0.5) * cd;
        // A column of dots shares this cell's facing. Before the first
        // lattice step and after a slot reset the cached axes are invalid.
        let f = l.forward(c);
        Some(V2::new(l.px[c], l.py[c]) + f.perp() * (u - su) + f * (v - sv))
    }

    /// The pieces body i stands on (realism audit `xcell`): its cells (x, y, facing, front, depth)
    /// when the lattice runs, else its box.
    pub fn pieces(&self, i: usize) -> Vec<[f32; 5]> {
        let e = &self.els[i];
        let l = &self.lat;
        if l.start.len() == self.els.len() && l.live[i] {
            let s0 = l.start[i] as usize;
            return (s0..s0 + l.n[i] as usize).map(|c| [l.px[c], l.py[c], l.fa[c], l.cw[i], l.cd[i]]).collect();
        }
        vec![[e.pos.x, e.pos.y, e.facing, e.width, e.depth]]
    }

    /// The box outline of body i as the viewer drew it before the lattice (web/app.js): the front
    /// set back by `seg` up to twice the half depth, inset `inset` m (realism audit `xself`).
    pub fn outline(&self, i: usize, inset: f32) -> Vec<V2> {
        let e = &self.els[i];
        let mut out = Vec::new();
        let fwd = V2::from_bearing(e.facing);
        let right = fwd.perp();
        let hw = (0.5 * e.width - inset).max(0.05);
        let hd = (0.5 * e.depth - inset).max(0.05);
        let p = |u: f32, v: f32| e.pos + right * u + fwd * v;
        let sg = |k: usize, cap: f32| if e.seg[k] > 0.0 { e.seg[k].min(cap) } else { 0.0 };
        out.push(p(-hw, hd - sg(0, hd)));
        for k in 0..NSEG {
            out.push(p(-hw + (k as f32 + 0.5) * 2.0 * hw / NSEG as f32, hd - sg(k, 2.0 * hd)));
        }
        out.push(p(hw, hd - sg(NSEG - 1, hd)));
        out.push(p(hw, -hd));
        out.push(p(-hw, -hd));
        out
    }

    /// Lattice render buffer (lattice.md 2.10): per cell x, y, facing, cell front, cell depth,
    /// body index, row | col << 8, 1 if its body stands.
    pub fn lattice_render(&self, out: &mut Vec<f32>) {
        out.clear();
        let l = &self.lat;
        if l.start.len() != self.els.len() {
            return;
        }
        for i in 0..self.els.len() {
            let s0 = l.start[i] as usize;
            for c in s0..s0 + l.n[i] as usize {
                out.extend_from_slice(&[l.px[c], l.py[c], l.fa[c], l.cw[i], l.cd[i], i as f32, (l.row[c] as u32 | (l.col[c] as u32) << 8) as f32, l.live[i] as u8 as f32]);
            }
        }
    }
}

pub const LATTICE_STRIDE: usize = 8;

#[cfg(test)]
mod cell_resolve_tests {
    use super::*;

    #[test]
    fn a_shallow_corner_gap_is_between_the_coarse_probes() {
        // Cannae seed 3, the best coarse point at the bank. The normal
        // correction crosses into water, but a short oblique step fits.
        let p = V2::new(1600.0911, 339.93637);
        let normal = V2::new(-0.862165, 0.506628);
        let depth = 0.057955;
        let sample = |q: V2| {
            (q.x >= 1600.0 && q.y < 340.0).then(|| (depth - (q - p).dot(normal)).max(0.0))
        };
        let (q, d) = refine_loose_gap(p, depth, sample);
        assert_eq!(sample(q), Some(d));
        assert!(d <= 0.005 && p.dist(q) < 0.12, "gap {d}, step {}", p.dist(q));
        let (q, d) = refine_loose_gap(p, depth, |_| None);
        assert_eq!((q, d), (p, depth));
    }

    #[test]
    fn a_sheared_rank_can_straighten_without_losing_depth() {
        let front = V2::from_bearing(0.7);
        let right = front.perp();
        let depth = 3.6;
        for gap in [0.0, 0.2, 3.0] {
            let d = front * (depth + gap) + right * 4.0;
            let pull = d * 0.1;
            let corr = limit_axial_tension(d, pull, front, depth);
            let after = d - corr * 2.0;
            assert!((after.dot(front) - (0.8 * (depth + gap)).max(depth)).abs() < 1e-5);
            assert!((after.dot(right) - 3.2).abs() < 1e-5);
        }
    }

    // Put the three front blocks and three reserves 5 cm apart after the lattice tick.
    // This also exercises frame displacements made since the cells were last moved.
    fn crowded() -> World {
        let mut w = World::from_json(include_str!("../../../scenarios/tests/interp_reserve_behind.json")).unwrap();
        w.rebuild_grid();
        w.lattice_step();
        let (dx, dy) = (w.els[0].width + 0.05, w.els[0].depth + 0.05);
        for i in 0..6 {
            w.els[i].pos = V2::new(1000.0 + (i % 3) as f32 * dx, 1000.0 + (i / 3) as f32 * dy);
        }
        w.rebuild_grid();
        w
    }

    #[test]
    fn hand_range_checks_actual_cells_even_when_circles_are_apart() {
        let mut w = crowded();
        for i in 0..2 {
            let l = &mut w.lat;
            let c = l.start[i] as usize;
            l.n[i] = 1;
            l.cw[i] = 1.0;
            l.cd[i] = 1.0;
            l.fx[c] = 0.0;
            l.fy[c] = -1.0;
            l.fa[c] = 0.0;
            l.px[c] = l.fpx[i];
            l.py[c] = l.fpy[i];
        }
        for (dx, dy, within) in [(4.0, 0.0, false), (3.5, 0.0, false), (3.4, 0.0, true), (3.4, 3.4, true)] {
            w.els[1].pos = w.els[0].pos + V2::new(dx, dy);
            assert_eq!(w.lattice_gap_below(0, 1, -2.5), within, "{dx}, {dy}");
        }
    }

    fn bits((m, p): (V2, Vec<V2>)) -> Vec<[u32; 2]> {
        std::iter::once(m).chain(p).map(|v| [v.x.to_bits(), v.y.to_bits()]).collect()
    }

    #[test]
    fn dot_projection_matches_uncached_cell_axes() {
        let mut w = crowded();
        assert!(w.lat.fx_ok);
        let project = |w: &World| {
            [(-3.25, 1.0), (0.7, -0.4), (5.125, 2.5)].map(|(u, v)| {
                let p = w.in_cell(0, u, v).unwrap();
                [p.x.to_bits(), p.y.to_bits()]
            })
        };
        let cached = project(&w);
        w.lat.fx_ok = false;
        w.lat.fx.fill(f32::NAN);
        w.lat.fy.fill(f32::NAN);
        assert_eq!(cached, project(&w));
    }

    #[test]
    fn retries_and_uncached_facings_match_the_original_sweeps() {
        let mut w = crowded();
        w.tun.march_spacing_k = 0.0; // independently moving cells and fractional retries
        assert!(w.lat.fx_ok);
        // Full, half, quarter and rejected moves, with the mean displacements from
        // the original sweep across all cells. A retry must start from the original cells.
        let probes = [
            (V2::new(2.0, 0.0), 1.0, V2::new(1.0780029, 0.0)),
            (V2::new(3.0, 6.0), 0.5, V2::new(0.3410136, 1.0120443)),
            (V2::new(9.0, 0.0), 0.25, V2::new(1.1872762, 0.0)),
            (V2::new(17.0, 5.0), 0.0, V2::ZERO),
        ];
        let cached = probes.map(|(d, scale, expected)| {
            let result = bits(w.cell_resolve(0, d));
            assert_eq!(result[0], [expected.x.to_bits(), expected.y.to_bits()], "move {d:?}");
            assert_eq!(result, bits(w.cell_resolve(0, d * scale)), "retry {d:?}");
            result
        });
        w.lat.fx_ok = false;
        w.lat.fx.fill(f32::NAN);
        w.lat.fy.fill(f32::NAN);
        for ((d, _, _), result) in probes.into_iter().zip(cached) {
            assert_eq!(bits(w.cell_resolve(0, d)), result, "uncached {d:?}");
        }
    }

    #[test]
    fn impassable_ground_holds_one_cell_while_its_neighbours_resolve() {
        let mut w = crowded();
        w.tun.march_spacing_k = 0.0; // preserve the original flexible solver as a control
        let cliff = w.terrain.defs.iter().position(|d| d.foot >= 99.0).unwrap();
        let tile = w.terrain.idx(V2::new(980.0, 1001.0));
        w.terrain.kind[tile] = cliff as u8;
        let (m, p) = w.cell_resolve(0, V2::new(1.0, 4.0));
        assert_eq!(p[5], V2::new(985.0, 998.0));
        assert_eq!(p[4], V2::new(1001.5577, 1001.93713));
        assert_eq!(m, V2::new(-0.16535442, 1.1508993));
    }

    #[test]
    fn ordered_march_stops_at_the_first_cliff_across_all_files() {
        let mut w = World::from_json(r#"{
            "name":"Cliff", "libraries":["ancient"], "era":"ancient",
            "start":"08:00", "duration_h":1, "dt":2, "map":{"width":300,"height":300,"cell":2},
            "sides":[{"id":"a","name":"A","retreat_bearing":0}],
            "oob":[{"id":"line","name":"Line","side":"a","units":[
                {"type":"greek_hoplite","men":400,"formation":"hoplite_phalanx","ranks":8,"facing":180,"at":[100,101]}]}]
        }"#).unwrap();
        w.tun.lattice_k = 3.0;
        w.rebuild_grid();
        w.lattice_step();
        assert!(w.ordered_march(0));
        let cells = w.pieces(0);
        assert_eq!((cells[0][0], cells[1][0]), (115.0, 100.0));
        let cliff = w.terrain.defs.iter().position(|d| d.foot >= 99.0).unwrap() as u8;
        for x in [117.0, 103.0] {
            let tile = w.terrain.idx(V2::new(x, cells[0][1]));
            w.terrain.kind[tile] = cliff;
        }
        // A 3 m stride clears the first cliff but clipping its second
        // file to 2 m would put the first back on it. A 5 m stride
        // clears both endpoints. Both paths meet the first cliff at 1 m.
        for length in [3.0, 5.0] {
            let (m, p) = w.cell_resolve(0, V2::new(length, 0.0));
            assert!((0.99..1.0).contains(&m.x), "stride {length} yielded {m:?}");
            for (old, new) in cells.iter().zip(p) {
                assert_eq!(new, V2::new(old[0], old[1]) + m);
                assert_ne!(w.terrain.kind_at(new), cliff);
            }
        }
        // With x decreasing and y increasing, a corner endpoint belongs
        // to the next row and the current column.
        let corner = w.terrain.idx(V2::new(114.0, 104.0));
        w.terrain.kind[corner] = cliff;
        let (m, p) = w.cell_resolve(0, V2::new(-1.0, 1.0));
        assert!((0.99..1.0).contains(&m.y), "diagonal stride yielded {m:?}");
        assert_ne!(w.terrain.kind_at(p[0]), cliff);
    }

    // Isolate the hard pass after both cells have already been put back.
    // Their original positions still overlap by half a metre, so one or
    // both must yield. Cache marching before taking the lattice as in step.
    fn hard_pair(level: f32, cliff: bool) -> (f32, f32) {
        let mut w = crowded();
        w.tun.lattice_k = level;
        w.els[0].act = crate::world::Act::Moving;
        w.els[1].act = crate::world::Act::Idle;
        let latb = [w.lat_body(0), w.lat_body(1)];
        let marching = [w.lat_marching(0), w.lat_marching(1)];
        assert_eq!(marching, [true, false]);
        let priority: &[bool] = if level >= 4.0 { &marching } else { &[] };
        let mut l = std::mem::take(&mut w.lat);
        let (a, b) = (l.start[0] as usize, l.start[1] as usize);
        // Only the two facing edges of the friendly bodies are involved.
        l.n[..2].fill(1);
        let width = 0.5 * (l.cw[0] + l.cw[1]);
        let left = 1000.125;
        let right = left + width - 0.5;
        for (c, x) in [(a, left), (b, right)] {
            l.px[c] = x;
            l.py[c] = 950.0;
        }
        l.ox.clone_from(&l.px);
        l.oy.clone_from(&l.py);
        let mut held = vec![false; l.px.len()];
        if cliff {
            // A normal correction would take the marcher west across the
            // tile boundary. Exercise the actual terrain rollback first.
            l.px[a] = 999.75;
            let tile = w.terrain.idx(l.pos(a));
            w.terrain.kind[tile] = w.terrain.defs.iter().position(|d| d.foot >= 99.0).unwrap() as u8;
            let ground = vec![(Kind::Infantry, false); w.els.len()];
            let (rx, ry) = (l.ox.clone(), l.oy.clone());
            w.lattice_ground_hold(&mut l, &ground, w.env.wet, &rx, &ry, &mut held);
            assert!(held[a] && !held[b]);
            assert_eq!(l.px[a], left);
        }
        w.lattice_hard_more(&mut l, &[(0, 1)], &latb, &held, &[1.0, 1.0], priority, 2);
        assert!(l.px[b] - l.px[a] >= width - 0.01);
        (left - l.px[a], l.px[b] - right)
    }

    #[test]
    fn hard_pass_preserves_stationary_support_at_level_four() {
        let (a, b) = hard_pair(3.0, false);
        assert!(a > 0.2 && (a - b).abs() < 0.001);
        let (a, b) = hard_pair(4.0, false);
        assert!(a >= 0.49 && b == 0.0);
    }

    #[test]
    fn hard_pass_does_not_send_a_held_marcher_onto_a_cliff() {
        let (a, b) = hard_pair(4.0, true);
        assert!(a == 0.0 && b >= 0.49);
    }
}
