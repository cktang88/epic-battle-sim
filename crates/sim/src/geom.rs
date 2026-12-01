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
