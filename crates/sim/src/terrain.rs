//! Terrain: heightmap + terrain-type grid, painted from scenario shapes.
//! Provides movement cost, cover, slope, and line-of-sight queries.

use crate::data::{Kind, Registry, TerrainDef};
use crate::geom::{dist_point_segment, point_in_poly, V2};
use serde::{Deserialize, Serialize};
use crate::fmath::DetMath;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "snake_case")]
pub enum Shape {
    /// Axis-aligned or rotated rectangle: centre, size, rotation degrees.
    Rect { c: [f32; 2], size: [f32; 2], #[serde(default)] rot: f32 },
    Circle { c: [f32; 2], r: f32 },
    Poly { pts: Vec<[f32; 2]> },
    /// Polyline with width (roads, rivers, walls, hedges).
    Line { pts: Vec<[f32; 2]>, width: f32 },
}

impl Shape {
    pub fn contains(&self, p: V2) -> bool {
        match self {
            Shape::Rect { c, size, rot } => {
                let r = rot.to_radians();
                let d = p - V2::new(c[0], c[1]);
                let (s, co) = r.dsin_cos();
                let u = d.x * co + d.y * s;
                let v = -d.x * s + d.y * co;
                u.abs() <= size[0] * 0.5 && v.abs() <= size[1] * 0.5
            }
            Shape::Circle { c, r } => p.dist(V2::new(c[0], c[1])) <= *r,
            Shape::Poly { pts } => {
                let poly: Vec<V2> = pts.iter().map(|q| V2::new(q[0], q[1])).collect();
                point_in_poly(p, &poly)
            }
            Shape::Line { pts, width } => {
                for w in pts.windows(2) {
                    if dist_point_segment(p, V2::new(w[0][0], w[0][1]), V2::new(w[1][0], w[1][1])) <= width * 0.5 {
                        return true;
                    }
                }
                false
            }
        }
    }
    pub fn bbox(&self) -> (V2, V2) {
        let pts: Vec<[f32; 2]> = match self {
            Shape::Rect { c, size, .. } => {
                let r = 0.5 * (size[0] * size[0] + size[1] * size[1]).sqrt();
                vec![[c[0] - r, c[1] - r], [c[0] + r, c[1] + r]]
            }
            Shape::Circle { c, r } => vec![[c[0] - r, c[1] - r], [c[0] + r, c[1] + r]],
            Shape::Poly { pts } => pts.clone(),
            Shape::Line { pts, width } => pts
                .iter()
                .flat_map(|p| [[p[0] - width, p[1] - width], [p[0] + width, p[1] + width]])
                .collect(),
        };
        let mut lo = V2::new(f32::MAX, f32::MAX);
        let mut hi = V2::new(f32::MIN, f32::MIN);
        for p in pts {
            lo.x = lo.x.min(p[0]);
            lo.y = lo.y.min(p[1]);
            hi.x = hi.x.max(p[0]);
            hi.y = hi.y.max(p[1]);
        }
        (lo, hi)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Feature {
    pub terrain: String,
    #[serde(flatten)]
    pub shape: Shape,
}

/// Height primitives. Hills are elliptical gaussians; ridges are gaussian
/// cross-sections swept along a polyline; planes set a slope.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HeightOp {
    Hill { c: [f32; 2], r: [f32; 2], h: f32, #[serde(default)] rot: f32 },
    Ridge { pts: Vec<[f32; 2]>, width: f32, h: f32 },
    /// Linear ramp: height gradient (m per m) along a bearing (degrees).
    Tilt { bearing: f32, grade: f32 },
    /// Flatten / set height inside a shape (e.g. sea level, a plateau).
    Set { h: f32, #[serde(flatten)] shape: Shape },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapSpec {
    pub width: f32,
    pub height: f32,
    #[serde(default = "default_cell")]
    pub cell: f32,
    #[serde(default = "default_base")]
    pub base: String,
    #[serde(default)]
    pub heights: Vec<HeightOp>,
    #[serde(default)]
    pub features: Vec<Feature>,
}
fn default_cell() -> f32 {
    10.0
}
fn default_base() -> String {
    "open".into()
}

#[derive(Clone, Debug)]
pub struct Terrain {
    pub w: usize,
    pub h: usize,
    pub cell: f32,
    pub width: f32,
    pub height: f32,
    pub elev: Vec<f32>,
    pub kind: Vec<u8>,
    pub defs: Vec<TerrainDef>,
    /// Mutable damage/clearing state (engineers clear obstacles).
    pub version: u32,
    /// (Tuning::chariot_wheel_k) a chariot sinks in mud by its wheels, as a wheeled carriage does.
    pub chariot_wheel: bool,
}

impl Terrain {
    pub fn build(spec: &MapSpec, reg: &Registry) -> Result<Terrain, String> {
        let cell = spec.cell.max(2.0);
        let w = (spec.width / cell).ceil() as usize;
        let h = (spec.height / cell).ceil() as usize;
        let base = reg.terrain_id(&spec.base).ok_or_else(|| format!("unknown terrain {}", spec.base))? as u8;
        let mut t = Terrain {
            w,
            h,
            cell,
            width: spec.width,
            height: spec.height,
            elev: vec![0.0; w * h],
            kind: vec![base; w * h],
            defs: reg.terrain.clone(),
            version: 0,
            chariot_wheel: false,
        };
        for op in &spec.heights {
            t.apply_height(op);
        }
        for f in &spec.features {
            let id = reg.terrain_id(&f.terrain).ok_or_else(|| format!("unknown terrain {}", f.terrain))? as u8;
            let (lo, hi) = f.shape.bbox();
            let (x0, y0) = t.cell_of(lo);
            let (x1, y1) = t.cell_of(hi);
            for cy in y0..=y1 {
                for cx in x0..=x1 {
                    let p = t.center_of(cx, cy);
                    if f.shape.contains(p) {
                        t.kind[cy * w + cx] = id;
                    }
                }
            }
        }
        Ok(t)
    }

    fn apply_height(&mut self, op: &HeightOp) {
        for cy in 0..self.h {
            for cx in 0..self.w {
                let p = self.center_of(cx, cy);
                let i = cy * self.w + cx;
                match op {
                    HeightOp::Hill { c, r, h, rot } => {
                        let d = p - V2::new(c[0], c[1]);
                        let (s, co) = rot.to_radians().dsin_cos();
                        let u = (d.x * co + d.y * s) / r[0].max(1.0);
                        let v = (-d.x * s + d.y * co) / r[1].max(1.0);
                        let q = u * u + v * v;
                        if q < 9.0 {
                            self.elev[i] += h * (-q).dexp();
                        }
                    }
                    HeightOp::Ridge { pts, width, h } => {
                        let mut dmin = f32::MAX;
                        for wseg in pts.windows(2) {
                            let d = dist_point_segment(p, V2::new(wseg[0][0], wseg[0][1]), V2::new(wseg[1][0], wseg[1][1]));
                            dmin = dmin.min(d);
                        }
                        let q = dmin / width.max(1.0);
                        if q < 3.0 {
                            self.elev[i] += h * (-q * q).dexp();
                        }
                    }
                    HeightOp::Tilt { bearing, grade } => {
                        let dir = V2::from_bearing(bearing.to_radians());
                        self.elev[i] += p.dot(dir) * grade;
                    }
                    HeightOp::Set { h, shape } => {
                        if shape.contains(p) {
                            self.elev[i] = *h;
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub fn cell_of(&self, p: V2) -> (usize, usize) {
        let cx = (p.x / self.cell).floor().clamp(0.0, (self.w - 1) as f32) as usize;
        let cy = (p.y / self.cell).floor().clamp(0.0, (self.h - 1) as f32) as usize;
        (cx, cy)
    }
    #[inline]
    pub fn center_of(&self, cx: usize, cy: usize) -> V2 {
        V2::new((cx as f32 + 0.5) * self.cell, (cy as f32 + 0.5) * self.cell)
    }
    #[inline]
    pub fn idx(&self, p: V2) -> usize {
        let (cx, cy) = self.cell_of(p);
        cy * self.w + cx
    }
    #[inline]
    pub fn in_bounds(&self, p: V2) -> bool {
        p.x >= 0.0 && p.y >= 0.0 && p.x < self.width && p.y < self.height
    }
    #[inline]
    /// 0..1: how far the ground at p is a defensible strongpoint (walled farm, buildings, works).
    pub fn fortified_at(&self, p: V2) -> f32 {
        let d = self.def_at(p);
        crate::geom::smoothstep(1.3, 2.2, d.melee_def)
    }
    pub fn def_at(&self, p: V2) -> &TerrainDef {
        &self.defs[self.kind[self.idx(p)] as usize]
    }
    #[inline]
    pub fn kind_at(&self, p: V2) -> u8 {
        self.kind[self.idx(p)]
    }
    /// Bilinear elevation.
    pub fn elev_at(&self, p: V2) -> f32 {
        let fx = (p.x / self.cell - 0.5).clamp(0.0, (self.w - 1) as f32);
        let fy = (p.y / self.cell - 0.5).clamp(0.0, (self.h - 1) as f32);
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(self.w - 1);
        let y1 = (y0 + 1).min(self.h - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let e = |x: usize, y: usize| self.elev[y * self.w + x];
        let a = e(x0, y0) * (1.0 - tx) + e(x1, y0) * tx;
        let b = e(x0, y1) * (1.0 - tx) + e(x1, y1) * tx;
        a * (1.0 - ty) + b * ty
    }
    /// Slope (rise/run) encountered moving from p in direction dir.
    pub fn slope_along(&self, p: V2, dir: V2) -> f32 {
        let step = self.cell.max(5.0);
        (self.elev_at(p + dir * step) - self.elev_at(p - dir * step)) / (2.0 * step)
    }

    /// Movement cost multiplier for unit kind at p (>= 99 = impassable).
    pub fn move_cost(&self, p: V2, kind: Kind, tracked: bool, mounted: bool, wetness: f32) -> f32 {
        if !self.in_bounds(p) {
            return 999.0;
        }
        let d = self.def_at(p);
        let base = match kind {
            Kind::Infantry => {
                if mounted {
                    d.horse
                } else {
                    d.foot
                }
            }
            Kind::Cavalry | Kind::Chariot | Kind::Elephant => {
                if d.blocks_cav && kind != Kind::Elephant {
                    99.0
                } else {
                    d.horse
                }
            }
            Kind::Artillery | Kind::Engine => d.wheeled,
            Kind::Vehicle => {
                if tracked {
                    d.tracked
                } else {
                    d.wheeled
                }
            }
        };
        if base >= 99.0 {
            return base;
        }
        // Mud: wetness (0..1) x ground sensitivity. Horses & wheels suffer most. Men on foot are
        // slowed by the energy cost of sinking in (physio::effort_speed), not by a multiplier here.
        let mud_mult = match kind {
            Kind::Infantry if !mounted => 0.0,
            Kind::Infantry => 0.6,
            // (chariot_wheel_k) a chariot's weight rides on two narrow wheels, not on its horses'
            // hooves: on wet ground it sinks and sticks as a wheeled carriage does (Curtius 8.14.4:
            // the rain had made the plains slippery and unrideable, 'and the heavy, almost immobile
            // chariots stuck in the mire and the pools'; Arrian 5.15.2, from Ptolemy: the chariots
            // were 'heavy and slow in the retreat, and useless in the action itself on account of the
            // clayey ground'), so it takes the wheel's mud factor, not the horse's
            Kind::Chariot if self.chariot_wheel => 1.4,
            Kind::Cavalry | Kind::Chariot => 0.9,
            Kind::Elephant => 0.7,
            Kind::Artillery | Kind::Engine => 1.4,
            Kind::Vehicle => 0.5,
        };
        base * (1.0 + wetness * d.mud_sens * mud_mult)
    }

    /// Tobler-like slope speed factor (foot), harsher for wheels/horses.
    pub fn slope_factor(slope: f32, kind: Kind) -> f32 {
        let tob = (-3.5 * (slope + 0.05).abs()).dexp() / (-3.5f32 * 0.05).dexp();
        let k = match kind {
            Kind::Artillery | Kind::Engine => 1.6,
            Kind::Cavalry | Kind::Chariot | Kind::Elephant => 1.2,
            Kind::Vehicle => 0.7,
            _ => 1.0,
        };
        tob.dpowf(k).clamp(0.08, 1.15)
    }

    /// Line of sight between two points with observer/target heights above ground.
    /// Returns visibility factor 0..1 (attenuated by vegetation/buildings), 0 = blocked.
    pub fn los(&self, a: V2, ha: f32, b: V2, hb: f32) -> f32 {
        let d = b - a;
        let dist = d.len();
        if dist < self.cell * 1.5 {
            return 1.0;
        }
        let za = self.elev_at(a) + ha;
        let zb = self.elev_at(b) + hb;
        let step = self.cell.max(8.0);
        let n = (dist / step) as usize;
        let mut vis = 1.0f32;
        let ka = self.kind_at(a);
        let kb = self.kind_at(b);
        for i in 1..n {
            let t = i as f32 / n as f32;
            let p = a + d * t;
            let ground = self.elev_at(p);
            let line_z = za + (zb - za) * t;
            if ground > line_z + 0.3 {
                return 0.0;
            }
            let ki = self.kind_at(p);
            // Obstacle cover only counts if it isn't the cell the viewer/target occupies (edge of wood).
            if ki != ka && ki != kb {
                let td = &self.defs[ki as usize];
                if td.block_h > 0.0 && ground + td.block_h > line_z {
                    vis *= 1.0 - td.los_atten.min(1.0) * (step / 10.0);
                    if vis < 0.05 {
                        return 0.0;
                    }
                }
            }
        }
        vis.max(0.0)
    }

    /// Engineers/obstacle clearing: convert cells of `from` to `to` around p.
    pub fn clear_cell(&mut self, p: V2, from: u8, to: u8) -> bool {
        if !self.in_bounds(p) {
            return false;
        }
        let i = self.idx(p);
        if self.kind[i] == from {
            self.kind[i] = to;
            self.version += 1;
            return true;
        }
        false
    }
}
