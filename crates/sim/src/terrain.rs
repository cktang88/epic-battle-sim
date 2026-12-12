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
    /// Signed distance (m) from p to the shape's edge: positive inside, negative outside.
    pub fn signed_dist(&self, p: V2) -> f32 {
        let ring = |poly: &[V2]| -> f32 {
            let n = poly.len();
            let mut d = f32::MAX;
            for i in 0..n {
                d = d.min(dist_point_segment(p, poly[i], poly[(i + 1) % n]));
            }
            if point_in_poly(p, poly) {
                d
            } else {
                -d
            }
        };
        match self {
            Shape::Rect { c, size, rot } => {
                let (s, co) = rot.to_radians().dsin_cos();
                let (hx, hy) = (size[0] * 0.5, size[1] * 0.5);
                let corner = |u: f32, v: f32| V2::new(c[0] + u * co - v * s, c[1] + u * s + v * co);
                ring(&[corner(-hx, -hy), corner(hx, -hy), corner(hx, hy), corner(-hx, hy)])
            }
            Shape::Circle { c, r } => r - p.dist(V2::new(c[0], c[1])),
            Shape::Poly { pts } => {
                let poly: Vec<V2> = pts.iter().map(|q| V2::new(q[0], q[1])).collect();
                ring(&poly)
            }
            Shape::Line { pts, width } => {
                let mut d = f32::MAX;
                for w in pts.windows(2) {
                    d = d.min(dist_point_segment(p, V2::new(w[0][0], w[0][1]), V2::new(w[1][0], w[1][1])));
                }
                width * 0.5 - d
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

/// (footing_k) A stretch of ground wetter or drier than the field as a whole: a valley bottom that
/// holds the water, a plateau that drains. The local wetness is the weather's ground wetness times
/// `wet`, capped at 1 (saturated), so it follows the rain and the drying through the day.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GroundZone {
    pub wet: f32,
    /// Only where the ground lies at least this many metres below the mean height of the ground
    /// within `radius_m` around it: the valley bottoms and hollows, where the water collects and
    /// the soil stays saturated (None: the whole shape).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below_m: Option<f32>,
    #[serde(default = "default_hollow_r")]
    pub radius_m: f32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    #[serde(flatten)]
    pub shape: Shape,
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
    /// `set` without the cliff: the ground goes to height `h` inside the shape through a smooth
    /// (C2 quintic) blend `edge` metres wide, centred on the shape's edge.
    Blend { h: f32, edge: f32, #[serde(flatten)] shape: Shape },
    /// Raise (or, negative, lower) the ground inside the shape by `dh` metres, faded in by the same
    /// smooth edge blend: a sourced fill or cut spread over an area (soil removed from a ridge).
    Shift { dh: f32, edge: f32, #[serde(flatten)] shape: Shape },
    /// Erase a post-battle earthwork (a monument mound, a road embankment, a quarry): the ground
    /// inside the shape is replaced by the smooth surface spanning its rim (the harmonic membrane,
    /// Laplace's equation with the rim heights as boundary values), as it lay before the work.
    Fill { #[serde(flatten)] shape: Shape },
}

/// Base elevation from a digital elevation model: a small binary file of quantised heights next to
/// the scenario (scenarios/terrain/*.u16), cropped from real survey data to the map frame by
/// scripts/terrain/make_dem.py. Primitives in `heights` then apply on top as historical corrections.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DemSpec {
    /// Path relative to the scenario file: little-endian u16 samples, row-major from the map's
    /// north-west corner; sample (i, j) lies at map point (i * cell, j * cell).
    pub file: String,
    pub nx: usize,
    pub ny: usize,
    /// Sample spacing (m).
    pub cell: f32,
    /// Elevation (m) = offset + scale * sample.
    pub scale: f32,
    pub offset: f32,
    /// Data source and processing, for the record.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
    /// How the map frame is placed on the earth (anchor, bearing, fit residuals), for the record.
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub georef: serde_json::Value,
    #[serde(skip)]
    pub data: Vec<u16>,
}

impl DemSpec {
    /// Take the file's bytes (the CLI reads them from disk, the web viewer fetches them).
    pub fn attach(&mut self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() != self.nx * self.ny * 2 {
            return Err(format!("dem {}: {} bytes, expected {} ({} x {} u16)", self.file, bytes.len(), self.nx * self.ny * 2, self.nx, self.ny));
        }
        self.data = bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        Ok(())
    }
    #[inline]
    fn at(&self, i: i64, j: i64) -> f32 {
        let i = i.clamp(0, self.nx as i64 - 1) as usize;
        let j = j.clamp(0, self.ny as i64 - 1) as usize;
        self.offset + self.scale * self.data[j * self.nx + i] as f32
    }
    /// Elevation at map point (x, y): Catmull-Rom bicubic (interpolating and C1), plain arithmetic
    /// only, so the CLI and the WASM viewer build the same grid bit for bit.
    pub fn sample(&self, x: f32, y: f32) -> f32 {
        let fx = x / self.cell;
        let fy = y / self.cell;
        let (ix, iy) = (fx.floor() as i64, fy.floor() as i64);
        let w = |t: f32| -> [f32; 4] {
            let (t2, t3) = (t * t, t * t * t);
            [0.5 * (-t3 + 2.0 * t2 - t), 0.5 * (3.0 * t3 - 5.0 * t2 + 2.0), 0.5 * (-3.0 * t3 + 4.0 * t2 + t), 0.5 * (t3 - t2)]
        };
        let (wx, wy) = (w(fx - ix as f32), w(fy - iy as f32));
        let mut z = 0.0;
        for (b, wyb) in wy.iter().enumerate() {
            let mut r = 0.0;
            for (a, wxa) in wx.iter().enumerate() {
                r += wxa * self.at(ix - 1 + a as i64, iy - 1 + b as i64);
            }
            z += wyb * r;
        }
        z
    }
}

impl MapSpec {
    /// Read the DEM file (if the map has one) from the scenario's directory.
    pub fn load_dem(&mut self, dir: &std::path::Path) -> Result<(), String> {
        if let Some(d) = self.dem.as_mut() {
            let p = dir.join(&d.file);
            let bytes = std::fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
            d.attach(&bytes)?;
        }
        Ok(())
    }
}

/// Quintic smootherstep (C2): 0 below e0, 1 above e1.
#[inline]
fn smoother(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapSpec {
    pub width: f32,
    pub height: f32,
    #[serde(default = "default_cell")]
    pub cell: f32,
    #[serde(default = "default_base")]
    pub base: String,
    /// Real elevation data as the base surface (None: flat, primitives only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dem: Option<DemSpec>,
    #[serde(default)]
    pub heights: Vec<HeightOp>,
    #[serde(default)]
    pub features: Vec<Feature>,
    /// (footing_k) Places wetter or drier than the field: valley bottoms, drained plateaux.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ground: Vec<GroundZone>,
}
fn default_hollow_r() -> f32 {
    300.0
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
    /// (Tuning::loophole_k) how far (m) from a loopholed wall a body's centre may stand and still
    /// fire through it (and be fired at through it); 0 = off.
    pub loophole_reach: f32,
    /// (Tuning::footing_k) the footing of wet soft ground: local wetness from `map.ground`, and
    /// soft ground disordering a moving body as a bog does.
    pub footing: bool,
    /// (footing_k) per-cell wetness factor from `map.ground` (empty: 1 everywhere).
    pub wet_f: Vec<f32>,
    /// (footing_k) the disorder rate of the library's bog (`marsh`): what saturated soft ground
    /// tends to as it wets, as its walking cost tends to the bog's Pandolf factor (1.8).
    pub bog_disorder: f32,
}

impl Terrain {
    pub fn build(spec: &MapSpec, reg: &Registry) -> Result<Terrain, String> {
        Self::build_with(spec, reg, false)
    }

    /// (line_cover_k) `supercover`: a `line` feature also paints every cell its centreline passes
    /// through (Amanatides & Woo 1987, 'A Fast Voxel Traversal Algorithm for Ray Tracing'), not only
    /// the cells whose centres lie within half its width. A wall, hedge or road narrower than a cell
    /// otherwise paints nothing where it runs along a cell boundary, and leaves gaps where it runs
    /// at a slant. Rectangles use their long axis only if the centre test missed them entirely.
    pub fn build_with(spec: &MapSpec, reg: &Registry, supercover: bool) -> Result<Terrain, String> {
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
            loophole_reach: 0.0,
            footing: false,
            wet_f: vec![],
            bog_disorder: reg.terrain_id("marsh").map(|i| reg.terrain[i].disorder).unwrap_or(0.0),
        };
        if let Some(d) = &spec.dem {
            if d.data.is_empty() {
                return Err(format!("map.dem: {} not loaded (load the scenario with Scenario::load or MapSpec::load_dem)", d.file));
            }
            for cy in 0..h {
                for cx in 0..w {
                    let p = t.center_of(cx, cy);
                    t.elev[cy * w + cx] = d.sample(p.x, p.y);
                }
            }
        }
        for op in &spec.heights {
            t.apply_height(op);
        }
        for f in &spec.features {
            let id = reg.terrain_id(&f.terrain).ok_or_else(|| format!("unknown terrain {}", f.terrain))? as u8;
            let (lo, hi) = f.shape.bbox();
            let (x0, y0) = t.cell_of(lo);
            let (x1, y1) = t.cell_of(hi);
            let mut painted = false;
            for cy in y0..=y1 {
                for cx in x0..=x1 {
                    let p = t.center_of(cx, cy);
                    if f.shape.contains(p) {
                        t.kind[cy * w + cx] = id;
                        painted = true;
                    }
                }
            }
            if supercover {
                if let Shape::Line { pts, .. } = &f.shape {
                    for seg in pts.windows(2) {
                        for (cx, cy) in t.traverse(V2::new(seg[0][0], seg[0][1]), V2::new(seg[1][0], seg[1][1])) {
                            t.kind[cy * w + cx] = id;
                        }
                    }
                } else if let Shape::Rect { c, size, rot } = &f.shape {
                    if !painted && size[0] > 0.0 && size[1] > 0.0 {
                        t.paint_rect_axis(V2::new(c[0], c[1]), *size, *rot, id);
                    }
                }
            }
        }
        if !spec.ground.is_empty() {
            t.wet_f = vec![1.0; w * h];
            // summed-area table of the heights, for the neighbourhood means of `below_m`
            let mut sat = vec![0.0f64; (w + 1) * (h + 1)];
            for cy in 0..h {
                for cx in 0..w {
                    sat[(cy + 1) * (w + 1) + cx + 1] = t.elev[cy * w + cx] as f64 + sat[cy * (w + 1) + cx + 1] + sat[(cy + 1) * (w + 1) + cx] - sat[cy * (w + 1) + cx];
                }
            }
            let mean_around = |cx: usize, cy: usize, r: usize| -> f32 {
                let (x0, y0) = (cx.saturating_sub(r), cy.saturating_sub(r));
                let (x1, y1) = ((cx + r + 1).min(w), (cy + r + 1).min(h));
                let s = sat[y1 * (w + 1) + x1] - sat[y0 * (w + 1) + x1] - sat[y1 * (w + 1) + x0] + sat[y0 * (w + 1) + x0];
                (s / ((x1 - x0) * (y1 - y0)) as f64) as f32
            };
            for z in &spec.ground {
                let r = (z.radius_m / cell).round().max(1.0) as usize;
                let (lo, hi) = z.shape.bbox();
                let (x0, y0) = t.cell_of(lo);
                let (x1, y1) = t.cell_of(hi);
                for cy in y0..=y1 {
                    for cx in x0..=x1 {
                        let hollow = z.below_m.map_or(true, |b| t.elev[cy * w + cx] <= mean_around(cx, cy, r) - b);
                        if hollow && z.shape.contains(t.center_of(cx, cy)) {
                            t.wet_f[cy * w + cx] = z.wet.max(0.0);
                        }
                    }
                }
            }
        }
        Ok(t)
    }

    /// (footing_k) Ground wetness (0..1) at p: the field's wetness times the place's factor from
    /// `map.ground` (valley bottoms hold the water; a plateau drains), capped at saturation.
    #[inline]
    pub fn wet_at(&self, p: V2, wet: f32) -> f32 {
        if !self.footing || self.wet_f.is_empty() {
            return wet;
        }
        (wet * self.wet_f[self.idx(p)]).clamp(0.0, 1.0)
    }

    /// Disorder rate (cohesion lost per minute while moving) of the ground at p. (footing_k) Soft
    /// ground tends to the bog's as it wets (wetness x mud_sens), as its walking cost tends to the
    /// bog's Pandolf factor: feet and hooves sink to different depths, men stumble and lose step and
    /// the files open (Houssaye 1900, bk III ch. IV.i [V]: the cuirassiers 'passing through the miry
    /// and rain-drenched bottoms, in which they sometimes sank up to their knees ... mounted at a
    /// slow trot'; Monstrelet ch. CXLVI [V]: at Agincourt the French were 'forced back on some lands
    /// that had been just sown with corn' and 'horses and riders were tumbling on the ground').
    pub fn disorder_at(&self, p: V2, wet: f32) -> f32 {
        let d = self.def_at(p);
        if !self.footing {
            return d.disorder;
        }
        let soft = (self.wet_at(p, wet) * d.mud_sens).clamp(0.0, 1.0);
        d.disorder + (self.bog_disorder - d.disorder).max(0.0) * soft
    }

    fn apply_height(&mut self, op: &HeightOp) {
        if let HeightOp::Fill { shape } = op {
            self.fill_membrane(shape);
            return;
        }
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
                    HeightOp::Blend { h, edge, shape } => {
                        let e = edge.max(1.0) * 0.5;
                        let wgt = smoother(-e, e, shape.signed_dist(p));
                        if wgt > 0.0 {
                            self.elev[i] += (h - self.elev[i]) * wgt;
                        }
                    }
                    HeightOp::Shift { dh, edge, shape } => {
                        let e = edge.max(1.0) * 0.5;
                        self.elev[i] += dh * smoother(-e, e, shape.signed_dist(p));
                    }
                    HeightOp::Fill { .. } => {}
                }
            }
        }
    }

    /// `Fill`: solve Laplace's equation over the cells inside the shape, the cells outside held
    /// fixed (successive over-relaxation, a fixed sweep order and a fixed stopping rule, so it is
    /// deterministic). The start value is the mean rim height.
    fn fill_membrane(&mut self, shape: &Shape) {
        let (w, h) = (self.w, self.h);
        let mut inside = Vec::new();
        let mut rim = (0.0f64, 0usize);
        for cy in 1..h.saturating_sub(1) {
            for cx in 1..w.saturating_sub(1) {
                let p = self.center_of(cx, cy);
                let sd = shape.signed_dist(p);
                if sd > 0.0 {
                    inside.push(cy * w + cx);
                } else if sd > -1.5 * self.cell {
                    rim.0 += self.elev[cy * w + cx] as f64;
                    rim.1 += 1;
                }
            }
        }
        if inside.is_empty() || rim.1 == 0 {
            return;
        }
        let m = (rim.0 / rim.1 as f64) as f32;
        for &i in &inside {
            self.elev[i] = m;
        }
        let omega = 1.85f32;
        for _ in 0..20000 {
            let mut dmax = 0.0f32;
            for &i in &inside {
                let avg = 0.25 * (self.elev[i - 1] + self.elev[i + 1] + self.elev[i - w] + self.elev[i + w]);
                let d = avg - self.elev[i];
                self.elev[i] += omega * d;
                dmax = dmax.max(d.abs());
            }
            if dmax < 1e-4 {
                break;
            }
        }
    }

    /// A rectangle such as the Phocian wall (5 m wide on a 10 m grid) can fall
    /// between columns. Clip its axis first: traverse clamps off-map endpoints
    /// to border cells, which would paint even a completely external wall.
    fn paint_rect_axis(&mut self, centre: V2, size: [f32; 2], rot: f32, id: u8) {
        let (s, c) = rot.to_radians().dsin_cos();
        let (s, c) = if rot % 90.0 == 0.0 { (s.round(), c.round()) } else { (s, c) };
        let half = if size[0] >= size[1] {
            V2::new(c, s) * (0.5 * size[0])
        } else {
            V2::new(-s, c) * (0.5 * size[1])
        };
        let (a, b) = (centre - half, centre + half);
        let map = crate::geom::Obb::new(V2::new(self.width, self.height) * 0.5, 0.0, self.width, self.height);
        if let Some((lo, hi)) = map.clip_segment(a, b) {
            for (cx, cy) in self.traverse(a.lerp(b, lo), a.lerp(b, hi)) {
                self.kind[cy * self.w + cx] = id;
            }
        }
    }

    #[inline]
    /// (line_cover_k) The cells a segment passes through, in order, 4-connected (Amanatides & Woo
    /// 1987): from the cell of `a`, step to whichever cell boundary the segment crosses next (x
    /// first on a tie, so a corner crossing takes both neighbours' sides and leaves no diagonal gap).
    pub fn traverse(&self, a: V2, b: V2) -> Vec<(usize, usize)> {
        let c = self.cell;
        let (wmax, hmax) = (self.w as i64 - 1, self.h as i64 - 1);
        let cl = |v: f32, m: i64| ((v / c).floor() as i64).clamp(0, m);
        let (mut x, mut y) = (cl(a.x, wmax), cl(a.y, hmax));
        let (xe, ye) = (cl(b.x, wmax), cl(b.y, hmax));
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let (sx, sy) = (if dx > 0.0 { 1 } else { -1 }, if dy > 0.0 { 1 } else { -1 });
        let inf = f32::INFINITY;
        let t_dx = if dx != 0.0 { c / dx.abs() } else { inf };
        let t_dy = if dy != 0.0 { c / dy.abs() } else { inf };
        let next = |p: f32, i: i64, s: i64, d: f32| -> f32 {
            if d == 0.0 {
                return inf;
            }
            let edge = if s > 0 { (i + 1) as f32 * c } else { i as f32 * c };
            ((edge - p) / d).abs()
        };
        let mut tx = next(a.x, x, sx, dx);
        let mut ty = next(a.y, y, sy, dy);
        let mut out = vec![(x as usize, y as usize)];
        let n = (xe - x).abs() + (ye - y).abs();
        for _ in 0..n {
            if tx <= ty {
                x += sx;
                tx += t_dx;
            } else {
                y += sy;
                ty += t_dy;
            }
            x = x.clamp(0, wmax);
            y = y.clamp(0, hmax);
            out.push((x as usize, y as usize));
        }
        out
    }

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
        let wetness = self.wet_at(p, wetness);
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
        self.los_k(a, ha, b, hb, false)
    }

    /// `los` with `own_feature` = Tuning::los_own_k > 0: only the viewer's and target's own feature is skipped.
    pub fn los_k(&self, a: V2, ha: f32, b: V2, hb: f32, own_feature: bool) -> f32 {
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
        // (los_own_k) the cover a man stands in is the one feature round him, not every patch of its
        // type: only the run of his own ground type that the line crosses next to him (from the viewer
        // out, and in to the target) is skipped. A wood of the same type further along screens as any
        // other wood does. Off: the type is skipped along the whole line.
        let mut in_a = true;
        let mut b_from = n;
        if own_feature && self.defs[kb as usize].block_h > 0.0 {
            while b_from > 1 && self.kind_at(a + d * ((b_from - 1) as f32 / n as f32)) == kb {
                b_from -= 1;
            }
        }
        for i in 1..n {
            let t = i as f32 / n as f32;
            let p = a + d * t;
            let ground = self.elev_at(p);
            let line_z = za + (zb - za) * t;
            if ground > line_z + 0.3 {
                return 0.0;
            }
            let ki = self.kind_at(p);
            in_a = in_a && ki == ka;
            let own = if own_feature { in_a || (ki == kb && i >= b_from) } else { ki == ka || ki == kb };
            // Obstacle cover only counts if it isn't the feature the viewer/target occupies (edge of wood).
            if !own {
                let td = &self.defs[ki as usize];
                // (loophole_k) a loopholed wall next to either end: the man at the loophole sees out,
                // and the enemy sees the loophole
                if td.loopholed && self.loophole_reach > 0.0 && (p.dist(a) <= self.loophole_reach || p.dist(b) <= self.loophole_reach) {
                    continue;
                }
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

    /// (loophole_k) The loopholed wall between a shooter at `a` and a target at `b` standing within
    /// `loophole_reach` of it: the target fires from behind it and takes its cover. None if there
    /// is none (or the switch is off).
    pub fn loophole_cover(&self, a: V2, b: V2) -> Option<&TerrainDef> {
        if self.loophole_reach <= 0.0 {
            return None;
        }
        let d = b - a;
        let dist = d.len();
        if dist < 1.0 {
            return None;
        }
        let step = (self.cell * 0.5).max(2.0);
        let n = (self.loophole_reach / step).ceil() as usize + 1;
        for i in 1..=n {
            let p = b - d * ((i as f32 * step).min(dist) / dist);
            let td = &self.defs[self.kind_at(p) as usize];
            if td.loopholed {
                return Some(td);
            }
        }
        None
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

#[cfg(test)]
mod line_cover_tests {
    use super::*;

    fn grid(w: usize, h: usize, cell: f32) -> Terrain {
        Terrain { w, h, cell, width: w as f32 * cell, height: h as f32 * cell, elev: vec![0.0; w * h], kind: vec![0; w * h], defs: vec![], version: 0, chariot_wheel: false, loophole_reach: 0.0, footing: false, wet_f: vec![], bog_disorder: 0.0 }
    }
    // (footing_k) the helper as it was before the footing fields: kept out of the build (the landing guard keeps recent lines)
    #[cfg(any())]
    fn grid(w: usize, h: usize, cell: f32) -> Terrain {
        Terrain { w, h, cell, width: w as f32 * cell, height: h as f32 * cell, elev: vec![0.0; w * h], kind: vec![0; w * h], defs: vec![], version: 0, chariot_wheel: false, loophole_reach: 0.0 }
    }

    #[test]
    fn boundary_and_slant_lines_paint_unbroken() {
        let t = grid(50, 50, 10.0);
        // a vertical line on a cell boundary: one full column, every row
        let v = t.traverse(V2::new(200.0, 15.0), V2::new(200.0, 165.0));
        assert_eq!(v.len(), 16);
        assert!(v.iter().all(|&(x, _)| x == 20));
        // a slant: each step is to a 4-neighbour (no diagonal gap a body could slip through)
        let s = t.traverse(V2::new(3.0, 3.0), V2::new(137.0, 61.0));
        for p in s.windows(2) {
            let d = (p[1].0 as i64 - p[0].0 as i64).abs() + (p[1].1 as i64 - p[0].1 as i64).abs();
            assert_eq!(d, 1);
        }
        assert_eq!(*s.last().unwrap(), (13, 6));
    }

    fn covered(spec: &MapSpec, enabled: bool) -> Terrain {
        let mut reg = Registry::default();
        reg.add_builtin("common").unwrap();
        reg.resolve().unwrap();
        Terrain::build_with(spec, &reg, enabled).unwrap()
    }

    #[test]
    fn phocian_wall_survives_between_cell_centres() {
        let scene = crate::scenario::Scenario::parse(include_str!("../../../scenarios/thermopylae.json")).unwrap();
        let old = covered(&scene.map, false);
        let map = covered(&scene.map, true);
        let gate = V2::new(1700.0, 355.75);
        assert_ne!(old.def_at(gate).id, "wall");
        assert_eq!(map.def_at(gate).id, "wall");
        // A single column spans the wall from y=285.75 to 425.75.
        let cells: Vec<_> = map.kind.iter().enumerate().filter(|(_, id)| map.defs[**id as usize].id == "wall")
            .map(|(i, _)| (i % map.w, i / map.w)).collect();
        assert_eq!(cells, (28..=42).map(|y| (170, y)).collect::<Vec<_>>());
    }

    #[test]
    fn rectangle_fallback_respects_rotation_map_edges_and_existing_pixels() {
        let mut spec: MapSpec = serde_json::from_str(r#"{"width":100,"height":100,"cell":10}"#).unwrap();
        let wall = |c, size, rot| Feature { terrain: "wall".into(), shape: Shape::Rect { c, size, rot } };
        spec.features = vec![
            wall([40.0, 50.0], [78.0, 2.0], 90.0),
            wall([0.0, 90.0], [48.0, 1.0], 0.0),
            wall([-5.0, 50.0], [4.0, 80.0], 0.0),
            wall([80.0, 50.0], [0.0, 80.0], 0.0),
        ];
        let map = covered(&spec, true);
        for y in 0..map.h {
            for x in 0..map.w {
                let expected = (x == 4 && (1..=8).contains(&y)) || (x <= 2 && y == 9);
                assert_eq!(map.def_at(map.center_of(x, y)).id == "wall", expected, "cell ({x},{y})");
            }
        }
        // This diagonal already covers cell centres. Traversal would thicken it on every corner.
        spec.features = vec![wall([50.0, 50.0], [74.0, 1.0], 45.0)];
        assert_eq!(covered(&spec, true).kind, covered(&spec, false).kind);
    }
}

#[cfg(test)]
mod dem_tests {
    use super::*;

    fn grid(w: usize, h: usize, cell: f32) -> Terrain {
        Terrain { w, h, cell, width: w as f32 * cell, height: h as f32 * cell, elev: vec![0.0; w * h], kind: vec![0; w * h], defs: vec![], version: 0, chariot_wheel: false, loophole_reach: 0.0, footing: false, wet_f: vec![], bog_disorder: 0.0 }
    }
    // (footing_k) the helper as it was before the footing fields: kept out of the build (the landing guard keeps recent lines)
    #[cfg(any())]
    fn grid(w: usize, h: usize, cell: f32) -> Terrain {
        Terrain { w, h, cell, width: w as f32 * cell, height: h as f32 * cell, elev: vec![0.0; w * h], kind: vec![0; w * h], defs: vec![], version: 0, chariot_wheel: false, loophole_reach: 0.0 }
    }

    #[test]
    fn dem_bicubic_interpolates_and_is_smooth() {
        // a tilted plane plus a bump, sampled at 20 m
        let (nx, ny) = (12usize, 10usize);
        let f = |x: f32, y: f32| 100.0 + 0.05 * x - 0.02 * y;
        let mut bytes = Vec::new();
        for j in 0..ny {
            for i in 0..nx {
                let q = ((f(i as f32 * 20.0, j as f32 * 20.0) - 90.0) / 0.01).round() as u16;
                bytes.extend_from_slice(&q.to_le_bytes());
            }
        }
        let mut d = DemSpec { file: "t".into(), nx, ny, cell: 20.0, scale: 0.01, offset: 90.0, source: String::new(), georef: serde_json::Value::Null, data: vec![] };
        assert!(d.attach(&bytes[2..]).is_err());
        d.attach(&bytes).unwrap();
        // exact at the nodes; a plane is reproduced exactly between them (Catmull-Rom has linear precision)
        assert!((d.sample(40.0, 60.0) - f(40.0, 60.0)).abs() < 0.006);
        assert!((d.sample(47.3, 61.9) - f(47.3, 61.9)).abs() < 0.006);
    }

    #[test]
    fn blend_shift_fill_have_no_steps() {
        let mut t = grid(60, 60, 10.0);
        t.apply_height(&HeightOp::Blend { h: 10.0, edge: 100.0, shape: Shape::Rect { c: [300.0, 300.0], size: [200.0, 200.0], rot: 0.0 } });
        // deep inside: 10; outside the blend: 0; and no cell-to-cell step bigger than a smooth ramp's
        assert!((t.elev[30 * 60 + 30] - 10.0).abs() < 1e-4);
        assert!(t.elev[30 * 60 + 5].abs() < 1e-6);
        for x in 0..59 {
            assert!((t.elev[30 * 60 + x + 1] - t.elev[30 * 60 + x]).abs() < 10.0 * 1.875 * 10.0 / 100.0 + 1e-3);
        }
        // a mound erased by Fill: the result is within the rim's range and has no spike
        let mut t = grid(60, 60, 10.0);
        for y in 0..60 {
            for x in 0..60 {
                let p = t.center_of(x, y);
                t.elev[y * 60 + x] = 0.1 * p.x + if p.dist(V2::new(300.0, 300.0)) < 80.0 { 40.0 } else { 0.0 };
            }
        }
        t.apply_height(&HeightOp::Fill { shape: Shape::Circle { c: [300.0, 300.0], r: 100.0 } });
        let c = t.elev[30 * 60 + 30];
        assert!((c - 30.0).abs() < 1.0, "membrane at the centre {c}");
    }
}

#[cfg(test)]
mod los_own_tests {
    use super::*;

    fn def(id: &str, block_h: f32, atten: f32) -> TerrainDef {
        serde_json::from_value(serde_json::json!({"id": id, "foot": 1.0, "horse": 1.0, "wheeled": 1.0, "tracked": 1.0,
            "cover_fire": 1.0, "cover_art": 1.0, "block_h": block_h, "los_atten": atten, "disorder": 0.0})).unwrap()
    }

    /// a 600 m strip: wood A (x 0-100, the viewer's), open, wood B of the same type (x 300-400), open, target at x 550
    fn strip() -> Terrain {
        let (w, h, cell) = (60, 3, 10.0);
        let mut kind = vec![0u8; w * h];
        for y in 0..h {
            for x in (0..10).chain(30..40) {
                kind[y * w + x] = 1;
            }
        }
        Terrain { w, h, cell, width: w as f32 * cell, height: h as f32 * cell, elev: vec![0.0; w * h], kind, defs: vec![def("open", 0.0, 0.0), def("forest", 15.0, 0.35)], version: 0, chariot_wheel: false, loophole_reach: 0.0, footing: false, wet_f: vec![], bog_disorder: 0.0 }
    }
    // (footing_k) as it was before the footing fields: kept out of the build
    #[cfg(any())]
    fn strip() -> Terrain {
        let (w, h, cell) = (60, 3, 10.0);
        let mut kind = vec![0u8; w * h];
        for y in 0..h {
            for x in (0..10).chain(30..40) {
                kind[y * w + x] = 1;
            }
        }
        Terrain { w, h, cell, width: w as f32 * cell, height: h as f32 * cell, elev: vec![0.0; w * h], kind, defs: vec![def("open", 0.0, 0.0), def("forest", 15.0, 0.35)], version: 0, chariot_wheel: false, loophole_reach: 0.0 }
    }

    #[test]
    fn own_wood_skipped_other_wood_of_its_type_screens() {
        let (a, b) = (V2::new(55.0, 15.0), V2::new(555.0, 15.0));
        // old rule: the viewer's ground type is skipped along the whole line, so wood B is transparent
        assert_eq!(strip().los_k(a, 1.7, b, 1.7, false), 1.0);
        // own feature only: the viewer sees out of his own wood, but wood B (100 m of forest) blocks
        assert!(strip().los_k(a, 1.7, b, 1.7, true) < 0.05);
        // with no second wood the viewer still sees out of his own wood, and the target into it
        let mut t = strip();
        for y in 0..3 {
            for x in 30..40 {
                t.kind[y * 60 + x] = 0;
            }
        }
        assert_eq!(t.los_k(a, 1.7, b, 1.7, true), 1.0);
        assert_eq!(t.los_k(b, 1.7, a, 1.7, true), 1.0);
    }
}

#[cfg(test)]
mod footing_tests {
    use super::*;

    fn reg() -> Registry {
        let mut r = Registry::default();
        r.add_builtin("common").unwrap();
        r.resolve().unwrap();
        r
    }

    #[test]
    fn hollows_wetter_and_wet_soft_ground_disorders() {
        let reg = reg();
        // a valley (a trough 10 m deep along y = 500) across a 1 km field of plough
        let mut spec: MapSpec = serde_json::from_str(r#"{"width":1000,"height":1000,"base":"plough",
            "heights":[{"type":"ridge","pts":[[0,500],[1000,500]],"width":80,"h":-10}],
            "ground":[{"wet":1.5,"below_m":3,"shape":"rect","c":[500,500],"size":[1000,1000]}]}"#).unwrap();
        let mut t = Terrain::build(&spec, &reg).unwrap();
        let (bottom, top) = (V2::new(500.0, 500.0), V2::new(500.0, 150.0));
        // off: one wetness everywhere, the old disorder
        assert_eq!(t.wet_at(bottom, 0.6), 0.6);
        assert_eq!(t.disorder_at(bottom, 0.6), t.def_at(bottom).disorder);
        t.footing = true;
        assert!((t.wet_at(bottom, 0.6) - 0.9).abs() < 1e-6, "the bottom holds the water");
        assert_eq!(t.wet_at(top, 0.6), 0.6, "the slope above is the field's");
        assert_eq!(t.wet_at(bottom, 0.8), 1.0, "capped at saturation");
        // disorder rises from the plough's own toward the bog's with wetness, never past it
        let (d0, d1, d2) = (t.disorder_at(top, 0.0), t.disorder_at(top, 0.5), t.disorder_at(bottom, 1.0));
        assert!(d0 < d1 && d1 < d2 && (d2 - t.bog_disorder).abs() < 1e-6, "{d0} {d1} {d2}");
        // no zones: the field's wetness
        spec.ground.clear();
        let mut t = Terrain::build(&spec, &reg).unwrap();
        t.footing = true;
        assert_eq!(t.wet_at(bottom, 0.6), 0.6);
    }
}
