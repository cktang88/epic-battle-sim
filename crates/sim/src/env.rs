//! Environment: light, fog, rain, ground wetness, wind and black-powder smoke.

use crate::data::interp;
use crate::geom::V2;
use crate::scenario::Weather;
use crate::terrain::Terrain;
use crate::world::parse_clock;
use crate::fmath::DetMath;

pub struct Env {
    pub w: Weather,
    pub sunrise: f32,
    pub sunset: f32,
    pub start_clock: f32,
    pub rain: f32,
    pub wet: f32,
    pub fog_vis: f32,
    pub light: f32,
    pub wind: V2,
    /// Wind speed now (m/s): `wind_speed`, or `wind_t` at this hour.
    pub wind_speed: f32,
    /// Coarse smoke grid (50 m cells).
    pub smoke: Vec<f32>,
    pub sw: usize,
    pub sh: usize,
    pub sc: f32,
    /// false only when every smoke cell is known to be zero (then the advection is a no-op)
    smoke_any: bool,
}

impl Env {
    /// Seconds from sim time `t` until the light is gone (end of evening civil twilight, the same
    /// 40-min ramp as `light`).
    pub fn dark_in(&self, t: f32) -> f32 {
        ((self.sunset + 2400.0) - (self.start_clock + t)).max(0.0)
    }
    pub fn new(w: &Weather, start_clock: f32, t: &Terrain) -> Result<Env, String> {
        let sc = 50.0;
        let sw = (t.width / sc).ceil() as usize + 1;
        let sh = (t.height / sc).ceil() as usize + 1;
        let mut e = Env {
            w: w.clone(),
            sunrise: parse_clock(&w.sunrise)?,
            sunset: parse_clock(&w.sunset)?,
            start_clock,
            rain: 0.0,
            wet: w.ground_wet,
            fog_vis: 1e9,
            light: 1.0,
            wind: V2::from_bearing(w.wind_bearing.to_radians()) * w.wind_speed,
            wind_speed: w.wind_speed,
            smoke: vec![0.0; sw * sh],
            sw,
            sh,
            sc,
            smoke_any: true,
        };
        e.update(0.0, 0.0, 0.0);
        Ok(e)
    }

    pub fn update(&mut self, t: f32, dt: f32, smoke_half_life: f32) {
        let hours = t / 3600.0;
        self.rain = if self.w.rain.is_empty() { 0.0 } else { interp(&self.w.rain, hours) };
        // rain wets ground; ground slowly dries
        self.wet = (self.wet + self.rain * dt / 3600.0 * 0.5 - dt / (3600.0 * 24.0)).clamp(0.0, 1.0);
        if !self.w.wind_t.is_empty() {
            self.wind_speed = interp(&self.w.wind_t, hours).max(0.0);
            self.wind = V2::from_bearing(self.w.wind_bearing.to_radians()) * self.wind_speed;
        }
        self.fog_vis = if self.w.fog.is_empty() { 1e9 } else { interp(&self.w.fog, hours).max(30.0) };
        let clock = self.start_clock + t;
        // light: 0 night, 1 day; ~40 min civil twilight ramps
        let tw = 2400.0;
        self.light = ((clock - (self.sunrise - tw)) / (2.0 * tw)).clamp(0.0, 1.0).min(((self.sunset + tw) - clock) / (2.0 * tw)).clamp(0.0, 1.0);
        if dt > 0.0 && self.smoke_any {
            let decay = 0.5f32.dpowf(dt / smoke_half_life.max(1.0)) * (1.0 - self.rain * 0.01);
            // advect by wind (semi-Lagrangian, nearest cell)
            let shift = self.wind * (dt / self.sc);
            let mut next = vec![0.0; self.smoke.len()];
            let mut any = false;
            for y in 0..self.sh {
                for x in 0..self.sw {
                    let v = self.smoke[y * self.sw + x];
                    if v < 1e-3 {
                        continue;
                    }
                    let nx = (x as f32 + 0.5 + shift.x).floor();
                    let ny = (y as f32 + 0.5 + shift.y).floor();
                    let fx = shift.x.fract().abs();
                    let fy = shift.y.fract().abs();
                    // split between staying and moving to keep it smooth at low wind
                    let stay = (1.0 - fx.max(fy)).clamp(0.0, 1.0);
                    let tgt = if nx >= 0.0 && ny >= 0.0 && (nx as usize) < self.sw && (ny as usize) < self.sh {
                        Some(ny as usize * self.sw + nx as usize)
                    } else {
                        None
                    };
                    any = true;
                    next[y * self.sw + x] += v * decay * stay;
                    if let Some(i) = tgt {
                        next[i] += v * decay * (1.0 - stay);
                    }
                }
            }
            self.smoke = next;
            self.smoke_any = any;
        }
    }

    #[inline]
    fn sidx(&self, p: V2) -> usize {
        let x = (p.x / self.sc).clamp(0.0, (self.sw - 1) as f32) as usize;
        let y = (p.y / self.sc).clamp(0.0, (self.sh - 1) as f32) as usize;
        y * self.sw + x
    }
    pub fn add_smoke(&mut self, p: V2, amount: f32) {
        let i = self.sidx(p);
        // smoke units: 1 musket shot ≈ 1/400 of a "dense" cell
        self.smoke[i] += amount * 0.0025;
        if amount != 0.0 {
            self.smoke_any = true;
        }
    }
    pub fn smoke_at(&self, p: V2) -> f32 {
        self.smoke[self.sidx(p)]
    }
    /// Average smoke density along a ray (sampled).
    pub fn smoke_along(&self, a: V2, b: V2) -> f32 {
        let n = 6;
        let mut s = 0.0;
        for i in 0..=n {
            s += self.smoke_at(a.lerp(b, i as f32 / n as f32));
        }
        s / (n + 1) as f32
    }
    /// (dust_k) Share of full blinding dust the wind lifts off the ground now: none below Beaufort
    /// force 4 ("raises dust and loose paper", 5.5 m/s), rising linearly to full at force 6 ("strong
    /// breeze", 10.8 m/s; Appian, Hann. 22: "a strong and blinding wind"), times the dry share of
    /// the ground (wet ground gives no dust).
    pub fn dust_lift(&self) -> f32 {
        const RAISE_MS: f32 = 5.5;
        const FULL_MS: f32 = 10.8;
        ((self.wind_speed - RAISE_MS) / (FULL_MS - RAISE_MS)).clamp(0.0, 1.0) * (1.0 - self.wet).clamp(0.0, 1.0)
    }
    /// Visibility range (m) at a point given fog & light.
    pub fn vis_range(&self, p_elev: f32) -> f32 {
        let fog = match self.w.fog_below {
            Some(h) if p_elev > h => 1e9,
            _ => self.fog_vis,
        };
        let light_vis = 50.0 + 4000.0 * self.light * self.light;
        fog.min(light_vis)
    }
}
