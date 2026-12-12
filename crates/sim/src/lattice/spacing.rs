//! Normal motion along a file or rank. A stationary obstacle limits the
//! cells behind it, but leaves them free to slide along its face.
use crate::geom::{Obb, V2};
use super::Lattice;

impl Lattice {
    /// The constraint is directed from a cell to the next on its right
    /// or to the one ahead. The distance along that axis matters even
    /// when the ranks have drifted sideways.
    pub(super) fn neighbour_axis(&self, i: usize, a: usize, b: usize) -> Option<(V2, f32)> {
        // A wheeling wing can have a different heading from its neighbour.
        // Its hinge uses the existing free-angle bond instead.
        if self.fa[a] != self.fa[b] {
            return None;
        }
        let f = self.forward(a);
        if self.row[a] == self.row[b] {
            Some((f.perp(), self.cw[i]))
        } else {
            Some((f, self.cd[i]))
        }
    }

    /// An ordered march translates the existing footprint. A cell cannot
    /// make progress by occupying the rank ahead of it. Leave changes of
    /// shape to the once-per-tick lattice and the explicit formation orders.
    pub(super) fn march_vector(
        &self, i: usize, p0: &[V2], friends: &[(V2, V2, f32, f32, usize)], mut step: V2,
    ) -> (V2, Option<usize>) {
        if friends.is_empty() {
            return (step, None);
        }
        let mut blocker = None;
        let (hw, hd) = (0.5 * self.cw[i], 0.5 * self.cd[i]);
        // Recheck the swept path after each slide. At an inside corner two
        // independent faces can leave no feasible forward motion.
        for _ in 0..super::CONTACT_SWEEPS {
            let mut first = 1.0;
            let mut stop = V2::ZERO;
            for (k, &c) in p0.iter().enumerate() {
                let fwd = self.forward(self.start[i] as usize + k);
                let a = Obb { c, fwd, right: fwd.perp(), hw, hd };
                for &(q, f, w, h, owner) in friends {
                    let r = hw + hd + w + h;
                    let d = q - c;
                    if d.x.abs() > r + step.x.abs() || d.y.abs() > r + step.y.abs() {
                        continue;
                    }
                    let b = Obb { c: q, fwd: f, right: f.perp(), hw: w, hd: h };
                    if let Some((t, cancel)) = first_contact(a, b, step) {
                        if t < first {
                            first = t;
                            stop = cancel;
                            blocker = Some(owner);
                        }
                    }
                }
            }
            if stop == V2::ZERO {
                return (step, blocker);
            }
            step = step - stop;
        }
        (V2::ZERO, blocker)
    }
}

/// Intersect the moving rectangles' time intervals on all four separating
/// axes. Use the face first encountered along the path. Choosing the least
/// overlap at the endpoint can push the last file *through* a short corner.
fn first_contact(a: Obb, b: Obb, step: V2) -> Option<(f32, V2)> {
    let delta = b.c - a.c;
    let (mut enter, mut exit) = (f32::NEG_INFINITY, 1.0f32);
    let mut normal = V2::ZERO;
    let mut gap = f32::NEG_INFINITY;
    let mut initial = V2::ZERO;
    for axis in [a.fwd, a.right, b.fwd, b.right] {
        let extent = a.proj_extent(axis) + b.proj_extent(axis);
        let d = delta.dot(axis);
        let v = step.dot(axis);
        if d.abs() - extent > gap {
            gap = d.abs() - extent;
            initial = if d >= 0.0 { axis } else { -axis };
        }
        if v.abs() < 1e-5 {
            if d.abs() >= extent - 1e-4 {
                return None;
            }
            continue;
        }
        let near = (d - extent.copysign(v)) / v;
        let far = (d + extent.copysign(v)) / v;
        if near > enter {
            enter = near;
            normal = axis;
        }
        exit = exit.min(far);
        if exit <= enter.max(0.0) {
            return None;
        }
    }
    // An existing squeeze may open or slide. Its depth cannot increase.
    if gap < 0.0 {
        let into = step.dot(initial);
        return (into > 1e-4).then_some((0.0, initial * into));
    }
    let cut = step.dot(normal) * (1.0 - enter);
    (enter >= 0.0 && cut.abs() > 1e-4).then_some((enter, normal * cut))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ends_of_a_long_rank_can_slide_without_squeezing_the_other_end() {
        let n = 24;
        let l = Lattice { start: vec![0], cw: vec![5.0], cd: vec![5.0], fa: vec![0.0; n], ..Default::default() };
        let before: Vec<_> = (0..n).map(|k| V2::new(k as f32 * 5.0, 0.0)).collect();
        for (end, dx) in [(0, -2.0), (n-1, 2.0)] {
            let q = before[end] + V2::new(5.0f32.copysign(dx), 0.0);
            let wall = [(q, V2::new(0.0, -1.0), 2.5, 2.5, 7)];
            assert_eq!(l.march_vector(0, &before, &wall, V2::new(dx, 1.0)), (V2::new(0.0, 1.0), Some(7)));
        }
    }

    #[test]
    fn a_stride_cannot_skip_a_narrow_cell_or_exit_through_its_short_edge() {
        let a = Obb::new(V2::ZERO, 0.0, 2.0, 2.0);
        let b = Obb::new(V2::new(2.5, 0.0), 0.0, 2.0, 2.0);
        assert_eq!(first_contact(a, b, V2::new(8.0, 0.0)), Some((0.0625, V2::new(7.5, 0.0))));
        assert_eq!(first_contact(a, b, V2::new(1.0, 1.9)), Some((0.5, V2::new(0.5, 0.0))));
        assert!(first_contact(a, b, V2::new(1.0, 4.0)).is_none());
        let beside = Obb { c: V2::new(1.95, 0.0), ..b };
        assert!(first_contact(a, beside, V2::new(-1.0, 0.0)).is_none());
        assert!(first_contact(a, beside, V2::new(0.0, 1.0)).is_none());
    }
}
