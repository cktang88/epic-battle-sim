//! Environment: light, fog, rain, ground wetness, wind and black-powder smoke.

use crate::data::interp_hold;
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
    /// (Tuning::dry_et_k) the ground dries at the FAO-56 evaporation rate, not a flat 1/24 an hour
    pub dry_et: bool,
    /// clock (s since midnight) at the last update
    pub clock_now: f32,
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
            dry_et: false,
            clock_now: start_clock,
        };
        e.update(0.0, 0.0, 0.0);
        Ok(e)
    }

    pub fn update(&mut self, t: f32, dt: f32, smoke_half_life: f32) {
        let hours = t / 3600.0;
        self.clock_now = self.start_clock + t;
        self.rain = if self.w.rain.is_empty() { 0.0 } else { interp_hold(&self.w.rain, hours) };
        // rain wets ground; ground slowly dries
        let dry = if self.dry_et { self.evap_per_hour() } else { 1.0 / 24.0 };
        self.wet = (self.wet + self.rain * dt / 3600.0 * 0.5 - dry * dt / 3600.0).clamp(0.0, 1.0);
        if !self.w.wind_t.is_empty() {
            self.wind_speed = interp_hold(&self.w.wind_t, hours).max(0.0);
            self.wind = V2::from_bearing(self.w.wind_bearing.to_radians()) * self.wind_speed;
        }
        self.fog_vis = if self.w.fog.is_empty() { 1e9 } else { interp_hold(&self.w.fog, hours).max(30.0) };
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

    /// (Tuning::dry_et_k) Share of the soil surface's evaporable water lost per hour now: FAO-56
    /// (Allen et al. 1998) hourly Penman-Monteith ET0 (eq. 53) x the soil evaporation coefficient
    /// Ke = Kr x Kc_max (eqs. 71-74), over TEW. See `Tuning::dry_et_k` for the constants' sources.
    pub fn evap_per_hour(&self) -> f32 {
        const TEW: f32 = 24.0; // mm, silt loam, Ze 0.10 m (FAO-56 Table 19: 22-26)
        const REW: f32 = 9.5; // mm (Table 19: 8-11)
        const KC_MAX: f32 = 1.2; // eq. 72
        const GAMMA: f32 = 0.0674; // kPa/C at 101.3 kPa (eq. 8)
        const SIGMA_H: f32 = 2.043e-10; // MJ m-2 h-1 K-4 (eq. 39, hourly)
        let w = &self.w;
        let t = w.temp_c;
        let es = 0.6108 * (17.27 * t / (t + 237.3)).dexp(); // eq. 11
        let ea = (w.humidity.clamp(0.0, 1.0) * es).max(0.0); // eq. 54
        let delta = 4098.0 * es / ((t + 237.3) * (t + 237.3)); // eq. 13
        // the sun as physio.rs has it: a sine arc between sunrise and sunset, scaled by the noon
        // elevation, the cloud (rain counts as overcast) cutting it by up to 75%
        let day = (self.sunset - self.sunrise).max(1.0);
        let ph = ((self.clock_now - self.sunrise) / day).clamp(0.0, 1.0);
        let elev = (std::f32::consts::PI * ph).dsin() * w.sun_peak;
        let cloud = (w.cloud + self.rain).clamp(0.0, 1.0);
        let clear = 1.0 - 0.75 * cloud; // Rs/Rso
        let rs = 900.0 * elev * clear * 0.0036; // W/m2 -> MJ m-2 h-1
        let rns = 0.77 * rs; // eq. 38, albedo 0.23
        let tk = t + 273.16;
        let rnl = SIGMA_H * tk * tk * tk * tk * (0.34 - 0.14 * ea.sqrt()) * (1.35 * clear - 0.35).max(0.05); // eq. 39
        let rn = rns - rnl;
        let g = if rs > 0.0 { 0.1 * rn } else { 0.5 * rn }; // eqs. 45-46
        let u2 = self.wind_speed.max(0.0);
        let et0 = ((0.408 * delta * (rn - g) + GAMMA * 37.0 / (t + 273.0) * u2 * (es - ea)) / (delta + GAMMA * (1.0 + 0.34 * u2))).max(0.0); // eq. 53, mm/h
        let de = (1.0 - self.wet.clamp(0.0, 1.0)) * TEW;
        let kr = if de <= REW { 1.0 } else { ((TEW - de) / (TEW - REW)).clamp(0.0, 1.0) }; // eq. 74
        kr * KC_MAX * et0 / TEW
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

#[cfg(test)]
mod dry_tests {
    use super::*;
    fn env_at(w: Weather, clock_h: f32, wet: f32) -> Env {
        let mut w = w;
        w.ground_wet = wet;
        let mut e = Env {
            sunrise: parse_clock(&w.sunrise).unwrap(),
            sunset: parse_clock(&w.sunset).unwrap(),
            w,
            start_clock: clock_h * 3600.0,
            rain: 0.0,
            wet,
            fog_vis: 1e9,
            light: 1.0,
            wind: V2::ZERO,
            wind_speed: 3.0,
            smoke: vec![0.0],
            sw: 1,
            sh: 1,
            sc: 50.0,
            smoke_any: false,
            dry_et: true,
            clock_now: clock_h * 3600.0,
        };
        e.wind_speed = e.w.wind_speed;
        e
    }
    /// FAO-56 orders of magnitude: a mild June day dries the surface by a few tenths of a mm an hour
    /// at midday and next to nothing at night; a frost day barely dries.
    #[test]
    fn fao56_drying_orders() {
        let mut w = Weather::default();
        w.temp_c = 16.0;
        w.wind_speed = 3.0;
        w.sunrise = "04:00".into();
        w.sunset = "20:30".into();
        let noon = env_at(w.clone(), 12.25, 0.8).evap_per_hour();
        let night = env_at(w.clone(), 1.0, 0.8).evap_per_hour();
        let mut cold = w.clone();
        cold.temp_c = -3.0;
        let frost = env_at(cold, 12.25, 0.8).evap_per_hour();
        eprintln!("noon {noon:.4}/h night {night:.4}/h frost {frost:.4}/h");
        assert!(noon * 24.0 > 0.2 && noon * 24.0 < 1.0, "noon {noon}");
        assert!(night < noon * 0.5);
        assert!(frost < noon);
    }
}
