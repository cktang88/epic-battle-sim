//! Roundshot grazing fire on the real ground (Tuning `graze_k`).
//!
//! A field gun's ball is laid so that it first strikes the ground ("first graze") at or just short
//! of the enemy and bounds on through him. Whether it bounds on or buries itself depends on the
//! angle at which it meets the ground and on how soft that ground is; the angle is the ball's
//! descent at that range plus the slope of the ground it falls on.
//!
//! 1. Descent angle by range, from the ball's flight with air drag (`descent_table`): a cast-iron
//!    sphere of the weapon's `shot_kg` (iron 7,200 kg/m3) leaving the muzzle (1.1 m, the trunnion
//!    height of a field carriage, as Tuning::traj_k) at the weapon's `mv`, drag coefficient of a
//!    sphere by Mach number (Miller & Bailey, J. Fluid Mech. 93, 1979: ~0.47 subsonic, rising
//!    through transonic to ~0.95 at Mach 1.2-1.5), air 1.2 kg/m3, sound 340 m/s. Check against the
//!    period tables for the 6-pdr at mv 439 m/s, 2.72 kg: the British rule (Artillerist's Manual:
//!    first graze 200 yd at 0 deg, +100 yd per 1/4 deg to 600 yd, +50 yd per 1/4 deg to 1,000 yd,
//!    so 600 yd at 1 deg and 1,000 yd at 3 deg) gives 531 / 1,008 yd here; von Decker's trial
//!    (Militair-Wochenblatt 8, 1823, tr. van Uythoven, Smoothbore Ordnance Journal 7, pp. 45, 52)
//!    laid 3 1/4 deg for 1,300 Prussian paces (979 m; mean first graze 1,318 paces = 992 m): 960 m
//!    here. At 1,250 m the 6-pdr ball comes down at ~10 deg, not the 1.8 deg of the vacuum arc.
//! 2. Where the first grazes fall: von Decker's 40 + 40 first grazes (Table 2) scatter about the
//!    target with a standard deviation of 101 and 107 paces at 1,300 and 1,500 paces: sigma =
//!    0.075 r ([`RANGE_SD`]). The gun is laid to graze at the front of the target (the mean first
//!    graze fell 18 paces over and 34 short; his conclusion that it pays to graze in front).
//! 3. A ball that comes down in the target strikes the men within h / tan(incidence) before its
//!    graze (the "covered space": von Decker gives 50 paces on average for infantry at 1,300-1,500
//!    paces, 2 h / tan i = 46 paces at 1,300 here, before and after the graze), and on firm ground
//!    bounds on through the rest of its path. A ball that grazes short reaches the target only by
//!    its bound: of the balls striking at infantry height, 11 of 16 had grazed before (Table 12,
//!    very hard ground), and of the 40 balls grazing short of the wall 11 struck at infantry height
//!    ([`B_SHORT`] = 11/40).
//! 4. On soft, soaked ground a ball meeting the ground steeper than the critical ricochet angle
//!    buries itself instead of bounding: theta_c = 18 deg / sqrt(rho_ball / rho_ground) (the
//!    ricochet law for spheres on water, Johnson & Reid 1975; Physics Today "Water skipping
//!    stones and spheres": steel cannonballs skip only below ~7 deg on water), with saturated soil
//!    at 1,950 kg/m3 (wet loam/clay 1.8-2.1, soil mechanics texts): 9.4 deg. The soft share of the
//!    ground is the existing wetness x terrain mud_sens. At Waterloo the soaked fields made the
//!    balls plough in rather than bound (Roberts 2005; erenow battlefield guide ch. 6: three or
//!    four bounds before coming to rest; artillery.md).
//!
//! 5. Reverse slope: where the ground at the target falls away from the gun faster than the ball
//!    comes down (descent + slope < 0), the ball that clears the crest never grazes among the men
//!    behind it: it is within a man's height of the falling ground only for h / tan(-(descent +
//!    slope)) beyond the crest, and passes over the files beyond; and a ball that grazed short, on
//!    the crest's face, bounds over them (the share by bound, B_SHORT, is lost) (Wellington's reverse slopes:
//!    Hughes, Open Fire; Muir 1998 pp. 30-32; Scharnhorst's maxim that a gun on a height loses its
//!    grazing effect, via Hughes, Firepower 1974 p. 30). A gun above its target sees the ball come
//!    down steeper by the height difference over the range (the caller adds dz / r to the descent).
//!
//! The practice-range p_hit tables (Mueller 1811, the Leitfaden) were shot on firm ground and count
//! the hits by bound; this module returns the factors that turn them into the ground under fire.

use crate::fmath::DetMath;

/// Standard deviation of the first graze in range, as a fraction of the range (von Decker 1823,
/// Table 2: 101 / 1,332 and 107 / 1,435 paces).
pub const RANGE_SD: f32 = 0.075;
/// Share of balls grazing short of the target that bound into it at a man's height on firm ground
/// (von Decker 1823 Table 12: 7 + 4 of 15 + 25).
pub const B_SHORT: f32 = 11.0 / 40.0;
/// Critical ricochet angle on saturated ground, deg: 18 / sqrt(7200 / 1950).
pub const THETA_C_DEG: f32 = 9.37;

fn cd_sphere(m: f64) -> f64 {
    const T: [(f64, f64); 9] = [(0.0, 0.47), (0.6, 0.5), (0.8, 0.6), (0.9, 0.72), (1.0, 0.85), (1.1, 0.92), (1.2, 0.95), (1.5, 0.97), (2.0, 0.95)];
    for w in T.windows(2) {
        if m <= w[1].0 {
            return w[0].1 + (w[1].1 - w[0].1) * (m - w[0].0) / (w[1].0 - w[0].0);
        }
    }
    0.95
}

/// (range m, tan of the descent angle at the first graze) for elevations 0..15 deg, from the
/// ball's flight with drag. Plain arithmetic (sqrt only): identical on every target.
pub fn descent_table(mv: f32, kg: f32) -> Vec<[f32; 2]> {
    let (v0, m) = (mv as f64, kg as f64);
    let d = libm::cbrt(6.0 * m / (std::f64::consts::PI * 7200.0));
    let area = std::f64::consts::PI * d * d / 4.0;
    let mut out: Vec<[f32; 2]> = Vec::new();
    let dt = 0.004;
    for k in 0..=60 {
        // elevation by its tangent, 0 .. ~15 deg
        let te = k as f64 * 0.0045;
        let n = (1.0 + te * te).sqrt();
        let (mut x, mut y, mut vx, mut vy) = (0.0f64, 1.1f64, v0 / n, v0 * te / n);
        let mut steps = 0;
        while y > 0.0 && steps < 20000 {
            let v = (vx * vx + vy * vy).sqrt();
            let kd = 0.5 * 1.2 * cd_sphere(v / 340.0) * area * v / m;
            vx -= kd * vx * dt;
            vy -= (9.81 + kd * vy) * dt;
            x += vx * dt;
            y += vy * dt;
            steps += 1;
        }
        let r = x as f32;
        if out.last().map(|l| r > l[0]).unwrap_or(true) {
            out.push([r, (-vy / vx.max(1.0)) as f32]);
        }
    }
    out
}

/// Normal CDF (Abramowitz & Stegun 7.1.26 erf, |error| < 1.5e-7).
pub fn phi(z: f32) -> f32 {
    let x = (z.abs() / std::f32::consts::SQRT_2) as f64;
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * (-x * x).dexp();
    let p = 0.5 * (1.0 + y) as f32;
    if z >= 0.0 { p } else { 1.0 - p }
}

/// Grazing-fire factors for one shot. `tan_desc(x)` is the tan of the descent at range x;
/// `r` the range; `depth` the ball's path through the body (m); `h` the men's height;
/// `slope_t` / `slope_f` the rise of the ground along the line of fire at the target and over the
/// ground short of it (m/m, positive = ground rising away from the gun); `soft_t` / `soft_f` the
/// soft share of that ground (0..1). Returns (p_mult, files_mult) against the firm-ground tables.
pub fn factors(tan_desc: &dyn Fn(f32) -> f32, r: f32, depth: f32, h: f32, slope_t: f32, slope_f: f32, soft_t: f32, soft_f: f32) -> (f32, f32) {
    let sigma = (RANGE_SD * r).max(5.0);
    let tc = THETA_C_DEG.to_radians();
    // incidence at the target: descent + ground slope (tan of a sum, slope as an angle)
    let a_t = tan_desc(r).datan() + slope_t.datan();
    let tan_it = a_t.max(0.5f32.to_radians()).dtan();
    let cover = (h / tan_it).min(3.0 * sigma);
    // range beyond which a ball meets this ground steeper than theta_c: descent > theta_c - slope
    let crit = |slope: f32| -> f32 {
        let need = tc - slope.datan();
        if need <= 0.0 {
            return 0.0;
        }
        let tn = need.dtan();
        // smallest range whose descent reaches tn (descent grows with range); bisection
        let (mut lo, mut hi) = (0.0f32, 4.0 * r + 3000.0);
        if tan_desc(hi) < tn {
            return f32::INFINITY;
        }
        for _ in 0..30 {
            let mid = 0.5 * (lo + hi);
            if tan_desc(mid) < tn { lo = mid } else { hi = mid }
        }
        hi
    };
    let z = |x: f32| phi((x - r) / sigma);
    // direct: first graze inside the body or within the covered space beyond its front
    let p_dir = (z(r + depth + cover) - 0.5).max(0.0);
    let rc_t = crit(slope_t);
    let bury_t = if p_dir > 1e-6 { ((z(r + depth + cover) - z(rc_t.max(r))).max(0.0) / p_dir).min(1.0) } else { 0.0 };
    // short: grazed in front, bounding in on firm ground
    let p_sh = 0.5 * B_SHORT;
    let rc_f = crit(slope_f);
    let bury_f = if rc_f < r { ((0.5 - z(rc_f)) / 0.5).clamp(0.0, 1.0) } else { 0.0 };
    let dry = p_dir + p_sh;
    let sh = p_sh * (1.0 - soft_f.clamp(0.0, 1.0) * bury_f);
    // reverse slope (5): a ball that grazes short, on the face of the crest, bounds over the men on
    // ground falling away behind it faster than the ball comes down
    let sh = if a_t < 0.0 { 0.0 } else { sh };
    let wet = p_dir + sh;
    // a ball buried at its graze in the body struck only the files within the covered space before
    // it: mean overlap depth * cover / (depth + cover) of the depth
    let keep = cover / (depth + cover).max(1e-3);
    let dir_files = p_dir * (1.0 - soft_t.clamp(0.0, 1.0) * bury_t * (1.0 - keep));
    let p_mult = if dry > 0.0 { wet / dry } else { 1.0 };
    let files_mult = if wet > 0.0 { (dir_files + sh) / wet } else { 1.0 };
    // reverse slope (5): the ball runs above head height beyond h / tan(-a_t) of the crest
    let files_mult = if a_t < 0.0 { files_mult * (h / (-a_t).dtan().max(1e-4) / depth.max(1e-3)).min(1.0) } else { files_mult };
    (p_mult, files_mult)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn interp(t: &[[f32; 2]], x: f32) -> f32 {
        crate::data::interp(t, x).max(if x > t[t.len() - 1][0] { t[t.len() - 1][1] } else { 0.0 })
    }
    #[test]
    fn six_pdr_matches_period_tables() {
        let t = descent_table(439.0, 2.72);
        // 3 deg ~ 1,000 yd (914 m), 1 deg ~ 600 yd (549 m)
        let at = |deg: f32| {
            let te = deg.to_radians().dtan();
            let k = te / 0.0045;
            let i = k.floor() as usize;
            t[i][0] + (t[i + 1][0] - t[i][0]) * (k - i as f32)
        };
        assert!((at(3.0) - 914.0).abs() < 60.0, "{}", at(3.0));
        assert!((at(1.0) - 549.0).abs() < 80.0, "{}", at(1.0));
        let d = interp(&t, 1250.0).datan().to_degrees();
        assert!(d > 7.0 && d < 13.0, "{d}");
    }
    #[test]
    fn firm_ground_is_identity_and_wet_far_bites() {
        let t = descent_table(439.0, 2.72);
        let f = |x: f32| interp(&t, x);
        let (p, fm) = factors(&f, 1250.0, 10.0, 1.7, 0.0, 0.0, 0.0, 0.0);
        assert!((p - 1.0).abs() < 1e-6 && (fm - 1.0).abs() < 1e-6);
        let (p_far, _) = factors(&f, 1250.0, 10.0, 1.7, 0.05, 0.05, 1.0, 1.0);
        let (p_near, _) = factors(&f, 500.0, 10.0, 1.7, 0.0, 0.0, 1.0, 1.0);
        assert!(p_far < 0.7 && p_near > 0.95, "{p_far} {p_near}");
    }
    #[test]
    fn reverse_slope_passes_over_the_files_behind_the_crest() {
        let t = descent_table(439.0, 2.72);
        let f = |x: f32| interp(&t, x);
        // 6-pdr at 600 m comes down at ~2.3 deg (drag); a 1:10 reverse slope (5.7 deg) falls away
        // faster: the ball is under 1.7 m for 1.7 / tan(3.4 deg) ~ 29 m of a 40 m deep body
        let (pf, flat) = factors(&f, 600.0, 40.0, 1.7, 0.0, 0.0, 0.0, 0.0);
        let (pr, rev) = factors(&f, 600.0, 40.0, 1.7, -0.1, 0.0, 0.0, 0.0);
        assert!((flat - 1.0).abs() < 1e-6 && (pf - 1.0).abs() < 1e-6);
        // the bounds from short grazes (B_SHORT of the short half) go over: p falls to p_dir / (p_dir + p_sh)
        assert!(pr > 0.7 && pr < 0.85, "{pr}");
        let a = (f(600.0).datan() - 0.1f32.datan()).abs();
        assert!((rev - 1.7 / a.dtan() / 40.0).abs() < 1e-3 && rev > 0.6 && rev < 0.8, "{rev}");
        // a forward slope, or a gentle reverse slope the ball still meets, changes nothing on firm ground
        let (_, fwd) = factors(&f, 600.0, 40.0, 1.7, 0.1, 0.0, 0.0, 0.0);
        let (_, gentle) = factors(&f, 1200.0, 40.0, 1.7, -0.05, 0.0, 0.0, 0.0);
        assert!((fwd - 1.0).abs() < 1e-6 && (gentle - 1.0).abs() < 1e-6, "{fwd} {gentle}");
    }
}
