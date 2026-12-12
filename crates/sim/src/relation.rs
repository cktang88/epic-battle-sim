//! Spatial claims from narratives. Intervals describe acceptable geometry on the
//! scenario's axes (right +x, down +y). Bounds are in metres.
use crate::geom::V2;
use serde::{Deserialize, Serialize};

type Band = [Option<f32>; 2];

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    X,
    Y,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Relation {
    Near {
        reference: String,
        within_m: f32,
    },
    /// Signed components of subject minus reference. Leave an unsupported
    /// direction unconstrained. A radial cap can also require proximity.
    Offset {
        reference: String,
        x: Option<Band>,
        y: Option<Band>,
        within_m: Option<f32>,
    },
    /// The two wings may be in either order.
    Between {
        a: String,
        b: String,
        axis: Axis,
    },
    /// Fixed landmarks constrain a region, possibly only on one axis.
    Sector {
        x: Option<Band>,
        y: Option<Band>,
    },
}

fn outside(v: f32, band: Option<Band>) -> f32 {
    let [lo, hi] = band.unwrap_or([None, None]);
    (lo.unwrap_or(v) - v).max(v - hi.unwrap_or(v)).max(0.0)
}

impl Relation {
    pub fn references(&self) -> Vec<&String> {
        match self {
            Self::Near { reference, .. } | Self::Offset { reference, .. } => vec![reference],
            Self::Between { a, b, .. } => vec![a, b],
            Self::Sector { .. } => vec![],
        }
    }

    pub fn validate(&self, subject: &str, leader: bool) -> Result<(), &'static str> {
        if !leader && self.references().iter().any(|name| name.as_str() == subject) {
            return Err("a command cannot be its own position reference");
        }
        match self {
            Self::Between { a, b, .. } if a == b => return Err("between needs two distinct references"),
            Self::Near { within_m: r, .. } | Self::Offset { within_m: Some(r), .. }
                if !r.is_finite() || *r <= 0.0 => return Err("within_m must be positive and finite"),
            _ => {}
        }
        if let Self::Offset { x, y, .. } | Self::Sector { x, y } = self {
            if x.is_none() && y.is_none() {
                return Err("supply an x or y interval");
            }
            for [lo, hi] in [*x, *y].into_iter().flatten() {
                if (lo.is_none() && hi.is_none()) || lo.zip(hi).is_some_and(|(a, b)| a > b)
                    || [lo, hi].into_iter().flatten().any(|n| !n.is_finite()) {
                    return Err("invalid position interval");
                }
            }
        }
        Ok(())
    }

    /// Report one miss per claim. The radial and component constraints can
    /// describe the same separation, so a miss on both costs only the larger one.
    pub fn measure(&self, p: V2, scale: f32, mut locate: impl FnMut(&str) -> Option<V2>) -> Option<(f32, bool, String)> {
        // An equal-ended interval means an estimated line, e.g. two wings
        // abreast. Its pass band is one source uncertainty, as for a point.
        // Order and range claims still require the stated side or interval.
        let rect = |v: V2, x: Option<Band>, y: Option<Band>| {
            let dx = outside(v.x, x);
            let dy = outside(v.y, y);
            let d = V2::new(dx, dy).len();
            let line = |b: Option<Band>| b.is_some_and(|[lo,hi]| lo == hi);
            (d, d <= scale && (dx == 0.0 || line(x)) && (dy == 0.0 || line(y)))
        };
        let result = match self {
            Self::Near { reference, within_m } => {
                let d = p.dist(locate(reference)?);
                ((d - within_m).max(0.0), d <= *within_m, format!("{d:.0} m from {reference}, limit {within_m} m"))
            }
            Self::Offset { reference, x, y, within_m } => {
                let delta = p - locate(reference)?;
                let radial = within_m.map_or(0.0, |r| (delta.len() - r).max(0.0));
                let (gap, pass) = rect(delta, *x, *y);
                // A wide uncertainty on an estimated distance behind a line
                // must never count a unit in front of the line as a pass.
                let side = |d: f32, band: Option<Band>| match band {
                    Some([Some(lo), Some(hi)]) if lo == hi && lo != 0.0 => d * lo > 0.0,
                    _ => true,
                };
                (gap.max(radial), pass && radial == 0.0 && side(delta.x, *x) && side(delta.y, *y),
                 format!("from {reference} Δx {:+.0} m, Δy {:+.0} m", delta.x, delta.y))
            }
            Self::Between { a, b, axis } => {
                let component = |v: V2| match axis { Axis::X => v.x, Axis::Y => v.y };
                let (u, v) = (component(locate(a)?), component(locate(b)?));
                let m = component(p);
                let gap = outside(m, Some([Some(u.min(v)), Some(u.max(v))]));
                (gap, gap == 0.0,
                 format!("{axis:?} {m:.0} m between {a} ({u:.0}) and {b} ({v:.0})"))
            }
            Self::Sector { x, y } => {
                let (gap, pass) = rect(p, *x, *y);
                (gap, pass, format!("sector at ({:.0},{:.0})", p.x, p.y))
            }
        };
        Some(result)
    }
}
