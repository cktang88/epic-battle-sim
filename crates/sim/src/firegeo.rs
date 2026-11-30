//! (fire_geo) Hit probability of a shot from the target's presented geometry.
//!
//! Constants audit Top-10 #3 / F-8 (docs/research/audit/constants_audit.md): the per-formation
//! `target_mult` (skirmish 0.3, square 1.25, cav_loose 0.5, open_order 0.65, elephant 2.5,
//! shield_wall 0.85) is replaced by the geometry of the target body and the shooter's aim dispersion.
//!
//! Model. A shot reaches the plane of the target's near face at height y0 ~ N(h/2, sigma_v) (aimed at
//! the body centre) and lateral offset ~ N(0, sigma_h). Inside the body it travels with descent slope
//! t = tan(theta) and stays in the man-height band [0, h] for a ground distance h/t (the beaten zone
//! of a plunging arrow; a flat ball stays in the band across the whole body). Along the length l it
//! spends inside the band it meets on average n = rho * a * (l + b) men (Beer-Lambert in a random
//! crowd: rho = bodies per m2, a = a man's width across the ray, b = his thickness along it), so it hits
//! someone with P = 1 - exp(-n). The man aimed at (front rank) is hit with the lateral probability of
//! his own width, P_aim = 2 Phi(a / 2 sigma_h) - 1, which matters only for open order at short range.
//! A ball high over the front rank still descends into the rear ranks within the body's chord
//! (enfilade: the chord is the length of the line, so overs drop into the further files).
//!
//! p(shot) = p_hit(r) x G(target, sigma) / G(reference, sigma): the weapon's p_hit table (a battle
//! rate against a standing close-order line, data.rs) stays the anchor, and the geometry only
//! re-distributes it by target. The reference is the 2-3 rank line the tables refer to
//! (missile_and_firearms.md 5: "Line 1.0 reference"): `line3` of common.json, file_w 0.6 m,
//! rank_d 1.0 m, 3 ranks, seen frontally on level ground.

use crate::data::{DamageClass, FireMode, Kind, WeaponDef};

/// Body of one target man (or horse, elephant) as seen by the shot.
#[derive(Clone, Copy, Debug)]
pub struct BodyDims {
    /// width across the line of fire when seen from the front / from the side (m)
    pub a_front: f32,
    pub a_side: f32,
    /// height (m)
    pub h: f32,
}

/// Standing foot soldier: shoulder width 0.45 m, chest depth 0.3 m (formations_spacing.md:
/// Asclepiodotus' 0.46 m close-order file is one man's width), height 1.7 m.
pub const MAN: BodyDims = BodyDims { a_front: 0.45, a_side: 0.3, h: 1.7 };
/// Prone man: 0.45 m wide, 1.7 m long, about 0.5 m high with pack and musket (audit F-8, prone_k
/// note: a prone man presents ~1/4 of a standing man).
pub const PRONE: BodyDims = BodyDims { a_front: 0.45, a_side: 1.7, h: 0.5 };
/// Horse and rider: 1 m across the chest, 2.4 m long, 2.5 m to the rider's head (audit F-8,
/// horses.md: a 500 kg horse ~1.6 m at the withers plus the seated rider).
pub const HORSE: BodyDims = BodyDims { a_front: 1.0, a_side: 2.4, h: 2.5 };
/// War elephant with howdah: ~1.5 m across, ~3.5 m long, ~3 m high (Asian elephant shoulder height
/// 2.5-3 m, body length 5.5-6.5 m incl. head and trunk; the trunk is not a target).
pub const ELEPHANT: BodyDims = BodyDims { a_front: 1.5, a_side: 3.5, h: 3.0 };
/// Chariot team and car: two horses abreast ~2 m, ~4 m long, ~2 m high.
pub const CHARIOT: BodyDims = BodyDims { a_front: 2.0, a_side: 4.0, h: 2.0 };

pub fn body_of(kind: Kind, mounted: bool, prone: bool) -> BodyDims {
    match kind {
        Kind::Elephant => ELEPHANT,
        Kind::Chariot => CHARIOT,
        Kind::Cavalry => HORSE,
        _ if mounted => HORSE,
        _ if prone => PRONE,
        _ => MAN,
    }
}

/// Aim dispersion (sigma_v0, sigma_h) at range r for an AVERAGE shooter (state factor 1), in m.
/// Each is a unit conversion of a trial against a known target, sigma = s0 + alpha r (audit F-8):
/// - smoothbore musket: Thierbach 1886 (via Krenn, Kalaus & Hall 1995; musket_fire.md 1a): 60 / 40 /
///   25 / 20 % of balls on a 2.13 m high battalion-front target at 75 / 150 / 225 / 300 m. With the
///   aim at the centre, 2 Phi(1.065 / sigma) - 1 = P gives sigma = 1.27 / 2.03 / 3.34 / 4.21 m, fitted
///   by sigma = 0.4 + 0.0127 r (within 7 % at every range). The ball's scatter is isotropic (windage).
/// - rifle (rifle-musket, Baker, Jaeger, breech-loading carbine): Stanage 2002 (musket_fire.md 1a):
///   46-58 % at 300 yd and 24-42 % at 500 yd where the smoothbore made 18 % at 300 yd: on the same
///   band this is sigma = 1.34 m at 274 m and 2.48 m at 457 m, i.e. 0.1 + 0.005 r.
/// - canister: Pluemicke's Prussian trials (G. van Uythoven, "The English 6-pdr", part 5,
///   losthistory.net): two-loth case at 300 paces (~225 m) spread 98 ft (30 m) laterally and put 326
///   of 1260 balls (26 %) on a 6 ft wall; six-loth case at 600 paces (~450 m): 95 of 410 (23 %).
///   Lateral: full spread = +-2 sigma -> sigma_h = 0.033 r. Vertical: 2 Phi(0.915/sigma) - 1 = P
///   gives 2.75 m and 3.1 m -> sigma_v = 2.4 + 0.0016 r (grazes included, as in the trial).
/// - hand-aimed missiles (bows, crossbows, slings, javelins, engines): no war-bow trial was reached
///   (Strickland & Hardy, The Great Warbow, not read; archery_in_depth.md); the soldier's trial
///   dispersion of the smoothbore (above) is used for the release error (an expert target archer
///   groups far tighter: H.A. Ford, 69 of 72 arrows in a 28 in circle at 100 yd = 1.5 mrad), and the
///   arcing flight adds the range-estimation error (see `RANGE_ERR`) times the descent slope.
pub fn sigma_of(w: &WeaponDef, r: f32) -> (f32, f32) {
    if w.mode == FireMode::Canister {
        return (2.4 + 0.0016 * r, 0.033 * r.max(1.0));
    }
    let rifled = w.class == DamageClass::Ballistic && (w.id.contains("rifle") || w.id.contains("breech"));
    let s = if rifled { 0.1 + 0.005 * r } else { 0.4 + 0.0127 * r };
    (s, s)
}

/// Relative error of an archer's (slinger's) range judgement after ranging by the fall of shot.
/// Unaided absolute estimates err by ~20-26 % (Armored Medical Research Laboratory 1945, Project 6-1,
/// "Errors in range estimation with the unaided eye"); relative judgements by ~3 % (Purdy & Gibson
/// 1955, 137-274 m). Archers corrected on the fall of their arrows: 0.1 taken between the two. Low.
pub const RANGE_ERR: f32 = 0.1;

/// Launch speed of the weapon (m/s). Firearms: muzzle velocity `mv`, else 420 m/s (smoothbore ball,
/// 400-450 m/s: musket_fire.md, Brown Bess). Missiles: the speed whose vacuum maximum range is the
/// weapon's listed range, v^2 = g R (longbow 280 m -> 52 m/s, sling 140 m -> 37 m/s, javelin 35 m
/// -> 18.5 m/s: within the 45-60 / 30-45 / 20-25 m/s measured for each).
pub fn launch_speed(w: &WeaponDef) -> f32 {
    if w.mv > 0.0 {
        w.mv
    } else if w.class == DamageClass::Missile {
        (9.81 * w.range.max(1.0)).sqrt()
    } else {
        420.0
    }
}

/// Descent slope tan(theta) at the target: low-angle solution sin 2a = g r / v^2 (vacuum; the angle
/// of fall equals the angle of departure), steepened by firing downhill by dz / r (audit F-16:
/// replaces the 1 + dz/r elevation bonus).
pub fn descent_slope(w: &WeaponDef, r: f32, dz: f32) -> f32 {
    let v = launch_speed(w);
    let s2a = (9.81 * r / (v * v)).min(1.0);
    let a = 0.5 * s2a.asin();
    (a + (dz / r.max(1.0)).atan()).clamp(0.0005, 1.4).tan()
}

#[inline]
fn erf(x: f32) -> f32 {
    // Abramowitz & Stegun 7.1.26 (|error| < 1.5e-7)
    let s = x.signum();
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * (-x * x).exp();
    s * y
}

/// P(|N(0, sigma)| <= half)
#[inline]
pub fn band(half: f32, sigma: f32) -> f32 {
    if sigma <= 1e-6 {
        return 1.0;
    }
    erf(half / (sigma * std::f32::consts::SQRT_2))
}

/// The target as the shot sees it.
#[derive(Clone, Copy, Debug)]
pub struct TargetGeo {
    /// bodies per m2 of the block's footprint
    pub rho: f32,
    /// presented width of the whole block across the line of fire (m)
    pub width_p: f32,
    /// mean chord of the block along the line of fire (m)
    pub chord: f32,
    /// one body's width across the ray and thickness along it (m)
    pub a: f32,
    pub b: f32,
    pub h: f32,
}

impl TargetGeo {
    /// `c` = |cos| and `s` = |sin| of the angle between the line of fire and the target's facing
    /// (c = 1 frontal, s = 1 enfilade).
    pub fn new(bodies: f32, width: f32, depth: f32, c: f32, s: f32, body: BodyDims) -> TargetGeo {
        let width = width.max(0.5);
        let depth = depth.max(0.5);
        let width_p = (width * c + depth * s).max(0.5);
        TargetGeo {
            rho: bodies.max(0.0) / (width * depth),
            width_p,
            // mean chord of a convex body for parallel rays = area / presented width
            chord: width * depth / width_p,
            a: body.a_front * c + body.a_side * s,
            b: body.a_side * c + body.a_front * s,
            h: body.h,
        }
    }

    /// The reference target of the p_hit tables: `line3` (0.6 m files, 1 m ranks, 3 ranks), frontal.
    pub fn reference() -> TargetGeo {
        let (fw, rd, ranks, width) = (0.6, 1.0, 3.0, 120.0);
        TargetGeo::new(width / fw * ranks, width, rd * ranks, 1.0, 0.0, MAN)
    }
}

/// Probability that one shot with dispersion (sigma_v, sigma_h) and descent slope t hits a body of
/// the target (see module docs).
pub fn p_geo(tg: &TargetGeo, sigma_v: f32, sigma_h: f32, t: f32) -> f32 {
    let t = t.max(1e-4);
    let aim = 0.5 * tg.h;
    let p_in = band(0.5 * tg.width_p, sigma_h);
    let p_aim = band(0.5 * tg.a, sigma_h);
    let top = tg.h + tg.chord * t;
    let band_len = tg.h / t; // ground distance the shot spends below head height
    const N: usize = 40;
    let dy = top / N as f32;
    let norm = 1.0 / (sigma_v.max(1e-3) * (2.0 * std::f32::consts::PI).sqrt());
    let mut acc = 0.0;
    for k in 0..N {
        let y0 = (k as f32 + 0.5) * dy;
        let l = if y0 <= tg.h {
            tg.chord.min(y0 / t)
        } else {
            let xe = (y0 - tg.h) / t;
            (tg.chord - xe).min(band_len)
        };
        if l <= 0.0 {
            continue;
        }
        let n = tg.rho * tg.a * (l + tg.b);
        let pa = if y0 <= tg.h { p_aim } else { 0.0 };
        let p = 1.0 - (1.0 - pa) * (-n).exp();
        let z = (y0 - aim) / sigma_v.max(1e-3);
        acc += p * norm * (-0.5 * z * z).exp() * dy;
    }
    (p_in * acc).clamp(0.0, 1.0)
}

/// Full vertical dispersion: release error plus, for arcing flight, range error times descent slope.
pub fn sigma_v_total(w: &WeaponDef, r: f32, t: f32, s0: f32) -> f32 {
    if w.class == DamageClass::Missile {
        let re = RANGE_ERR * r * t;
        (s0 * s0 + re * re).sqrt()
    } else {
        s0
    }
}

/// G(target) / G(reference) for weapon `w` at range r, with the shooter's dispersion scaled by
/// `state` (1 = average troops; > 1 = wider, e.g. stressed or smoke-blinded).
pub fn geo_ratio(w: &WeaponDef, r: f32, dz: f32, tg: &TargetGeo, state: f32) -> f32 {
    let (sv0, sh) = sigma_of(w, r);
    let t_ref = descent_slope(w, r, 0.0);
    let t = descent_slope(w, r, dz);
    let g_ref = p_geo(&TargetGeo::reference(), sigma_v_total(w, r, t_ref, sv0), sh, t_ref);
    let g = p_geo(tg, sigma_v_total(w, r, t, sv0) * state, sh * state, t);
    if g_ref <= 1e-6 {
        return 1.0;
    }
    g / g_ref
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wpn(id: &str, class: DamageClass, mode: FireMode, range: f32, mv: f32) -> WeaponDef {
        serde_json::from_value(serde_json::json!({
            "id": id, "mode": match mode { FireMode::Canister => "canister", _ => "direct" },
            "class": match class { DamageClass::Missile => "missile", _ => "ballistic" },
            "range": range, "rof": 2.0, "p_hit": [[0, 0.1]], "mv": mv
        }))
        .unwrap()
    }

    fn line(ranks: f32, fw: f32, rd: f32) -> TargetGeo {
        TargetGeo::new(150.0 / fw * ranks, 150.0, rd * ranks, 1.0, 0.0, MAN)
    }

    #[test]
    fn reference_is_one() {
        let m = wpn("musket", DamageClass::Ballistic, FireMode::Direct, 250.0, 0.0);
        let r = geo_ratio(&m, 100.0, 0.0, &TargetGeo::reference(), 1.0);
        assert!((r - 1.0).abs() < 0.03, "{r}");
    }

    #[test]
    fn shapes() {
        let m = wpn("musket", DamageClass::Ballistic, FireMode::Direct, 250.0, 0.0);
        let bow = wpn("longbow", DamageClass::Missile, FireMode::Direct, 280.0, 0.0);
        let skirm = TargetGeo::new(50.0, 150.0, 4.0, 1.0, 0.0, MAN);
        let col = TargetGeo::new(9.0 * 30.0, 30.0 * 0.65, 9.0, 1.0, 0.0, MAN);
        let deep = TargetGeo::new(24.0 * 30.0, 30.0 * 0.65, 24.0, 1.0, 0.0, MAN);
        let l2 = line(2.0, 0.6, 1.0);
        for r in [30.0, 100.0, 200.0] {
            let gs = geo_ratio(&m, r, 0.0, &skirm, 1.0);
            let gc = geo_ratio(&m, r, 0.0, &col, 1.0);
            let ba = geo_ratio(&bow, r, 0.0, &deep, 1.0);
            let bl = geo_ratio(&bow, r, 0.0, &l2, 1.0);
            eprintln!("r={r} musket skirm {gs:.2} col {gc:.2} | bow deep {ba:.2} line2 {bl:.2}");
            assert!(gs < 0.6 && gs > 0.1);
            assert!(gc > 0.95 && gc < 1.6);
            assert!(ba > bl);
        }
        // enfilade of a long line vs frontal
        let fl = TargetGeo::new(500.0, 150.0, 3.0, 0.0, 1.0, MAN);
        let fr = TargetGeo::new(500.0, 150.0, 3.0, 1.0, 0.0, MAN);
        eprintln!("enfilade/frontal musket 60 m {:.2}", geo_ratio(&m, 60.0, 0.0, &fl, 1.0) / geo_ratio(&m, 60.0, 0.0, &fr, 1.0));
        eprintln!("enfilade/frontal bow 150 m {:.2}", geo_ratio(&bow, 150.0, 0.0, &fl, 1.0) / geo_ratio(&bow, 150.0, 0.0, &fr, 1.0));
    }
}

#[cfg(test)]
mod table {
    use super::*;
    use crate::data::{DamageClass, FireMode};

    /// Prints G(target)/G(reference) for the formations of common.json (600 men, frontal) next to
    /// the old target_mult: `cargo test -p battlesim firegeo::table -- --nocapture`.
    #[test]
    fn print_table() {
        let forms: serde_json::Value = serde_json::from_str(include_str!("../data/common.json")).unwrap();
        let mk = |id: &str, class: &str, mode: &str, range: f32| -> WeaponDef {
            serde_json::from_value(serde_json::json!({"id": id, "mode": mode, "class": class, "range": range, "rof": 2.0, "p_hit": [[0, 0.1]]})).unwrap()
        };
        let ws = [
            (mk("musket", "ballistic", "direct", 250.0), [30.0, 100.0, 200.0]),
            (mk("baker_rifle", "ballistic", "direct", 300.0), [50.0, 150.0, 300.0]),
            (mk("longbow", "missile", "direct", 280.0), [50.0, 150.0, 250.0]),
            (mk("crossbow", "missile", "direct", 250.0), [50.0, 150.0, 220.0]),
            (mk("sling", "missile", "direct", 140.0), [30.0, 80.0, 130.0]),
            (mk("javelin", "missile", "direct", 35.0), [10.0, 20.0, 30.0]),
            (mk("canister_6", "ballistic", "canister", 450.0), [100.0, 250.0, 400.0]),
        ];
        let _ = (DamageClass::Missile, FireMode::Direct);
        for f in forms["formations"].as_array().unwrap() {
            let id = f["id"].as_str().unwrap();
            let fw = f["file_w"].as_f64().unwrap() as f32;
            let rd = f["rank_d"].as_f64().unwrap() as f32;
            let mut ranks = f["ranks"].as_f64().unwrap_or(1.0) as f32;
            let mounted = f.get("mounted").and_then(|v| v.as_bool()).unwrap_or(false);
            let tm = f.get("target_mult").and_then(|v| v.as_f64()).unwrap_or(1.0);
            let men = if mounted { 300.0 } else { 600.0 };
            let all_round = f.get("all_round").and_then(|v| v.as_bool()).unwrap_or(false);
            if ranks <= 0.0 {
                ranks = 4.0;
            }
            let files = (men / ranks).max(1.0);
            let (w, d) = if all_round { let s = (men / 4.0 * fw / 1.0).max(10.0) / 1.0; (s / 4.0 + 2.0 * ranks * rd, s / 4.0 + 2.0 * ranks * rd) } else { (files * fw, ranks * rd) };
            let body = if mounted { HORSE } else { MAN };
            let tg = TargetGeo::new(men, w, d, 1.0, 0.0, body);
            let mut row = format!("{id:<16} old {tm:>4.2} |");
            for (wpn, rs) in &ws {
                for r in rs {
                    row += &format!(" {:.2}", geo_ratio(wpn, *r, 0.0, &tg, 1.0));
                }
                row += " |";
            }
            eprintln!("{row}");
        }
    }
}
