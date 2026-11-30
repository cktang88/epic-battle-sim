//! Uniform grid spatial hash for neighbour queries (rebuilt each tick).

use crate::geom::V2;

pub struct Grid {
    pub cell: f32,
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Vec<u32>>,
    pub max_r: f32,
}

impl Grid {
    pub fn new(width: f32, height: f32, cell: f32) -> Grid {
        let w = (width / cell).ceil().max(1.0) as usize + 1;
        let h = (height / cell).ceil().max(1.0) as usize + 1;
        Grid { cell, w, h, cells: vec![Vec::new(); w * h], max_r: 0.0 }
    }
    pub fn clear(&mut self) {
        for c in &mut self.cells {
            c.clear();
        }
        self.max_r = 0.0;
    }
    #[inline]
    fn ix(&self, p: V2) -> (usize, usize) {
        (
            (p.x / self.cell).clamp(0.0, (self.w - 1) as f32) as usize,
            (p.y / self.cell).clamp(0.0, (self.h - 1) as f32) as usize,
        )
    }
    pub fn insert(&mut self, id: u32, p: V2, r: f32) {
        let (x, y) = self.ix(p);
        self.cells[y * self.w + x].push(id);
        if r > self.max_r {
            self.max_r = r;
        }
    }
    /// Calls f for every id whose centre lies within r (+ max element radius slack) of p.
    /// Items whose *centre* may lie within `r` of `p` (no padding for body size): for tests on
    /// centre distance only.
    pub fn query_centers<F: FnMut(u32)>(&self, p: V2, r: f32, mut f: F) {
        let (x0, y0) = self.ix(p - V2::new(r, r));
        let (x1, y1) = self.ix(p + V2::new(r, r));
        for y in y0..=y1 {
            for x in x0..=x1 {
                for &id in &self.cells[y * self.w + x] {
                    f(id);
                }
            }
        }
    }

    /// As `query`, in the same order, stopping at the first id for which `f` is true; returns
    /// whether there was one (`any` over the ids `query` would give).
    pub fn query_any<F: FnMut(u32) -> bool>(&self, p: V2, r: f32, mut f: F) -> bool {
        let rr = r + self.max_r;
        let (x0, y0) = self.ix(p - V2::new(rr, rr));
        let (x1, y1) = self.ix(p + V2::new(rr, rr));
        for y in y0..=y1 {
            for x in x0..=x1 {
                for &id in &self.cells[y * self.w + x] {
                    if f(id) {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn query<F: FnMut(u32)>(&self, p: V2, r: f32, mut f: F) {
        let rr = r + self.max_r;
        let (x0, y0) = self.ix(p - V2::new(rr, rr));
        let (x1, y1) = self.ix(p + V2::new(rr, rr));
        for y in y0..=y1 {
            for x in x0..=x1 {
                for &id in &self.cells[y * self.w + x] {
                    f(id);
                }
            }
        }
    }
}
