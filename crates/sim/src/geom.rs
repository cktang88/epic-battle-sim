//! 2D geometry. World coords in metres: x = east, y = south (screen-like).
//! Bearings in radians, 0 = north (−y), clockwise positive.

use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Mul, Neg, Sub};
use crate::fmath::DetMath;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

impl V2 {
    pub const ZERO: V2 = V2 { x: 0.0, y: 0.0 };
    #[inline]
    pub fn new(x: f32, y: f32) -> V2 {
        V2 { x, y }
    }
    #[inline]
    pub fn dot(self, o: V2) -> f32 {
        self.x * o.x + self.y * o.y
    }
    #[inline]
    pub fn cross(self, o: V2) -> f32 {
        self.x * o.y - self.y * o.x
    }
    #[inline]
    pub fn len2(self) -> f32 {
        self.dot(self)
    }
    #[inline]
    pub fn len(self) -> f32 {
        self.len2().sqrt()
    }
    #[inline]
    pub fn norm(self) -> V2 {
        let l = self.len();
        if l > 1e-6 {
            self * (1.0 / l)
        } else {
            V2::ZERO
        }
    }
    #[inline]
    pub fn dist(self, o: V2) -> f32 {
        (self - o).len()
    }
    /// Unit vector for a bearing.
    #[inline]
    pub fn from_bearing(b: f32) -> V2 {
        V2::new(b.dsin(), -b.dcos())
    }
    /// Bearing of this vector.
    #[inline]
    pub fn bearing(self) -> f32 {
        self.x.datan2(-self.y)
    }
    /// Right-hand perpendicular (for a facing vector this points to the unit's right).
    #[inline]
    pub fn perp(self) -> V2 {
        V2::new(-self.y, self.x)
    }
    #[inline]
    pub fn lerp(self, o: V2, t: f32) -> V2 {
        self + (o - self) * t
    }
}

impl Add for V2 {
    type Output = V2;
    #[inline]
    fn add(self, o: V2) -> V2 {
        V2::new(self.x + o.x, self.y + o.y)
    }
}
impl AddAssign for V2 {
    #[inline]
    fn add_assign(&mut self, o: V2) {
        self.x += o.x;
        self.y += o.y;
    }
}
impl Sub for V2 {
    type Output = V2;
    #[inline]
    fn sub(self, o: V2) -> V2 {
        V2::new(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for V2 {
    type Output = V2;
    #[inline]
    fn mul(self, s: f32) -> V2 {
        V2::new(self.x * s, self.y * s)
    }
}
impl Neg for V2 {
    type Output = V2;
    #[inline]
    fn neg(self) -> V2 {
        V2::new(-self.x, -self.y)
    }
}

/// Wrap angle to (−π, π].
#[inline]
pub fn wrap_angle(mut a: f32) -> f32 {
    use std::f32::consts::PI;
    while a > PI {
        a -= 2.0 * PI;
    }
    while a <= -PI {
        a += 2.0 * PI;
    }
    a
}

#[inline]
pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[inline]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp01((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).dexp())
}

/// Oriented rectangle: centre, facing bearing, frontage (width) and depth.
#[derive(Clone, Copy, Debug)]
pub struct Obb {
    pub c: V2,
    pub fwd: V2,
    pub right: V2,
    pub hw: f32,
    pub hd: f32,
}

impl Obb {
    pub fn new(c: V2, facing: f32, width: f32, depth: f32) -> Obb {
        let fwd = V2::from_bearing(facing);
        Obb { c, fwd, right: fwd.perp(), hw: width * 0.5, hd: depth * 0.5 }
    }
    /// Point to local (u = along right, v = along forward).
    #[inline]
    pub fn local(&self, p: V2) -> (f32, f32) {
        let d = p - self.c;
        (d.dot(self.right), d.dot(self.fwd))
    }
    /// (screen_k) The fractions [t0, t1] of the segment a -> b that lie inside the box, if any
    /// (slab clipping in the box's frame).
    pub fn seg_span(&self, a: V2, b: V2) -> Option<(f32, f32)> {
        let (au, av) = self.local(a);
        let (bu, bv) = self.local(b);
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for (p, q, h) in [(au, bu - au, self.hw), (av, bv - av, self.hd)] {
            if q.abs() < 1e-6 {
                if p.abs() > h {
                    return None;
                }
            } else {
                let (mut s0, mut s1) = ((-h - p) / q, (h - p) / q);
                if s0 > s1 {
                    std::mem::swap(&mut s0, &mut s1);
                }
                t0 = t0.max(s0);
                t1 = t1.min(s1);
                if t0 > t1 {
                    return None;
                }
            }
        }
        Some((t0, t1))
    }
    #[inline]
    pub fn radius(&self) -> f32 {
        (self.hw * self.hw + self.hd * self.hd).sqrt()
    }
    pub fn corners(&self) -> [V2; 4] {
        let r = self.right * self.hw;
        let f = self.fwd * self.hd;
        [self.c + f - r, self.c + f + r, self.c - f + r, self.c - f - r]
    }
    #[inline]
    pub fn proj_extent(&self, axis: V2) -> f32 {
        self.hw * self.right.dot(axis).abs() + self.hd * self.fwd.dot(axis).abs()
    }
    /// Cheap early-out for `gap` (no trig for the other box): true only when
    /// `self.gap(&Obb::new(c, f, w, d)) > t` is certain, whatever the facing f. `gap` is the largest
    /// separation over four axes, two of them this box's own; along those, the other box reaches
    /// no further than its half-diagonal. The 0.1 m margin covers rounding. False when unsure (or
    /// for NaN), so callers fall back to `gap`.
    #[inline]
    pub fn surely_clear_of(&self, c: V2, w: f32, d: f32, t: f32) -> bool {
        let dc = c - self.c;
        let r = 0.5 * (w * w + d * d).sqrt();
        let lb = (dc.dot(self.fwd).abs() - self.hd).max(dc.dot(self.right).abs() - self.hw) - r;
        lb > t + 0.1
    }
    /// `surely_clear_of` for a built box: true only when `self.gap(o) > t` (or `o.gap(self)`,
    /// the same up to rounding) is certain.
    #[inline]
    pub fn surely_apart_obb(&self, o: &Obb, t: f32) -> bool {
        let dc = o.c - self.c;
        let lb = (dc.dot(self.fwd).abs() - self.hd).max(dc.dot(self.right).abs() - self.hw) - o.radius();
        lb > t + 0.1
    }
    /// Separating-axis gap between two OBBs (negative = overlap depth).
    #[inline]
    pub fn gap(&self, o: &Obb) -> f32 {
        let d = o.c - self.c;
        let mut g = f32::MIN;
        for ax in [self.fwd, self.right, o.fwd, o.right] {
            let s = d.dot(ax).abs() - self.proj_extent(ax) - o.proj_extent(ax);
            if s > g {
                g = s;
            }
        }
        g
    }
    /// Separating-axis gap (as `gap`) and the axis it is measured on, pointing from `o` toward this
    /// box: the shortest way to move this box out of `o` (the minimum translation axis).
    pub fn gap_axis(&self, o: &Obb) -> (f32, V2) {
        let d = self.c - o.c;
        let mut g = f32::MIN;
        let mut best = self.fwd;
        for ax in [self.fwd, self.right, o.fwd, o.right] {
            let s = d.dot(ax).abs() - self.proj_extent(ax) - o.proj_extent(ax);
            if s > g {
                g = s;
                best = if d.dot(ax) >= 0.0 { ax } else { -ax };
            }
        }
        (g, best)
    }
    /// Area common to the two boxes (m^2): this box's outline clipped to the other's four sides.
    pub fn overlap_area(&self, o: &Obb) -> f32 {
        let mut poly: Vec<V2> = self.corners().to_vec();
        for (n, h) in [(o.fwd, o.hd), (-o.fwd, o.hd), (o.right, o.hw), (-o.right, o.hw)] {
            let lim = o.c.dot(n) + h;
            let mut out = Vec::with_capacity(poly.len() + 2);
            for i in 0..poly.len() {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                let (da, db) = (a.dot(n) - lim, b.dot(n) - lim);
                if da <= 0.0 {
                    out.push(a);
                }
                if da * db < 0.0 {
                    out.push(a + (b - a) * (da / (da - db)));
                }
            }
            poly = out;
            if poly.len() < 3 {
                return 0.0;
            }
        }
        let mut a2 = 0.0;
        for i in 0..poly.len() {
            a2 += poly[i].cross(poly[(i + 1) % poly.len()]);
        }
        0.5 * a2.abs()
    }
    /// Overlap length of the two boxes projected on `axis`.
    pub fn overlap_on(&self, o: &Obb, axis: V2) -> f32 {
        let a0 = self.c.dot(axis);
        let ea = self.proj_extent(axis);
        let b0 = o.c.dot(axis);
        let eb = o.proj_extent(axis);
        ((a0 + ea).min(b0 + eb) - (a0 - ea).max(b0 - eb)).max(0.0)
    }
    /// (outward normal, tangent, distance of the face from the centre, half-length) of face `k`:
    /// 0 front, 1 left, 2 right, 3 rear.
    pub fn face(&self, k: u8) -> (V2, V2, f32, f32) {
        match k {
            0 => (self.fwd, self.right, self.hd, self.hw),
            1 => (-self.right, self.fwd, self.hw, self.hd),
            2 => (self.right, self.fwd, self.hw, self.hd),
            _ => (-self.fwd, self.right, self.hd, self.hw),
        }
    }
    /// Face of this box that body `o` touches, from the aspect label (0 front, 1 flank, 2 rear):
    /// a flank contact is on the side where `o`'s centre lies.
    pub fn face_of(&self, asp: u8, o: &Obb) -> u8 {
        match asp {
            1 => if self.local(o.c).0 < 0.0 { 1 } else { 2 },
            2 => 3,
            _ => 0,
        }
    }
    /// Length of face `k` of this box along which box `o` lies within the contact band: the part of
    /// `o` between `inner` m behind the face line and `tol` m in front of it, projected on the face
    /// and clipped to the face's own length. This is the stretch of this body's face that has enemy
    /// men in reach of it, not the projection of the whole enemy box on some axis.
    pub fn face_contact(&self, k: u8, o: &Obb, tol: f32, inner: f32) -> f32 {
        let (n, t, h, l) = self.face(k);
        let base = self.c.dot(n);
        let (lo_n, hi_n) = (base + h - inner, base + h + tol);
        // clip o's polygon to the slab lo_n <= p.n <= hi_n (Sutherland-Hodgman, two half-planes)
        let mut poly: Vec<V2> = o.corners().to_vec();
        for (lim, keep_above) in [(lo_n, true), (hi_n, false)] {
            let inside = |p: V2| if keep_above { p.dot(n) >= lim } else { p.dot(n) <= lim };
            let mut out = Vec::with_capacity(poly.len() + 2);
            for i in 0..poly.len() {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                let (ia, ib) = (inside(a), inside(b));
                if ia {
                    out.push(a);
                }
                if ia != ib {
                    let (da, db) = (a.dot(n) - lim, b.dot(n) - lim);
                    let s = da / (da - db);
                    out.push(a + (b - a) * s);
                }
            }
            poly = out;
            if poly.is_empty() {
                return 0.0;
            }
        }
        let c0 = self.c.dot(t);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for p in &poly {
            let u = p.dot(t) - c0;
            lo = lo.min(u);
            hi = hi.max(u);
        }
        (hi.min(l) - lo.max(-l)).max(0.0)
    }
    pub fn contains(&self, p: V2) -> bool {
        let (u, v) = self.local(p);
        u.abs() <= self.hw && v.abs() <= self.hd
    }
    /// Parameter interval [t0, t1] (0..1 along a->b) where the segment a-b lies inside the box
    /// (slab method), or None.
    pub fn clip_segment(&self, a: V2, b: V2) -> Option<(f32, f32)> {
        let (ua, va) = self.local(a);
        let (ub, vb) = self.local(b);
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for (p0, d, h) in [(ua, ub - ua, self.hw), (va, vb - va, self.hd)] {
            if d.abs() < 1e-9 {
                if p0.abs() > h {
                    return None;
                }
            } else {
                let (mut s0, mut s1) = ((-h - p0) / d, (h - p0) / d);
                if s0 > s1 {
                    std::mem::swap(&mut s0, &mut s1);
                }
                t0 = t0.max(s0);
                t1 = t1.min(s1);
                if t0 > t1 {
                    return None;
                }
            }
        }
        Some((t0, t1))
    }
}

/// Aspect from which a threat at `p` engages box `b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Aspect {
    Front,
    Flank,
    Rear,
}

pub fn aspect_of(b: &Obb, p: V2, attacker_half_width: f32) -> Aspect {
    let (u, v) = b.local(p);
    let lateral_slack = attacker_half_width * 0.5;
    // how far beyond the end of the line the point lies
    let ex = u.abs() - b.hw - lateral_slack;
    if ex <= 0.0 {
        // within my width: only a point behind my rear rank is in my rear; a point inside my own
        // footprint belongs to a body pressing into me (overlapping, rotated bodies), not behind me
        return if v >= -b.hd { Aspect::Front } else { Aspect::Rear };
    }
    // beyond the end: measured from the end of the line, more ahead than beside = still frontal
    // (a diagonal-front enemy is engaged by the end files, it does not threaten the flank)
    if v >= ex {
        Aspect::Front
    } else if v < -b.hd - 0.5 * ex {
        Aspect::Rear
    } else {
        Aspect::Flank
    }
}

/// Aspect of body `o` relative to body `b`, judged at the point where `o` actually touches /
/// approaches `b` (its nearest point), not at its centre: a deep column's centre lies far behind its
/// front, and judging by it makes a frontal collision look like a flank attack.
pub fn aspect_obb(b: &Obb, o: &Obb) -> Aspect {
    let (u, v) = o.local(b.c);
    let p = o.c + o.right * u.clamp(-o.hw, o.hw) + o.fwd * v.clamp(-o.hd, o.hd);
    aspect_of(b, p, 0.0)
}

pub fn point_in_poly(p: V2, poly: &[V2]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y + 1e-12) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn dist_point_segment(p: V2, a: V2, b: V2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.len2().max(1e-9)).clamp(0.0, 1.0);
    p.dist(a + ab * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_inside_my_footprint_is_not_my_rear() {
        let b = Obb::new(V2::new(0.0, 0.0), 0.0, 100.0, 10.0);
        // a point 2 m behind the centre line but inside the body's depth
        let p = b.c - b.fwd * 2.0;
        assert_eq!(aspect_of(&b, p, 0.0), Aspect::Front);
        let q = b.c - b.fwd * 12.0;
        assert_eq!(aspect_of(&b, q, 0.0), Aspect::Rear);
    }
}

/// The ground a body's men, horses, beasts or cars actually stand on (phys.rs `occ`). In close
/// order it is the whole footprint (`nu` 0). In open order it is a lattice: `nu` files by `nv`
/// ranks of elements, each `ew` by `ed` m, one at the centre of each file-by-rank cell of the
/// footprint (an elephant 3 x 6 m in its 30 m interval, a skirmisher in his 3 m file). The ground
/// between the elements is interval: a friend may pass through it (Polybius 15.9.7-10, 15.12.4).
#[derive(Clone, Copy, Debug)]
pub struct Occ {
    pub b: Obb,
    pub nu: u32,
    pub nv: u32,
    pub ew: f32,
    pub ed: f32,
}

impl Occ {
    pub fn solid(b: Obb) -> Occ {
        Occ { b, nu: 0, nv: 0, ew: 0.0, ed: 0.0 }
    }
    pub fn lattice(&self) -> bool {
        self.nu > 0
    }
    /// The element of file k, rank l.
    pub fn elem(&self, k: u32, l: u32) -> Obb {
        let pu = 2.0 * self.b.hw / self.nu as f32;
        let pv = 2.0 * self.b.hd / self.nv as f32;
        let u = -self.b.hw + (k as f32 + 0.5) * pu;
        let v = -self.b.hd + (l as f32 + 0.5) * pv;
        Obb { c: self.b.c + self.b.right * u + self.b.fwd * v, fwd: self.b.fwd, right: self.b.right, hw: 0.5 * self.ew.min(pu), hd: 0.5 * self.ed.min(pv) }
    }
    /// The elements that may lie within `m` of box `o`: for each rank whose elements' band (widened
    /// by m) cuts `o`, the files whose elements (widened by m) meet the part of `o` in that band (the
    /// band cut out of a convex box is convex, so its extent along the front is exact). Of a run of
    /// more than 64 files (only a long loose line of men has one) only the two ends, the middle and
    /// the file nearest `o`'s centre are kept. A solid footprint gives itself.
    pub fn near(&self, o: &Obb, m: f32, out: &mut Vec<Obb>) {
        out.clear();
        if !self.lattice() {
            out.push(self.b);
            return;
        }
        let b = &self.b;
        let pu = 2.0 * b.hw / self.nu as f32;
        let pv = 2.0 * b.hd / self.nv as f32;
        let (eu, ev) = (0.5 * self.ew.min(pu), 0.5 * self.ed.min(pv));
        let poly: Vec<(f32, f32)> = o.corners().iter().map(|&p| b.local(p)).collect();
        let (vmin, vmax) = poly.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        let (oc_u, _) = b.local(o.c);
        let lo = (((vmin - ev - m + b.hd) / pv - 0.5).ceil().max(0.0)) as i64;
        let hi = (((vmax + ev + m + b.hd) / pv - 0.5).floor()).min(self.nv as f32 - 1.0) as i64;
        for l in lo..=hi {
            let vc = -b.hd + (l as f32 + 0.5) * pv;
            let Some((u0, u1)) = clip_u_range(&poly, vc - ev - m, vc + ev + m) else { continue };
            let k0 = (((u0 - m - eu + b.hw) / pu - 0.5).ceil().max(0.0)) as i64;
            let k1 = (((u1 + m + eu + b.hw) / pu - 0.5).floor()).min(self.nu as f32 - 1.0) as i64;
            if k1 < k0 {
                continue;
            }
            if k1 - k0 < 64 {
                for k in k0..=k1 {
                    out.push(self.elem(k as u32, l as u32));
                }
            } else {
                let kc = (((oc_u + b.hw) / pu - 0.5).round() as i64).clamp(k0, k1);
                let mut ks = [k0, k1, (k0 + k1) / 2, kc];
                ks.sort_unstable();
                for (n, &k) in ks.iter().enumerate() {
                    if n == 0 || k != ks[n - 1] {
                        out.push(self.elem(k as u32, l as u32));
                    }
                }
            }
        }
    }
}

/// The extent along u of the convex polygon `poly` (local (u, v) points) cut to v0 <= v <= v1.
fn clip_u_range(poly: &[(f32, f32)], v0: f32, v1: f32) -> Option<(f32, f32)> {
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if a.1 >= v0 && a.1 <= v1 {
            lo = lo.min(a.0);
            hi = hi.max(a.0);
        }
        // where the edge crosses each limit
        for v in [v0, v1] {
            if (a.1 - v) * (b.1 - v) < 0.0 {
                let t = (v - a.1) / (b.1 - a.1);
                let u = a.0 + t * (b.0 - a.0);
                lo = lo.min(u);
                hi = hi.max(u);
            }
        }
    }
    (lo <= hi).then_some((lo, hi))
}

/// Margin within which `occ_gap_axis` measures the gap between lattice elements exactly; a lattice
/// further than this from the other body reports at least this.
pub const OCC_NEAR: f32 = 2.0;

/// Separation of two occupied grounds for the "no deeper" tests of a move or a turn: the gap when
/// they are clear, else minus the summed depth by which each element stands in the other's (so that
/// a move bringing a second beast onto a friend's ground counts as deeper, though the first stands
/// deeper still).
pub fn occ_sep(a: &Occ, b: &Occ) -> f32 {
    if !a.lattice() && !b.lattice() {
        return a.b.gap(&b.b);
    }
    let g = a.b.gap(&b.b);
    if g > OCC_NEAR {
        return g;
    }
    let (mut best, mut pen) = (f32::MAX, 0.0f32);
    let mut ea: Vec<Obb> = Vec::new();
    let mut eb: Vec<Obb> = Vec::new();
    a.near(&b.b, OCC_NEAR, &mut ea);
    for x in &ea {
        b.near(x, OCC_NEAR, &mut eb);
        for y in &eb {
            let r = x.gap(y);
            best = best.min(r);
            if r < 0.0 {
                pen -= r;
            }
        }
    }
    if pen > 0.0 {
        -pen
    } else if best == f32::MAX {
        g.max(OCC_NEAR)
    } else {
        best
    }
}

/// Gap between the occupied grounds of two bodies (negative: the depth by which an element of the
/// one stands in an element of the other), and the axis pointing from b toward a along which a
/// moves out (as `Obb::gap_axis`). Exact when the two are within OCC_NEAR of each other; else a
/// lower bound of at least the footprints' own gap.
pub fn occ_gap_axis(a: &Occ, b: &Occ) -> (f32, V2) {
    let (g, ax) = a.b.gap_axis(&b.b);
    if (!a.lattice() && !b.lattice()) || g > OCC_NEAR {
        return (g, ax);
    }
    let mut best = (f32::MAX, ax);
    let mut ea: Vec<Obb> = Vec::new();
    let mut eb: Vec<Obb> = Vec::new();
    a.near(&b.b, OCC_NEAR, &mut ea);
    for x in &ea {
        b.near(x, OCC_NEAR, &mut eb);
        for y in &eb {
            let r = x.gap_axis(y);
            if r.0 < best.0 {
                best = r;
            }
        }
    }
    if best.0 == f32::MAX {
        (g.max(OCC_NEAR), ax)
    } else {
        best
    }
}
