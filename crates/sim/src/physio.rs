//! Soldier and horse physiology: energy cost of what each body of men is doing, short-term
//! exhaustion and long-term endurance, heat balance and dehydration.
//!
//! Replaces per-pace fatigue constants with the physics of work:
//! - Energy cost of carrying a load on foot: Pandolf et al. (1977) with terrain factors (Soule &
//!   Goldman 1972; snow: Richmond et al. 2015). Limb-borne armour costs about twice its weight on
//!   the torso (Askew et al. 2012, plate armour raised walking cost 2.1-2.3x vs unloaded).
//! - Running: ~1 kcal/kg/km (ACSM), i.e. 4.0 W/kg per m/s.
//! - Fighting hand to hand: ~10 W/kg in active exchanges (12 in armour), work:rest ~2:1
//!   (Compendium 2024: sparring 7.8 MET, judo 11.3, boxing 12.3; judo/HEMA effort:pause 2:1).
//!
//! Sources and confidence for every value: docs/research/params/*.md. Values marked
//! PROVISIONAL have no direct source yet and are listed as open research items.
//! - Short-term reserve above critical power (W'; Monod & Scherrer 1965, Skiba 2012 recovery) and a
//!   slow endurance store (glycogen) that only food and hours of rest restore.
//! - Heat balance (simplified ISO 7933 predicted heat strain): metabolic heat, sun, convection and
//!   radiation through clothing, evaporative limit set by humidity and the kit's vapour
//!   permeability, sweat-rate ceiling; core temperature rises with stored heat. Hyperthermia and
//!   dehydration lower working capacity (Cheuvront et al. 2010; Nybo 2008).

use crate::data::Kind;
use crate::geom::smoothstep;
use crate::world::*;
use crate::fmath::DetMath;

/// Physical parameters of one body (a man, or a horse with its rider).
pub struct Body {
    pub mass: f32,
    pub area: f32,
    /// Metabolic power at VO2max (W).
    pub p_max: f32,
    /// Sweat ceiling expressed as evaporative heat (W).
    pub sweat_max: f32,
}

/// Saturation vapour pressure (kPa) at t (C), Tetens.
pub fn p_sat(t: f32) -> f32 {
    0.611 * (17.27 * t / (t + 237.3)).dexp()
}

/// Body mass of a pre-modern soldier: ~60-70 kg (energy_cost_locomotion.md, stature by era).
pub const MAN_KG: f32 = 65.0;
/// Effort men hold under a pace order, as a fraction of VO2max: self-paced load carriage tracks
/// ~45% VO2max for 1-3.5 h marches (Knapik 1989), 0.40 march; quick step 0.55 (self_paced_effort.md).
/// Charging/running is near-maximal effort, 0.90 (0.85-1.00; PROVISIONAL, no measured assault
/// intensity found): above critical power (0.75) it spends the W' reserve, so men struggling forward
/// through mud at a crawl still blow themselves (Agincourt: "could scarcely lift their weapons").
pub const EFFORT_MARCH: f32 = 0.40;
pub const EFFORT_QUICK: f32 = 0.55;
pub const EFFORT_CHARGE: f32 = 0.90;
/// Extra cost per metre on yielding ground, J/kg/m: loose sand 1.30 with eta 1.44 (two-point fit to
/// Zamparo et al. 1992; soft_ground_energetics.md pass 3). Mud: no study found; wet soft ground
/// uses the sand value scaled by wetness x softness (PROVISIONAL analogy).
pub const SINK_SAND: f32 = 1.30;

/// (melee_burst_k) Share of a fighting man's time in contact spent in an exchange of blows: work to
/// pause 2:1 (judo effort:pause 2:1-3:1, effort 20-30 s, pause ~10 s; HEMA duel in armour 90 s
/// work : 45 s rest, Mohammadalizadeh et al., Sensors 24:3443, 2024; combat_exertion.md 2a).
pub const FIGHT_WORK_SHARE: f32 = 2.0 / 3.0;
/// Bout-averaged metabolic power of hand-to-hand fighting, W per kg of body + half the kit, pauses
/// included (Compendium of Physical Activities 2024: sparring 9.1, simulated round 10.8, martial
/// arts 12.0, judo 13.1 W/kg; combat_exertion.md section 5: 10 unarmoured, ~12 in 35 kg of armour).
pub const FIGHT_BOUT_W_KG: f32 = 10.0;
/// Standing quietly, ~1.3 MET = 1.5 W/kg (combat_exertion.md 3a): the pauses of a bout.
pub const STAND_W_KG: f32 = 1.5;

/// (melee_burst_k) Extra metabolic power (W) of a man of mass w with `load` kg during the
/// exchanges themselves, above standing under arms: the bout average less the pauses, over the work
/// share, (10 - 1.5) / (2/3) = 12.75 W/kg. A 65 kg man in 25 kg of kit spends ~1.1 kW in an
/// exchange, above his critical power (~0.8 kW at VO2max 50): the bursts empty W', as the lactate
/// of combat sports (judo 8-14 mmol/L; armoured bout 8.2 after three 90 s rounds) says they do.
pub fn exchange_power(w: f32, load: f32) -> f32 {
    (FIGHT_BOUT_W_KG - STAND_W_KG) / FIGHT_WORK_SHARE * (w + 0.5 * load)
}

/// Short-term reserve W' as metabolic energy (J): ~18 kJ of work (Black et al. 2016) at ~23%
/// efficiency.
pub const WP_J: f32 = 80_000.0;

/// W' used (0..1) after `h` s at metabolic power m against critical power cp: spent above CP at
/// (m - cp) / W', refilled below it after Skiba et al. (2012).
pub fn wp_after(ff: f32, m: f32, cp: f32, h: f32) -> f32 {
    if h <= 0.0 {
        return ff;
    }
    if m > cp {
        (ff + (m - cp) * h / WP_J).min(1.0)
    } else {
        let d_mech = 0.25 * (cp - m);
        let tau = 546.0 * (-0.01 * d_mech).dexp() + 316.0;
        ff * (-h / tau).dexp()
    }
}

/// Slow-store draw per minute at intensity r (fraction of working capacity): ~30-35% of VO2max is
/// the most a man sustains for 8 hours, drawn ~ intensity^2 so that 8 h at 0.33 nearly exhausts it.
pub fn slow_draw(r: f32) -> f32 {
    if r > 0.2 { 0.015 * r * r } else { 0.0 }
}

/// A soldier's working capacity: VO2max power (W). Modern trained soldiers ~49-50 ml/kg/min
/// (endurance_recovery.md); levies lower (slope with quality PROVISIONAL).
pub fn man_p_max(quality: f32) -> f32 {
    let vo2 = 42.0 + 13.0 * quality.clamp(0.0, 1.0);
    MAN_KG * vo2 * 20.1 / 60.0
}

/// Fraction of capacity left: falls above ~38.5 C core and beyond 2% body-mass water loss
/// (Cheuvront & Kenefick 2014; slopes PROVISIONAL).
pub fn capacity(core: f32, dehyd: f32) -> f32 {
    (1.0 - 0.08 * (core - 1.5).max(0.0) - 0.03 * (dehyd * 100.0 - 2.0).max(0.0)).clamp(0.4, 1.0)
}

/// Yielding-ground cost per metre (J/kg/m) for terrain `sink` and wetness x softness `soft`.
pub fn sinkage(sink: f32, soft: f32) -> f32 {
    sink + SINK_SAND * soft.clamp(0.0, 1.0)
}

/// The fastest walking speed (m/s, <= v_max) at which a man's metabolic power stays within
/// `p_target` W: men under a march order slow down on soft ground, uphill and under heavy loads
/// rather than exceed the effort they can keep up (self_paced_effort.md).
pub fn effort_speed(w: f32, load: f32, limb: f32, g: f32, eta: f32, sink: f32, p_target: f32, v_max: f32) -> f32 {
    let p = |v: f32| foot_power(w, load, limb, v, g, eta, sink, 0.0);
    if p(v_max) <= p_target {
        return v_max;
    }
    if p(0.05) >= p_target {
        return 0.05;
    }
    let (mut lo, mut hi) = (0.05f32, v_max);
    for _ in 0..14 {
        let mid = 0.5 * (lo + hi);
        if p(mid) > p_target {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    lo
}

/// Metabolic power (W) of a man of mass w carrying `load` kg (limb-borne `limb` kg of it) moving
/// at v m/s up grade `g` (rise/run), on ground of terrain factor `eta` with an extra yielding-ground
/// cost `sink` J/kg/m, and fighting `fight` share of the time.
pub fn foot_power(w: f32, load: f32, limb: f32, v: f32, g: f32, eta: f32, sink: f32, fight: f32) -> f32 {
    // limb-borne kg cost ~2.7x torso kg: fitted to Askew et al. 2011 (35 kg harness, about half on
    // the limbs, raised walking cost 2.1-2.3x; leg-swing power +63%, breathing restricted)
    let l = load + 1.7 * limb;
    let stand = 1.5 * w + 2.0 * (w + l) * (l / w).powi(2);
    let gp = (g * 100.0).max(0.0);
    let mv = if v <= 2.2 {
        eta * (w + l) * (1.5 * v * v + 0.35 * v * gp)
    } else {
        // running: ~4 W/kg per m/s plus climbing (vertical work at ~25% efficiency)
        eta * (w + l) * (4.0 * v) + (w + l) * 9.81 * v * g.max(0.0) / 0.25
    };
    // pulling the feet out of yielding ground costs per metre, however slowly one goes
    let sinking = (w + l) * sink * v;
    // active exchanges at ~10 W/kg (12 in 35 kg of armour) for two-thirds of the time
    stand + mv + sinking + fight * (2.0 / 3.0) * 10.0 * (w + 0.5 * l)
}

/// Heat storage rate (W) for a body with metabolic power m under the given conditions.
/// Returns (storage W, evaporation W actually achieved).
pub fn heat_storage(b: &Body, m: f32, clo: f32, ta: f32, rh: f32, air_v: f32, walk_v: f32, sun: f32) -> (f32, f32) {
    // level walking does almost no external work: nearly all metabolic power becomes heat
    let h = m;
    // convective coefficient ~8.3 v^0.6 (ASHRAE; PROVISIONAL until the ISO 7933 form is checked)
    let var = air_v.clamp(0.2, 3.0);
    let vw = walk_v.clamp(0.0, 1.5);
    let hc = 8.3 * var.dpowf(0.6);
    let hr = 4.7;
    let icl = 0.155 * clo;
    let fcl = 1.0 + 0.31 * clo;
    let tsk = 35.0;
    // static total insulation, then ISO 7933 dynamic corrections for wind and walking (clothing is
    // pumped and compressed): CorrIT for Icl >= 0.6 clo, CorrIa nude, linear blend between
    let it_st = icl + 1.0 / (fcl * (hc + hr));
    let corr_ia = (-0.472 * var + 0.047 * var * var - 0.342 * vw + 0.117 * vw * vw).dexp();
    let corr_it6 = (0.043 - 0.398 * var + 0.066 * var * var - 0.378 * vw + 0.094 * vw * vw).dexp();
    let corr_it = if clo >= 0.6 { corr_it6 } else { ((0.6 - clo) * corr_ia + clo * corr_it6) / 0.6 };
    let it = it_st * corr_it.min(1.0);
    let dry = (tsk - ta) / it * b.area;
    // permeability index ~0.38 for ordinary clothing (ISO 9920); dynamic im = im * CorrE (<= 0.9)
    let im = 0.38;
    let corr_e = 2.6 * corr_it * corr_it - 6.5 * corr_it + 4.9;
    let im_dyn = (im * corr_e).min(0.9);
    // Lewis relation 16.5 K/kPa
    let re = it / (im_dyn * 16.5);
    let e_max = ((5.62 - rh * p_sat(ta)) / re * b.area).max(0.0);
    let e_req = h + sun - dry;
    if e_req <= 0.0 {
        // vasoconstriction and shivering defend the core: cold only slowly cools it
        return (e_req * 0.15, 0.0);
    }
    let e = e_req.min(e_max).min(b.sweat_max);
    (e_req - e, e)
}

impl World {
    /// (halt_feed_k) Body `i` cannot stand down to eat: an enemy within a bowshot (~300 m flight
    /// range, Strategikon, Dennis 1984 note 3), or it is shot at or in hand contact.
    fn unfed(&self, i: usize) -> bool {
        let e = &self.els[i];
        e.nearest_enemy.map(|(_, d)| d < 300.0).unwrap_or(false) || e.incoming_tick > 0.0 || e.melee_any || !e.contacts.is_empty()
    }

    pub fn physio_phase(&mut self) {
        let dt = self.dt;
        let w = &self.env.w;
        let ta = w.temp_c;
        let rh = w.humidity;
        // sun: elevation approximated as a sine arc between sunrise and sunset
        let clock = self.env.start_clock + self.t;
        let day = (self.env.sunset - self.env.sunrise).max(1.0);
        let ph = ((clock - self.env.sunrise) / day).clamp(0.0, 1.0);
        let elev = (std::f32::consts::PI * ph).dsin() * w.sun_peak;
        let cloud = (w.cloud + self.env.rain).min(1.0);
        let irr = 900.0 * elev * (1.0 - 0.75 * cloud);
        let wind = self.env.wind_speed;
        let wet = self.env.wet;
        let raining = self.env.rain;
        for i in 0..self.els.len() {
            if !self.els[i].active() {
                continue;
            }
            // (halt_feed_k) men who cannot stand down to eat recover the slow store at the unfed
            // rate of glycogen resynthesis, 1-2 mmol/kg ww/h, against the fed mean storage rate of 5-6
            // (Burke, van Loon & Hawley 2017, verified in the author manuscript)
            let feed = if self.tun.halt_feed_k > 0.0 && self.unfed(i) { 1.5 / 5.5 } else { 1.0 };
            let ut = &self.reg.unit_types[self.els[i].ut];
            let fm = &self.reg.formations[self.els[i].form];
            let e = &self.els[i];
            let mounted = fm.mounted || matches!(e.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
            let v = e.mv_speed;
            // only the ranks that can use their weapons fight (Polybius 18.29-30: five sarissa points;
            // hoplites 2-3); deeper ranks stand in support (pushing cost: open research item)
            let fighting_ranks = (fm.melee_ranks.min(e.ranks).max(1.0) / e.ranks.max(1.0)).min(1.0);
            let fight = e.engaged_share.min(1.0) * fighting_ranks * fm.fatigue;
            // (melee_burst_k) the fighting men's own work: in contact over `in_contact` of their
            // frontage, exchanging blows FIGHT_WORK_SHARE of that time (bursts, not a mean)
            let burst = self.tun.melee_burst_k > 0.0 && !mounted;
            let in_contact = e.engaged_share.clamp(0.0, 1.0);
            let duty_f = FIGHT_WORK_SHARE * in_contact;
            // rain soaks wool and linen: heavier kit, and wet clothing insulates poorly
            let clo0 = ut.clo.unwrap_or(0.5 + 0.03 * ut.load_kg);
            let soak = raining.max(0.0).min(1.0);
            let clo = clo0 * (1.0 - 0.4 * soak);
            let (body, m, r) = if mounted {
                // the horse does the work. VO2max ~130 ml/kg/min for warhorses (Thoroughbreds
                // 131-153), reached near racing speed (~13 m/s); walking ~20% of it. Linear between
                // those anchors. Sweat ~10 L/h (Lindinger 2022). Load effect PROVISIONAL.
                let b = Body { mass: 500.0, area: 4.5, p_max: 500.0 * 130.0 * 20.1 / 60.0, sweat_max: 10.0 * 2.42e6 / 3600.0 };
                let carried = 70.0 + ut.load_kg;
                let r = ((13.0 + 9.0 * v) / 130.0 * (1.0 + (carried - 100.0) / 500.0) * e.mv_eta.sqrt() + 0.5 * fight).min(1.3);
                let m = r * b.p_max;
                (b, m, r)
            } else {
                let mass = MAN_KG;
                // sweat ceiling 0.65 L/h unacclimatised to 1.0 acclimatised (ISO 7933): midpoint
                let b = Body { mass, area: 1.75, p_max: man_p_max(e.quality), sweat_max: 0.8 * 2.42e6 / 3600.0 };
                let load = ut.load_kg + 2.5 * soak * (clo0 - 0.4).max(0.0);
                let m = if burst {
                    // body mean (for heat): the fighting ranks' share of the men at their duty
                    let base = foot_power(mass, load, ut.limb_load_kg, v, e.mv_grade, e.mv_eta * fm.fatigue.max(0.5), e.mv_sink, 0.0);
                    base + fighting_ranks * duty_f * exchange_power(mass, load)
                } else {
                    foot_power(mass, load, ut.limb_load_kg, v, e.mv_grade, e.mv_eta * fm.fatigue.max(0.5), e.mv_sink, fight)
                };
                let r = m / b.p_max;
                (b, m, r)
            };
            let cap = capacity(e.core, e.dehyd);
            // critical power 70-80% of VO2max (Poole et al. 2016)
            let cp = 0.75 * body.p_max * cap;
            let air_v = wind + v;
            let sun = irr * if mounted { 0.6 } else { 0.25 } * body.area * 0.7 * if mounted { 1.0 } else { 1.0 / (1.0 + 0.5 * clo) };
            let (s, evap) = heat_storage(&body, m, if mounted { 0.3 } else { clo }, ta, rh, air_v, v, sun);
            // Depth bands with relief by ranks that is not instantaneous: the front band does the
            // fighting (all of `fight`, concentrated on its men), the rear band only stands; each has
            // its own short-term reserve and relief exchanges men (and so fatigue) between them.
            let banded = !mounted && e.band && e.rear_men > 0.0 && e.front_men > 0.0 && (self.tun.band_relief_s > 0.0 || burst);
            // (melee_burst_k) standing/moving power and exchange power of one foot soldier
            let (m_base, m_ex) = if burst {
                let load = ut.load_kg + 2.5 * soak * (clo0 - 0.4).max(0.0);
                let base = foot_power(MAN_KG, load, ut.limb_load_kg, v, e.mv_grade, e.mv_eta * fm.fatigue.max(0.5), e.mv_sink, 0.0);
                (base, base + exchange_power(MAN_KG, load))
            } else {
                (0.0, 0.0)
            };
            let band_m = if banded && !burst {
                let n = e.front_men + e.rear_men;
                let load = ut.load_kg + 2.5 * soak * (clo0 - 0.4).max(0.0);
                let eta = e.mv_eta * fm.fatigue.max(0.5);
                let fight_f = (fight * n / e.front_men).min(1.0);
                let mf = foot_power(MAN_KG, load, ut.limb_load_kg, v, e.mv_grade, eta, e.mv_sink, fight_f);
                let mr = foot_power(MAN_KG, load, ut.limb_load_kg, v, e.mv_grade, eta, e.mv_sink, 0.0);
                Some((mf, mr))
            } else {
                None
            };
            let relief_tau = self.tun.band_relief_s / e.drill.max(0.3);
            let in_melee = e.melee_any || in_contact > 0.0;
            let e = &mut self.els[i];
            // short-term reserve W' ~18 kJ of work (Black et al. 2016) = ~80 kJ metabolic at ~23%
            // efficiency; recovery after Skiba (2012). Horses' wind is `blown`.
            let wp_step = |ff: f32, m: f32| -> f32 {
                let wp = 80_000.0;
                if m > cp {
                    (ff + (m - cp) * dt / wp).min(1.0)
                } else {
                    let d_mech = 0.25 * (cp - m);
                    let tau = 546.0 * (-0.01 * d_mech).dexp() + 316.0;
                    ff * (-dt / tau).dexp()
                }
            };
            if burst {
                // a fighter's tick: duty x dt exchanging blows, the rest in the pauses
                let fighter = |ff: f32, duty: f32| -> f32 { wp_after(wp_after(ff, m_ex, cp, duty * dt), m_base, cp, (1.0 - duty) * dt) };
                if banded {
                    let (nf, nr) = (e.front_men, e.rear_men);
                    let mut ff = fighter(e.ff_f, duty_f);
                    let mut fr = wp_after(e.ff_r, m_base, cp, dt);
                    // relief by ranks only where a doctrine of it is on (band_relief_s)
                    if self.tun.band_relief_s > 0.0 {
                        let x = (dt / relief_tau).min(1.0);
                        let d = fr - ff;
                        ff += d * x;
                        fr -= d * x * (nf / nr).min(1.0 / x.max(1e-6));
                    }
                    e.ff_f = ff.clamp(0.0, 1.0);
                    e.ff_r = fr.clamp(0.0, 1.0);
                    e.fat_fast = (nf * e.ff_f + nr * e.ff_r) / (nf + nr);
                } else {
                    // one store: the men of a loose or all-round body take their turns
                    e.fat_fast = fighter(e.fat_fast, duty_f * fighting_ranks);
                }
            } else if let Some((mf, mr)) = band_m {
                let (nf, nr) = (e.front_men, e.rear_men);
                let mut ff = wp_step(e.ff_f, mf);
                let mut fr = wp_step(e.ff_r, mr);
                // relief: a share x of the front changes places with as many rear men
                let x = (dt / relief_tau).min(1.0);
                let d = fr - ff;
                ff += d * x;
                fr -= d * x * (nf / nr).min(1.0 / x.max(1e-6));
                e.ff_f = ff.clamp(0.0, 1.0);
                e.ff_r = fr.clamp(0.0, 1.0);
                e.fat_fast = (nf * e.ff_f + nr * e.ff_r) / (nf + nr);
            } else if !mounted {
                let wp = 80_000.0;
                if m > cp {
                    e.fat_fast = (e.fat_fast + (m - cp) * dt / wp).min(1.0);
                } else {
                    let d_mech = 0.25 * (cp - m);
                    let tau = 546.0 * (-0.01 * d_mech).dexp() + 316.0;
                    e.fat_fast *= (-dt / tau).dexp();
                }
            }
            // slow endurance store: ~30-35% of VO2max is the most a man sustains for 8 hours
            // (occupational physiology); drawn ~ intensity^2 so that 8 h at 0.33 nearly exhausts it
            let rr = r / cap;
            if burst {
                // per man: the fighters at their duty, the others standing or moving
                let pc = body.p_max * cap;
                let x_f = if banded { e.front_men / (e.front_men + e.rear_men) } else { fighting_ranks };
                let r_f = (m_base + duty_f * (m_ex - m_base)) / pc;
                let draw = x_f * slow_draw(r_f) + (1.0 - x_f) * slow_draw(m_base / pc);
                if draw > 0.0 {
                    e.fat_slow = (e.fat_slow + draw * dt / 60.0).min(1.0);
                } else if !in_melee {
                    // a halt out of contact restores some strength: PROVISIONAL ~5%/h
                    e.fat_slow = (e.fat_slow - 0.05 * feed * dt / 3600.0).max(0.0);
                }
            } else if rr > 0.2 {
                e.fat_slow = (e.fat_slow + 0.015 * rr * rr * dt / 60.0).min(1.0);
            } else {
                // a halt restores some strength (food, water, sitting down): PROVISIONAL ~5%/h
                e.fat_slow = (e.fat_slow - 0.05 * feed * dt / 3600.0).max(0.0);
            }
            // heat stored raises core temperature (specific heat ~3.49 kJ/kg/K)
            let c = body.mass * 3490.0;
            if s > 0.0 {
                e.core += s * dt / c;
            } else {
                e.core = (e.core + s * dt / c).max(0.0);
                // thermoregulation returns the core toward 37 C once heat can be shed
                e.core = (e.core - 0.5 * dt / 3600.0).max(0.0);
            }
            e.core = e.core.min(4.0);
            // sweat lost (latent heat 2430 J/g), partly replaced by drinking from canteens/water carriers
            let sweat_kg = evap * dt / 2.43e6;
            // drinking from canteens / water carriers: PROVISIONAL (water carriage by era is an open item)
            let drink_kg = 0.4 * dt / 3600.0 * if e.vel.len() < 0.3 && e.contacts.is_empty() { 1.0 } else { 0.25 };
            e.dehyd = (e.dehyd + (sweat_kg - drink_kg) / body.mass).max(0.0);
            // heat exhaustion: men drop out of the ranks once the core passes ~39 C (rate PROVISIONAL)
            if e.core > 2.0 && !mounted {
                let k = 0.01 * (e.core - 2.0) * dt / 60.0;
                let out = e.men * k;
                e.men -= out;
                e.absent += out;
            }
            // 38.5 C performance falls, 39-40 C heat exhaustion
            let heat = 0.6 * smoothstep(1.5, 3.0, e.core);
            let fast = if mounted { 0.0 } else { 0.85 * e.fat_fast };
            e.fatigue = (1.0 - (1.0 - fast) * (1.0 - e.fat_slow) + heat).clamp(0.0, 1.0);
            if band_m.is_some() || (burst && banded) {
                let (nf, nr) = (e.front_men, e.rear_men);
                let ff = (1.0 - (1.0 - 0.85 * e.ff_f) * (1.0 - e.fat_slow) + heat).clamp(0.0, 1.0);
                let fr = (1.0 - (1.0 - 0.85 * e.ff_r) * (1.0 - e.fat_slow) + heat).clamp(0.0, 1.0);
                e.fatigue = (nf * ff + nr * fr) / (nf + nr);
                e.fat_df = ff - e.fatigue;
                e.fat_dr = fr - e.fatigue;
            } else {
                e.fat_df = 0.0;
                e.fat_dr = 0.0;
                e.ff_f = e.fat_fast;
                e.ff_r = e.fat_fast;
            }
            let _ = wet;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pandolf_march() {
        // 70 kg soldier, 30 kg pack, 1.34 m/s on a road: ~400 W (Pandolf 1977)
        let m = foot_power(70.0, 30.0, 0.0, 1.34, 0.0, 1.0, 0.0, 0.0);
        assert!((350.0..450.0).contains(&m), "{m}");
    }

    #[test]
    fn armour_costs_more_on_limbs() {
        // Askew et al. 2011: 79 kg men, 35 kg plate harness, walking cost 2.1-2.3x unloaded
        for v in [1.0f32, 1.3] {
            let plate = foot_power(79.0, 35.0, 17.5, v, 0.0, 1.0, 0.0, 0.0);
            let none = foot_power(79.0, 0.0, 0.0, v, 0.0, 1.0, 0.0, 0.0);
            assert!((2.0..2.5).contains(&(plate / none)), "{}", plate / none);
        }
    }

    #[test]
    fn heat_strain_hot_humid_vs_cool() {
        let b = Body { mass: 65.0, area: 1.75, p_max: 1050.0, sweat_max: 540.0 };
        let (cool, _) = heat_storage(&b, 450.0, 1.2, 15.0, 0.5, 2.0, 1.3, 50.0);
        let (hot, _) = heat_storage(&b, 450.0, 1.2, 34.0, 0.7, 2.0, 1.3, 150.0);
        assert!(cool <= 0.0, "{cool}");
        assert!(hot > 50.0, "{hot}");
    }

    #[test]
    fn sand_cost_per_metre() {
        // Zamparo 1992: walking on sand ~3.1 J/kg/m at 3 km/h vs ~2.3 minimum on firm ground
        let w = 70.0;
        let v = 3.0 / 3.6;
        let sand = (foot_power(w, 0.0, 0.0, v, 0.0, 1.44, SINK_SAND, 0.0) - 1.5 * w) / (w * v);
        assert!((2.4..3.6).contains(&sand), "{sand}");
    }

    #[test]
    fn march_slows_on_soft_ground_and_under_load() {
        let pt = EFFORT_MARCH * man_p_max(0.6);
        let firm = effort_speed(MAN_KG, 25.0, 0.0, 0.0, 1.1, 0.0, pt, 1.6);
        let mud = effort_speed(MAN_KG, 25.0, 0.0, 0.0, 1.8, SINK_SAND, pt, 1.6);
        let plate_mud = effort_speed(MAN_KG, 32.0, 10.0, 0.0, 1.8, SINK_SAND, pt, 1.6);
        assert!(firm > 1.2 && mud < firm && plate_mud < mud, "{firm} {mud} {plate_mud}");
    }

    #[test]
    fn fighter_spent_within_minutes_and_recovers_in_a_lull() {
        // 65 kg man, 25 kg kit, quality 0.6: exchanges above CP, mean of old model below it
        let cp = 0.75 * man_p_max(0.6);
        let base = foot_power(MAN_KG, 25.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        let ex = base + exchange_power(MAN_KG, 25.0);
        assert!(ex > cp * 1.2, "{ex} {cp}");
        assert!(foot_power(MAN_KG, 25.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0) < cp);
        // fighting without relief (work:pause 2:1, dt 2 s): spent (W' 90% used) in 4-12 min
        let (mut ff, mut t) = (0.0f32, 0.0f32);
        while ff < 0.9 && t < 3600.0 {
            let d = FIGHT_WORK_SHARE;
            ff = wp_after(wp_after(ff, ex, cp, d * 2.0), base, cp, (1.0 - d) * 2.0);
            t += 2.0;
        }
        assert!((240.0..720.0).contains(&t), "{t}");
        // a 90 s lull standing gives back about a fifth (Skiba tau ~7 min)
        let after = wp_after(ff, base, cp, 90.0);
        assert!((0.65..0.8).contains(&after), "{after}");
    }
}
