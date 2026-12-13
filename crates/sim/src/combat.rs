//! Fire, charges, melee, pursuit, elephants, and casualty application.
//!
//! Fire is computed in a read-only pass (parallel with the `parallel`
//! feature), producing `Hit` records; they are then applied serially in
//! element order so results are deterministic regardless of threading.

use crate::data::{DamageClass, FireMode, Kind};
use crate::geom::{aspect_obb, aspect_of, sigmoid, smoothstep, Aspect, Obb, V2};
use crate::world::*;
use crate::fmath::DetMath;

/// (art_husband_k) Closing speed (m/s) toward the battery above which a body is coming on (a
/// column at the ordinary step makes ~1.2 m/s; a body dressing its ranks in place stays under it).
const HUSBAND_CLOSING_MS: f32 = 0.3;
/// (art_husband_k) Floor on the daylight left (min) over which the stock is spread: in the last
/// half hour before dark a battery fires what it has.
const HUSBAND_MIN_MIN: f32 = 30.0;

/// A body breaking or stepping clear of hand contact can still be reached across this gap.
pub(crate) const MELEE_BREAK_GAP_M: f32 = 5.0;

/// (refuse_mem / refuse_max) A "hedge" horses learn to shun: a formation whose cav_resist is at
/// least this -- pike blocks, squares, schiltrons, phalanxes, shield walls (common.json:
/// square 0.95, sarissa 0.9, shield wall 0.85, hoplite 0.8, battalia 0.8), not a line or manipular
/// order (0.4-0.6), against which horse came on again and again with some success.
pub const HEDGE_RESIST: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Fire,
    Artillery,
    Melee,
    Impact,
    Pursuit,
    Trample,
    /// (press_k) crushed and smothered in a packed press (compressive asphyxia)
    Crush,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub target: u32,
    pub src: u32,
    pub cas: f32,
    pub supp: f32,
    pub fear: f32,
    pub cause: Cause,
    pub aspect: Aspect,
}

#[derive(Clone, Debug, Default)]
pub struct FireOut {
    pub hits: Vec<Hit>,
    pub ammo_use: Vec<(usize, f32)>,
    pub reload_add: Vec<(usize, f32)>,
    pub smoke: f32,
    pub fired: bool,
}

/// P(a hit with penetration `pen` defeats protection `prot`), normalised so prot=0 -> 1.
#[inline]
pub fn defeat_prob(pen: f32, prot: f32) -> f32 {
    if prot <= 0.0 {
        return 1.0;
    }
    (sigmoid(6.0 * (pen - prot)) / sigmoid(6.0 * pen)).clamp(0.0, 1.0)
}

/// (plate_blow_k) P(a hand blow of energy uniform on `blow` J defeats plate of thickness uniform
/// on `plate` mm), with the defeating energy E(t) = 55 t^1.67 J (Williams' 55/110/175 J at
/// 1/1.5/2 mm). Midpoint rule over the thickness range.
pub fn plate_defeat(blow: [f32; 2], plate: [f32; 2]) -> f32 {
    const N: usize = 32;
    let (e0, e1) = (blow[0].min(blow[1]), blow[0].max(blow[1]));
    let (t0, t1) = (plate[0].min(plate[1]).max(0.01), plate[0].max(plate[1]).max(0.01));
    let mut acc = 0.0;
    for k in 0..N {
        let t = t0 + (t1 - t0) * (k as f32 + 0.5) / N as f32;
        let need = 55.0 * t.dpowf(1.67);
        acc += if e1 - e0 < 1e-3 {
            if e0 > need { 1.0 } else { 0.0 }
        } else {
            ((e1 - need) / (e1 - e0)).clamp(0.0, 1.0)
        };
    }
    acc / N as f32
}

/// (arrow_energy_k) P(a missile of energy uniform on `e` J defeats metal armour of thickness uniform
/// on `t` mm), the defeating energy k x 55 t^1.67 J (Williams' mild-steel law, k = the metal's share:
/// bronze 0.67). With `oblique`, the strike falls anywhere across a rounded plate (sin of the angle
/// from the normal uniform) and needs cos(angle)^-1.585 the energy (Matthew 2012: +10% at 20 deg,
/// +200% at 60 deg), glancing off past 70 deg (Williams). Midpoint rule.
pub fn energy_defeat(e: [f32; 2], t: [f32; 2], k: f32, oblique: bool) -> f32 {
    const NA: usize = 16;
    if !oblique {
        return plate_defeat_k(e, t, k);
    }
    let mut acc = 0.0;
    for a in 0..NA {
        let sn = (a as f32 + 0.5) / NA as f32;
        let cs = (1.0 - sn * sn).max(0.0).sqrt();
        // past 70 degrees from the normal (cos 0.342) the point glances off
        if cs < 0.342 {
            continue;
        }
        acc += plate_defeat_k(e, t, k * cs.dpowf(-1.585));
    }
    acc / NA as f32
}

fn plate_defeat_k(blow: [f32; 2], plate: [f32; 2], k: f32) -> f32 {
    const N: usize = 32;
    let (e0, e1) = (blow[0].min(blow[1]), blow[0].max(blow[1]));
    let (t0, t1) = (plate[0].min(plate[1]).max(0.01), plate[0].max(plate[1]).max(0.01));
    let mut acc = 0.0;
    for j in 0..N {
        let t = t0 + (t1 - t0) * (j as f32 + 0.5) / N as f32;
        let need = k * 55.0 * t.dpowf(1.67);
        acc += if e1 - e0 < 1e-3 {
            if e0 > need { 1.0 } else { 0.0 }
        } else {
            ((e1 - need) / (e1 - e0)).clamp(0.0, 1.0)
        };
    }
    acc / N as f32
}

/// (mail_k) P(a missile of energy uniform on `e` J defeats mail over padding needing uniform `need`
/// J struck square on). The strike falls anywhere across the rounded body (sin of the angle from the
/// normal uniform) and needs cos(angle)^-0.83 the energy: Williams' 45 deg strike needs about a third
/// more (via Devereaux 2019 [S]; ln(4/3) / ln(sqrt 2) = 0.83); past 70 deg it glances off.
pub fn mail_defeat(e: [f32; 2], need: [f32; 2]) -> f32 {
    const NA: usize = 16;
    let mut acc = 0.0;
    for a in 0..NA {
        let sn = (a as f32 + 0.5) / NA as f32;
        let cs = (1.0 - sn * sn).max(0.0).sqrt();
        if cs < 0.342 {
            continue;
        }
        let m = cs.dpowf(-0.83);
        acc += range_exceed(e, [need[0] * m, need[1] * m]);
    }
    acc / NA as f32
}

/// P(a missile of energy uniform on `e` J pierces a shield needing uniform `need` J).
pub fn range_exceed(e: [f32; 2], need: [f32; 2]) -> f32 {
    const N: usize = 32;
    let (e0, e1) = (e[0].min(e[1]), e[0].max(e[1]));
    let (n0, n1) = (need[0].min(need[1]), need[0].max(need[1]));
    let mut acc = 0.0;
    for j in 0..N {
        let n = n0 + (n1 - n0) * (j as f32 + 0.5) / N as f32;
        acc += if e1 - e0 < 1e-3 { if e0 > n { 1.0 } else { 0.0 } } else { ((e1 - n) / (e1 - e0)).clamp(0.0, 1.0) };
    }
    acc / N as f32
}

impl World {
    /// (arrow_energy_k) The share of missiles of weapon `w` from range `r` that defeat body `t`'s
    /// protection, by energy: a hit on the unarmoured part of the man (1 - armour_cover) defeats it;
    /// a hit on the armour defeats it if its energy (release energy x exp(-r / arrow_decay_m)) exceeds
    /// the armour's (energy_defeat, rounded plate); a hit on the shield (shield_share x `shield_f`, the
    /// shield's share by aspect) must first pierce it (shield_j). None when the weapon carries no
    /// release energy or the target no metal armour: the `pen` against `protection` rule applies.
    pub fn arrow_defeat(&self, t: usize, w: &crate::data::WeaponDef, r: f32, shield_f: f32) -> Option<f32> {
        if self.tun.arrow_energy_k <= 0.0 {
            return None;
        }
        let ej = w.arrow_j?;
        let ut = &self.reg.unit_types[self.els[t].ut];
        let f = if w.arrow_decay_m > 0.0 { (-r.max(0.0) / w.arrow_decay_m).dexp() } else { 1.0 };
        let e = [ej[0] * f, ej[1] * f];
        // the share of strikes on the armour that defeat it: plate by thickness, or (mail_k) mail by
        // the energy that defeats it over its padding
        let p_metal = match (ut.armour_mm, ut.mail_j) {
            (Some(mm), _) => energy_defeat(e, mm, ut.armour_k, true),
            (None, Some(mj)) if self.tun.mail_k > 0.0 => mail_defeat(e, mj),
            _ => return None,
        };
        let c = ut.armour_cover.clamp(0.0, 1.0);
        let through = match ut.shield_j {
            Some(sj) => range_exceed(e, sj),
            None => 1.0,
        };
        let s_full = ut.shield_share.clamp(0.0, 1.0);
        let fa = shield_f.clamp(0.0, 1.0);
        match ut.cover_out {
            Some(co) if self.tun.mail_k > 0.0 && s_full > 1e-3 => {
                // (mail_k) the armour inside the shield's cover and outside it differ (a shield wall
                // leaves the head, shins and feet): c = s c_in + (1 - s) c_out from the front. Of
                // the shield's part, the share fa still behind the shield (by aspect, raised in the
                // deep ranks) must first be pierced; the rest is open
                // a shield with no piercing figure stops the arrow (arrow_energy.md 3: 'the aspis is
                // taken to stop the arrow'; no figure is known for a kite or round shield either)
                let through = ut.shield_j.map(|sj| range_exceed(e, sj)).unwrap_or(0.0);
                let co = co.clamp(0.0, 1.0);
                let ci = ((c - (1.0 - s_full) * co) / s_full).clamp(0.0, 1.0);
                let b = |x: f32| (1.0 - x) + x * p_metal;
                Some((1.0 - s_full) * b(co) + s_full * (1.0 - fa) * b(ci) + s_full * fa * through * b(ci))
            }
            _ => {
                let body = (1.0 - c) + c * p_metal;
                let s = (ut.shield_share * shield_f).clamp(0.0, 1.0);
                // (shield_stop_k) a shield with no piercing figure stops the arrow (arrow_energy.md 3), as in
                // the mail_k arm above; `through` let every shield hit through
                let through = if self.tun.shield_stop_k > 0.0 && ut.shield_j.is_none() { 0.0 } else { through };
                Some((1.0 - s) * body + s * through * body)
            }
        }
    }

    /// (own_melee_k) Share of the arrows of weapon `w`, loosed by body `i` at body `tj` from range r, that
    /// would come down among the shooter's own men when `tj` is hand to hand with a body of i's side
    /// standing between them: ahead of the shooter, before its frontage, across the line of fire (flank
    /// archers shooting into the side of a press do not shoot over the friends in it); None when no such friend is in contact. The engine's own scatter
    /// (firegeo): the shot is aimed at the centre of the target's depth; its fall short of that point
    /// is N(0, sigma_g), sigma_g = sigma_v_total / t (the vertical spread at the face, over the
    /// descent slope). A shot that comes down short of the target's front, S = Phi(-depth/2 / sigma_g),
    /// crosses the friend's ranks in the man-height band over h / t of ground and strikes one of
    /// them with 1 - exp(-rho a (h/t + b)) (firegeo's crowd law).
    pub fn own_melee_risk(&self, i: usize, tj: usize, w: &crate::data::WeaponDef, r: f32, dz: f32, state: f32) -> Option<f32> {
        let (e, t) = (&self.els[i], &self.els[tj]);
        if !t.melee_any {
            return None;
        }
        let d_t = (t.pos - e.pos).len();
        let mut rho_f: f32 = 0.0;
        for &(c, _) in &t.contacts {
            let f = &self.els[c as usize];
            let rel = f.pos - e.pos;
            let fwd = V2::from_bearing(e.facing);
            // ahead of the shooter, before its own frontage: flank archers shooting into the side of a
            // press do not shoot over the friends in it (Agincourt: into the flanks of the French)
            let ahead = rel.dot(fwd) > 0.0 && rel.dot(fwd.perp()).abs() < 0.5 * (e.width + f.width);
            if f.side == e.side && f.active() && !f.state.fleeing() && ahead && (f.pos - e.pos).len() < d_t && f.obb().seg_span(e.pos, t.pos).is_some() {
                rho_f = rho_f.max(f.men / (f.width * f.depth).max(1.0));
            }
        }
        if rho_f <= 0.0 {
            return None;
        }
        let (sv0, _) = crate::firegeo::sigma_of(w, r);
        let ts = crate::firegeo::descent_slope(w, r, dz).max(1e-3);
        let sg = crate::firegeo::sigma_v_total(w, r, ts, sv0) * state / ts;
        let short = 0.5 * (1.0 - crate::firegeo::band(0.5 * t.depth, sg));
        let m = crate::firegeo::MAN;
        let hit = 1.0 - (-rho_f * m.a_front * (m.h / ts + m.a_side)).dexp();
        Some(short * hit)
    }

    /// The share of hand blows by body `x` that defeat body `y`'s protection on face `asp`:
    /// defeat_prob(melee_pen, protection), or (plate_blow_k) Williams' energy rule against plate.
    pub fn blow_pen(&self, x: usize, y: usize, asp: Aspect) -> f32 {
        let ux = &self.reg.unit_types[self.els[x].ut];
        if self.tun.plate_blow_k > 0.0 {
            if let Some(plate) = self.reg.unit_types[self.els[y].ut].plate_mm {
                return plate_defeat(ux.blow_j.unwrap_or([60.0, 130.0]), plate);
            }
        }
        defeat_prob(ux.melee_pen, self.protection(y, DamageClass::Missile, asp, true))
    }

    /// The share of a fresh man's killing power left to body `x`'s fighting ranks by fatigue:
    /// 1 - 0.6 x fatigue (design), or (blow_fatigue_k) 1 - 0.05 x fatigue: punch force fell 4.26%
    /// (strongest efforts 4.6%, weakest 9.8%) in ten amateur boxers brought to RPE >= 18 (Bioengineering
    /// 12:1355, 2025), the state the engine reads as an emptied W' (fatigue 0.85): 0.0426 / 0.85 =
    /// 0.05; and boxing bouts and sparring leave punch force and neuromuscular output undiminished
    /// (Finlay et al. 2023, Eur J Sport Sci, meta-analysis). The fewer blows of tired men are the
    /// lulls (lull_fatigue) and the work:rest duty (physio.rs), not this term.
    pub fn blow_fatigue(&self, x: usize) -> f32 {
        let a = if self.tun.blow_fatigue_k > 0.0 { 0.05 } else { 0.6 };
        1.0 - a * self.els[x].fatigue_front()
    }

    /// (dust_k) The share of body `i`'s sight left by the dust blown into its face: 1 / (1 +
    /// smoke_k x dust), dust = the share the wind lifts (Env::dust_lift) x how squarely the wind
    /// meets its front (cosine of the wind's way against its facing; none abeam or from behind).
    /// "A strong and blinding wind rose carrying dust into the eyes of the Romans, which prevented
    /// them from seeing their enemies" (Appian, Hann. 22; Livy 22.46.9). 1 with dust_k off.
    pub fn dust_sight(&self, i: usize) -> f32 {
        if self.tun.dust_k <= 0.0 {
            return 1.0;
        }
        let lift = self.env.dust_lift();
        if lift <= 0.0 || self.env.wind_speed <= 0.0 {
            return 1.0;
        }
        let e = &self.els[i];
        let into_face = -(self.env.wind * (1.0 / self.env.wind_speed)).dot(V2::from_bearing(e.facing));
        let dust = self.tun.dust_k * lift * into_face.max(0.0);
        1.0 / (1.0 + self.tun.smoke_k * dust)
    }

    pub fn protection(&self, ei: usize, class: DamageClass, aspect: Aspect, melee: bool) -> f32 {
        self.protection_from(ei, class, aspect, melee, None)
    }

    /// `protection`, knowing where the blow or missile comes from. (shield_hand_k) A body whose
    /// formation carries the shield on one side (`shield_side`, -1 = left: hoplite, phalangite, shield
    /// wall) is warded on its flank only from that side: Thuc. 5.71.1 [V] (Crawley: 'fear makes each
    /// man do his best to shelter his unarmed side with the shield of the man next him on the right').
    /// The flank share of the shield (0.35 for either side) goes all to the shield side (0.7) and none
    /// to the unarmed side (0), the mean over both sides unchanged; the rear keeps 0.
    pub fn protection_from(&self, ei: usize, class: DamageClass, aspect: Aspect, melee: bool, from: Option<V2>) -> f32 {
        let e = &self.els[ei];
        let p = &self.reg.unit_types[e.ut].protection;
        let shield_f = match aspect {
            Aspect::Front => 1.0,
            Aspect::Flank => 0.35,
            Aspect::Rear => 0.0,
        };
        let shield_f = if from.is_some() { self.shield_aspect(ei, aspect, from) } else { shield_f };
        // (dust_k) a shield wards only the blows and missiles the man sees coming (Appian, Hann. 22:
        // "not being able to see and avoid the enemy's weapons")
        let shield_f = shield_f * self.dust_sight(ei);
        if melee {
            // (press_k) the shield's warding share needs room to move it: x the share of men with room
            let ward = if self.tun.press_k > 0.0 && e.kind == Kind::Infantry { 1.0 - e.packed.clamp(0.0, 1.0) } else { 1.0 };
            return (p.melee + p.shield * 0.5 * shield_f * ward).min(0.97);
        }
        match class {
            DamageClass::Missile => (p.missile + p.shield * shield_f).min(0.97),
            DamageClass::Ballistic | DamageClass::Blast => p.ballistic,
            DamageClass::Roundshot => 0.0,
        }
    }

    /// The share of the shield that bears against a blow or missile from `aspect` (and, when known,
    /// from point `from`): front 1, flank 0.35, rear 0; (shield_hand_k) on the flank of a body whose
    /// formation carries the shield on one side, 0.7 from that side and 0 from the unarmed side.
    pub fn shield_aspect(&self, ei: usize, aspect: Aspect, from: Option<V2>) -> f32 {
        let e = &self.els[ei];
        match (aspect, from) {
            (Aspect::Front, _) => 1.0,
            (Aspect::Rear, _) => 0.0,
            (Aspect::Flank, Some(src)) if self.tun.shield_hand_k > 0.0 && self.reg.formations[e.form].shield_side != 0.0 => {
                let rel = (src - e.pos).dot(V2::from_bearing(e.facing).perp());
                if rel * self.reg.formations[e.form].shield_side > 0.0 { 0.7 } else { 0.0 }
            }
            (Aspect::Flank, _) => 0.35,
        }
    }

    pub fn weapon_count(&self, ei: usize, per_man: f32) -> f32 {
        let e = &self.els[ei];
        match e.kind {
            Kind::Artillery | Kind::Engine => {
                let crew = self.reg.unit_types[e.ut].crew_per_gun.max(1.0);
                (e.men / crew).floor().max(if e.men > 0.5 { 1.0 } else { 0.0 }) * per_man
            }
            Kind::Elephant | Kind::Chariot => {
                let crew = self.reg.unit_types[e.ut].crew.max(1.0);
                (e.men / crew).ceil() * per_man
            }
            _ => e.men * per_man,
        }
    }

    fn morale_factor(st: MState) -> f32 {
        match st {
            MState::Steady => 1.0,
            MState::Shaken => 0.8,
            MState::Wavering => 0.55,
            MState::Rallying => 0.4,
            _ => 0.15,
        }
    }

    /// Fire discipline for troops other than guns. A visible target can be
    /// outside the range at which the men have orders to open fire.
    pub(crate) fn holds_fire(&self, i: usize, tj: usize, r: f32, ha_swarm: bool) -> bool {
        let e = &self.els[i];
        let t = &self.els[tj];
        let doc = self.cmds[e.cmd].doctrine.fire_range;
        let fr = match doc {
            Some(fr) => fr * (1.0 + (0.5 - e.discipline).max(0.0)),
            None => self.effective_range(i),
        };
        // riflemen open at their own aimed range, not the line's volley range (half_hit_range)
        let fr = if self.reg.unit_weapons[e.ut].iter().any(|&(wi, _)| self.reg.weapons[wi].eff_range > 0.0) {
            fr.max(self.effective_range(i))
        } else {
            fr
        };
        let threatened = matches!(t.kind, Kind::Cavalry | Kind::Elephant | Kind::Chariot) && r < 150.0;
        // the hold-fire order is for an approaching enemy: once he halts and his fire is
        // costing us men, officers give the word and the line replies at its natural range
        let fr = if e.loss_rate > 0.003 { fr.max(self.effective_range(i)) } else { fr };
        // (ha_shot) horse archers shoot from the band between the foot's charge reach and most of
        // their bowshot -- they keep out of reach and shoot from there, not at the 'effective range'
        // of foot archers who hold their fire for the closing enemy (Plutarch, Crassus 24.4-5)
        let fr = if ha_swarm { fr.max(0.8 * self.max_range(i)) } else { fr };
        r > fr && !threatened
    }

    /// Fraction of a directional front whose firing cones reach the target.
    pub(crate) fn fire_frontage(&self, shooter: &Obb, target: &Obb, r: f32) -> f32 {
        let right = shooter.right;
        let rel = (target.c - shooter.c).dot(right);
        let ext = target.hw * target.right.dot(right).abs() + target.hd * target.fwd.dot(right).abs() + r * self.tun.fire_cone;
        let lo = (rel - ext).max(-shooter.hw);
        let hi = (rel + ext).min(shooter.hw);
        ((hi - lo) / (2.0 * shooter.hw).max(1.0)).clamp(0.0, 1.0)
    }

    /// Read-only fire computation for shooter i.
    pub fn compute_fire(&self, i: usize) -> FireOut {
        let mut out = FireOut::default();
        let e = &self.els[i];
        if !e.fighting() || e.melee_any || e.state == MState::Rallying {
            return out;
        }
        let Some(tj) = e.target else { return out };
        let tj = tj as usize;
        let t = &self.els[tj];
        if !t.active() {
            return out;
        }
        let f = &self.reg.formations[e.form];
        if f.limbered || e.setup_left > 0.0 {
            return out;
        }
        let moving = matches!(e.act, Act::Moving | Act::Charging | Act::Pursuing | Act::Evading | Act::Fleeing) && e.vel.len() > 0.3;
        let changing = e.form_left > 0.0;
        let t_obb = t.obb();
        let e_obb = e.obb();
        let r = e_obb.gap(&t_obb).max(1.0);
        let aspect = aspect_of(&t_obb, e.pos, e.width * 0.5);
        let tf = &self.reg.formations[t.form];
        let tterr = self.terrain.def_at(t.pos);
        let smoke = self.env.smoke_along(e.pos, t.pos);
        // (dust_k) the shooter's own sight, with dust blown into his eyes (Appian, Hann. 22)
        let vis_smoke = 1.0 / (1.0 + smoke * self.tun.smoke_k) * self.dust_sight(i);
        let vis_r = self.env.vis_range(self.terrain.elev_at(t.pos));
        let vis_fog = if r > vis_r { (vis_r / r).powi(2) } else { 1.0 };
        let geo = self.tun.fire_geo > 0.0;
        let sig = geo && self.tun.fire_sigma > 0.0;
        let qual_aim = self.tun.fire_q_lo + self.tun.fire_q_span * (0.7 * e.quality + 0.3 * e.experience);
        let qual = qual_aim * self.leadership(i);
        let supp_f = 1.0 - 0.6 * e.suppression.min(1.0);
        // (fire_sigma) suppression spoils the aim (sigma), not the loading
        let condition = (if sig { 1.0 } else { supp_f }) * (1.0 - 0.3 * e.fatigue) * Self::morale_factor(e.state) * (0.5 + 0.5 * e.cohesion) * if changing { 0.3 } else { 1.0 };
        let wet = self.env.rain.clamp(0.0, 1.0); // rain intensity 0..1
        let ov = if f.all_round { 1.0 } else { self.fire_frontage(&e_obb, &t_obb, r) };
        // flat-trajectory fire only from the part of the front with a clear line (tactics::fire_clear)
        let flat = self.reg.unit_weapons[e.ut].iter().any(|&(w, _)| matches!(self.reg.weapons[w].class, DamageClass::Ballistic | DamageClass::Roundshot));
        let traj = self.tun.traj_k > 0.0;
        // (mask_missile) share of the front with a clear flat line for missiles too (lazy: once)
        let mask_mis = traj && self.tun.mask_missile > 0.0;
        let mut mis_clear: Option<f32> = None;
        let ov_geo = ov;
        let ov = if flat && !traj {
            ov * self.target_clear_now(i, tj)
        } else {
            ov
        };
        // (prone_k) foot ordered to keep under cover lie down while only guns play on them
        let prone = if self.tun.prone_k > 0.0 { self.lying_down(tj) } else { false };
        let is_gun = matches!(e.kind, Kind::Artillery | Kind::Engine);
        let ha_swarm = self.tun.ha_shot > 0.0 && self.is_horse_archer(i);
        if !is_gun && self.holds_fire(i, tj, r, ha_swarm) {
            return out;
        }
        // artillery uses canister when in range, else roundshot/shell
        let weapons = &self.reg.unit_weapons[e.ut];
        let canister_in_range = weapons.iter().enumerate().any(|(k, &(wi, _))| {
            let w = &self.reg.weapons[wi];
            w.mode == FireMode::Canister && r <= w.range * 0.9 && e.ammo[k] > 0.0
        });
        // (first_volley_k) the first volley after a pause is the one this tick fires: first_left is
        // set only after compute_fire has run, so the pause itself marks it
        let first = if e.first_left > 0.0 || (self.tun.first_volley_k > 0.0 && e.idle_fire_s > 90.0) { 1.0 } else { 0.0 };
        // (loophole_k) a target firing from behind a loopholed wall has the wall's cover
        let (terr_cover_fire, terr_cover_art) = match self.terrain.loophole_cover(e.pos, t.pos) {
            Some(w) => (tterr.cover_fire.min(w.cover_fire), tterr.cover_art.min(w.cover_art)),
            None => (tterr.cover_fire, tterr.cover_art),
        };
        let dz_st = self.terrain.elev_at(e.pos) - self.terrain.elev_at(t.pos);
        let elev_bonus = (1.0 + (dz_st / r).clamp(-0.2, 0.2)).clamp(0.85, 1.15);
        // (fire_geo) the target as the shot sees it (sim::firegeo)
        let tgeo = if geo {
            let shot = (t.pos - e.pos).norm();
            let c = shot.dot(t_obb.fwd).abs();
            let s = shot.dot(t_obb.right).abs();
            let mut body = crate::firegeo::body_of(t.kind, tf.mounted, prone && self.tun.prone_k > 0.0);
            // (fire_sil) a horse fills less of its box than a man of his (firegeo::HORSE_FILL)
            if self.tun.fire_sil > 0.0 && (t.kind == Kind::Cavalry || tf.mounted) && !matches!(t.kind, Kind::Elephant | Kind::Chariot) {
                let k = crate::firegeo::HORSE_FILL / crate::firegeo::MAN_FILL;
                body.a_front *= k;
                body.a_side *= k;
            }
            let bodies = match t.kind {
                Kind::Elephant | Kind::Chariot => (t.men / self.reg.unit_types[t.ut].crew.max(1.0)).ceil(),
                _ => t.men,
            };
            Some((crate::firegeo::TargetGeo::new(bodies, t.width, t.depth, c, s, body), body))
        } else {
            None
        };
        // (fire_cover / fire_canopy) what lies over the ranks behind the front: raised shields or pikes
        let tut = &self.reg.unit_types[t.ut];
        let t_pike = tut.tags.iter().any(|x| x == "pike");
        let t_rd = (t.depth / t.ranks.max(1.0)).max(0.3);
        let t_fw = tf.file_w.max(0.3);
        let cover_on = geo && self.tun.fire_cover > 0.0 && tut.protection.shield_w > 0.0 && !t_pike && !tf.mounted && t.kind == Kind::Infantry;
        let canopy_on = geo && self.tun.fire_canopy > 0.0 && t_pike && t.kind == Kind::Infantry && t.ranks > 1.0;
        // Who holds his shield up: halted, the rear ranks raise them (Plutarch, Antony 45; Dio 49.30);
        // walking, only drilled men keep the roof, and less so the faster they step (at the unit's run,
        // ~3 m/s for foot, drill_paces.md 2, no man holds a shield overhead and keeps his feet);
        // charging, pursuing, fleeing or fighting (rear ranks press shields into the backs in front),
        // none. drill is the unit's drill multiplier (1 = average), capped at 1 as a share.
        let raise = if !cover_on || t.melee_any || matches!(t.act, Act::Charging | Act::Pursuing | Act::Evading | Act::Fleeing | Act::Melee | Act::Rampage) || t.state.fleeing() {
            0.0
        } else {
            let v = t.vel.len();
            if v < 0.3 { 1.0 } else { t.drill.clamp(0.0, 1.0) * (1.0 - v / tut.run.max(1.0)).clamp(0.0, 1.0) }
        };
        let layer = match &tgeo {
            Some(_) => {
                let shot = (t.pos - e.pos).norm();
                t_rd * shot.dot(t_obb.fwd).abs() + t_fw * shot.dot(t_obb.right).abs()
            }
            None => t_rd,
        };
        for (k, &(wi, per_man)) in weapons.iter().enumerate() {
            let w = &self.reg.weapons[wi];
            if e.ammo[k] <= 0.0 || r > w.range || r < w.min_range {
                continue;
            }
            if moving && !w.fire_on_move {
                continue;
            }
            // Within a lunge of a formed enemy facing them, foot cannot draw a bow or whirl a sling:
            // the men need shield and spear, and a man who lowers his shield to shoot at a few paces
            // is speared before he looses (Hdt 9.62: at Plataea the Persians "dropped their bows"
            // and met the Spartans hand to hand once they closed). Thrown weapons (javelin, pilum,
            // axe: short range) are exactly what is used at this distance and are not affected.
            if self.tun.close_fire_m > 0.0
                && e.kind == Kind::Infantry
                && w.class == DamageClass::Missile
                && w.range > 60.0
                && r < self.tun.close_fire_m
                && !t.state.fleeing()
                && t.kind != Kind::Artillery
                && (e.pos - t.pos).dot(V2::from_bearing(t.facing)) > 0.0
            {
                continue;
            }
            if is_gun && (w.mode == FireMode::Roundshot || w.mode == FireMode::Shell) && canister_in_range && w.mode == FireMode::Roundshot {
                continue;
            }
            if w.mode == FireMode::AntiTank {
                continue;
            }
            // (traj_k) a battery's howitzers fire canister too once the enemy is that close: their
            // shell is not fired on top of the battery's full canister (which counts every piece)
            if traj && is_gun && w.mode == FireMode::Shell && canister_in_range {
                continue;
            }
            let count = self.weapon_count(i, per_man);
            if count <= 0.0 {
                continue;
            }
            // (traj_k) this weapon's own line of fire past friends: shell lobbed over them, roundshot
            // along its arc, canister and musketry along the chord (tactics::fire_arc)
            let clear_w = if traj && flat {
                if w.mode == FireMode::Shell || w.indirect {
                    1.0
                } else if matches!(w.class, DamageClass::Ballistic | DamageClass::Roundshot) {
                    let arc = if w.mode == FireMode::Roundshot && w.mv > 0.0 { Self::arc_height(w.mv, r) } else { 0.0 };
                    self.target_clear_arc(i, tj, arc)
                } else {
                    1.0
                }
            } else if mask_mis && w.class == DamageClass::Missile && !matches!(e.kind, Kind::Elephant | Kind::Chariot) {
                // (mask_missile) arrows, bolts, stones and javelins do not pass through friends:
                // the masked share of the front is blocked, or (bows, slings) shoots high over
                // them at mask_missile of the aimed effect (Strategikon II.6: "ineffectual")
                let c = *mis_clear.get_or_insert_with(|| self.target_clear_rays(i, tj, 0.0, true));
                if crate::dbg_env("BSIM_DEBUG_FIRE") == Some("MASK") && c < 1.0 {
                    eprintln!("MASK {} | {} | {} | r={:.0} c={:.1}", e.name, w.id, t.name, r, c);
                }
                if w.lob { c + (1.0 - c) * self.tun.mask_missile.min(1.0) } else { c }
            } else {
                1.0
            };
            let ov = if traj { ov_geo * clear_w } else { ov };
            let firing = if is_gun || matches!(e.kind, Kind::Elephant | Kind::Chariot) {
                // (traj_k) only the guns with a clear line of fire shoot
                if traj { count * clear_w } else { count }
            } else if f.all_round {
                // one face (two if attacked at a corner) of a square
                count * (f.fire_ranks / e.ranks.max(1.0)).min(1.0) * 0.3
            } else {
                let files = (e.width / f.file_w).max(1.0);
                // (fire_ranks_k) men in loose order each have their own line of shot, and bows and
                // slings are loosed over the heads of the ranks in front (the Persian shield-and-bow
                // block: Hdt 7.61, 9.61-62; the Strategikon's mixed files, II.6): every rank shoots
                let all_ranks = self.tun.fire_ranks_k > 0.0 && (f.file_w >= 2.0 || w.lob);
                let front = if all_ranks { count } else { count.min(files * f.fire_ranks * per_man.min(1.0)) };
                // (ha_shot) a horse-archer swarm is not a box with a firing front: the riders come up
                // in turn, loose, and wheel away (Arrian, Tactica 40; the Parthian circling of Carrhae,
                // Plutarch, Crassus 24.4-25.1), so about half of them are loosing at any moment
                let front = if ha_swarm { front.max(0.5 * count) } else { front };
                front * ov
            };
            if firing <= 0.0 {
                continue;
            }
            // (ground_rest_k) a bow drawn set on the ground does not misfire in the rain; what
            // the wet takes from it is the footing to set it (below)
            let rest = self.tun.ground_rest_k > 0.0 && w.ground_rest;
            let misfire = w.misfire + if rest { 0.0 } else { w.rain_misfire * wet };
            // Fire control: formed musketeers open with volleys given by word of command (slower,
            // levelled together, officers checking the aim) and then the fire degenerates into
            // fire at will (faster, hasty, high, through the smoke) — Muir, Nosworthy, Hughes.
            // Loose-order troops always fire individually aimed shots.
            let (rof_ctl, acc_ctl) = if w.class == DamageClass::Ballistic && w.mode == FireMode::Direct && f.file_w < 1.5 {
                let n_ctl = self.cmds[e.cmd].doctrine.controlled_volleys.unwrap_or(match self.era {
                    crate::scenario::Era::EarlyModern | crate::scenario::Era::Napoleonic => 2,
                    crate::scenario::Era::Acw => 1,
                    _ => 0,
                });
                let controlled = e.fire_seq < n_ctl && e.officers > 0.4 && matches!(e.state, MState::Steady | MState::Shaken);
                if controlled {
                    (0.6, 1.3)
                } else {
                    (1.0, 0.75 + 0.25 * e.discipline)
                }
            } else {
                (1.0, 1.0)
            };
            let rof = w.rof * rof_ctl * e.drill.clamp(0.5, 1.6) * condition * (1.0 - misfire).max(0.05);
            // (ground_rest_k) Curtius 8.14.19 (Hydaspes): the long, heavy arrows could not be
            // fitted unless the bow was first set on the ground, 'and then, the ground slippery and
            // hindering the attempt, while they laboured at their shots they were overtaken by the
            // speed of the enemy': shots fall in proportion to the ground's wetness
            let rof = if rest { rof * (1.0 - self.env.wet.clamp(0.0, 1.0)) } else { rof };
            // (art_husband_k) guns ordered to fire only on troops "come under their fire" and to economise
            // ammunition: on troops not coming on and beyond effective range a battery fires no faster
            // than its rounds left over the daylight left
            let rof = if self.tun.art_husband_k > 0.0 && is_gun && self.cmds[e.cmd].doctrine.guns_on_troops == Some(true) && w.ammo > 0.0 && matches!(w.mode, FireMode::Roundshot | FireMode::Shell) && !canister_in_range {
                let to_gun = (e.pos - t.pos).norm();
                let closing = t.vel.dot(to_gun) > HUSBAND_CLOSING_MS;
                // "came under their fire": inside the piece's effective range, where its chance of a
                // hit is still half its point-blank chance (6-pdr ~720 m, 9-pdr ~800 m, 3-pdr ~550 m from
                // the weapon tables; artillery.md: effective 550-825, 725-825, 400 m)
                let eff = Self::half_hit_range(w);
                if closing || r <= eff {
                    rof
                } else {
                    let left_min = (self.env.dark_in(self.t) / 60.0).max(HUSBAND_MIN_MIN);
                    let sustain = e.ammo[k] * w.ammo / left_min;
                    if crate::dbg_env("BSIM_DEBUG_FIRE").map(|n| n == "HUSBAND").unwrap_or(false) {
                        eprintln!("husband t={:.0} {} -> {} r={:.0} rof={:.2} sustain={:.3} left={:.0}rds/{:.0}min", self.t, e.name, t.name, r, rof, sustain, e.ammo[k] * w.ammo, left_min);
                    }
                    rof.min(sustain)
                }
            } else {
                rof
            };
            let shots = firing * rof * self.dt / 60.0;
            let first_mult = 1.0 + (w.first_volley - 1.0) * first;
            // (first_care_k) the opening volley's premium comes from the controlled-volley aim and the
            // clean air (smoke) modelled here; the unsourced first_volley no longer counts them again
            let first_mult = if self.tun.first_care_k > 0.0 { 1.0 } else { first_mult };
            let vis = vis_smoke * vis_fog;
            // (fire_sigma) the shooter's aim: quality, smoke, controlled volley and the care of a first
            // load widen or narrow sigma; the old linear factors become 1 below
            let (aim_state, qual, vis, first_mult, acc_ctl) = if sig {
                let first_care = 1.0 + (w.first_volley.min(1.2) - 1.0) * first;
                let first_care = if self.tun.first_care_k > 0.0 { 1.0 } else { first_care };
                let sup = if w.mode == FireMode::Direct { supp_f } else { 1.0 };
                let acc = if w.mode == FireMode::Direct { acc_ctl } else { 1.0 };
                (1.0 / (qual_aim * vis_smoke * first_care * sup * acc).max(0.05), qual / qual_aim, vis_fog, 1.0, 1.0)
            } else {
                (1.0, qual, vis, first_mult, acc_ctl)
            };
            let geo_mult = |w: &crate::data::WeaponDef| -> f32 {
                match &tgeo {
                    Some((tg, _)) => crate::firegeo::geo_ratio(w, r, dz_st, tg, aim_state),
                    None => tf.target_mult,
                }
            };
            let class_prot = self.protection_from(tj, w.class, aspect, false, Some(e.pos));
            let defeat = defeat_prob(w.pen, class_prot);
            // (arrow_energy_k) the missile's energy at this range against the metal it meets
            let defeat = self.arrow_defeat(tj, w, r, self.shield_aspect(tj, aspect, Some(e.pos)) * self.dust_sight(tj)).unwrap_or(defeat);
            let missile_def = if w.class == DamageClass::Missile && self.tun.fire_mdef <= 0.0 { tf.missile_def.max(0.1) } else { 1.0 };
            let mut cas;
            let mut dbg_tm = tf.target_mult;
            // suppression is fear of being hit: arrows rattling off plate frighten little
            let mut supp = shots * w.suppression / t.men.max(10.0) * (0.25 + 0.75 * defeat);
            match w.mode {
                FireMode::Direct => {
                    let tm = geo_mult(w);
                    dbg_tm = tm;
                    let eb = if geo { 1.0 } else { elev_bonus };
                    let p = w.p_at(r) * self.tun.fire_mult * tm * terr_cover_fire * vis * qual * first_mult * acc_ctl * eb / missile_def;
                    let p = if geo { p.min(0.95) } else { p };
                    // (own_melee_k) arrows arced over one's own men locked hand to hand with the target:
                    // the shooters hold when more of them would fall among their own than strike the enemy
                    if self.tun.own_melee_k > 0.0 && w.lob && w.class == DamageClass::Missile {
                        if let Some(f) = self.own_melee_risk(i, tj, w, r, dz_st, aim_state) {
                            if f > p {
                                continue;
                            }
                        }
                    }
                    cas = shots * p * w.lethality * defeat;
                    // (fire_cover / fire_canopy) the hits falling into the ranks behind the front pass
                    // the raised shields (cover) or the raised pikes (canopy) first
                    if w.class == DamageClass::Missile && (cover_on || canopy_on) {
                        if let Some((tg, _)) = &tgeo {
                            let (g, gf, ts) = crate::firegeo::geo_split(w, r, dz_st, tg, aim_state, layer);
                            if g > 1e-6 {
                                let deep = ((g - gf) / g).clamp(0.0, 1.0);
                                let cover = if cover_on {
                                    let pr = &tut.protection;
                                    raise * crate::firegeo::shield_cover(pr.shield_w, pr.shield_h, pr.shield_fill(), t_fw, t_rd, ts)
                                } else {
                                    0.0
                                };
                                let canopy = if canopy_on { crate::firegeo::pike_canopy(tut.reach, t.ranks, t_fw, t_rd, tg.chord, ts) } else { 0.0 };
                                // a rear-rank man whose shield is raised is not also covered by it in front
                                let defeat_deep = if cover_on {
                                    let shield_f = match aspect { Aspect::Front => 1.0, Aspect::Flank => 0.35, Aspect::Rear => 0.0 };
                                    let shield_f = if self.tun.shield_hand_k > 0.0 { self.shield_aspect(tj, aspect, Some(e.pos)) } else { shield_f };
                                    let pr = &tut.protection;
                                    defeat_prob(w.pen, (pr.missile + pr.shield * shield_f * (1.0 - raise)).min(0.97))
                                } else {
                                    defeat
                                };
                                // (arrow_energy_k) the deep ranks' defeat by energy too, their shields raised
                                let defeat_deep = if cover_on { self.arrow_defeat(tj, w, r, self.shield_aspect(tj, aspect, Some(e.pos)) * (1.0 - raise)).unwrap_or(defeat_deep) } else { defeat_deep };
                                let k = (1.0 - deep) * defeat + deep * (1.0 - cover) * (1.0 - canopy) * defeat_deep;
                                if crate::dbg_env("BSIM_DEBUG_COVER").map(|n| n == t.name).unwrap_or(false) {
                                    eprintln!("cover t={:.0} {} <- {} r={:.0} theta={:.0}deg deep={:.2} raise={:.2} cover={:.2} canopy={:.2} defeat {:.2}/{:.2} mult={:.2}",
                                        self.t, t.name, e.name, r, ts.datan().to_degrees(), deep, raise, cover, canopy, defeat, defeat_deep, k / defeat.max(1e-6));
                                }
                                cas = shots * p * w.lethality * k;
                            }
                        }
                    }
                    if prone && !geo {
                        // a prone man presents ~1/4 of a standing man's target (data.rs target_mult note)
                        cas /= 1.0 + 3.0 * self.tun.prone_k;
                    }
                    if crate::dbg_env("BSIM_DEBUG_FIRE").map(|n| n == e.name).unwrap_or(false) {
                        eprintln!("fire t={:.0} {} -> {} r={:.0} firing={:.0} shots={:.1} p_at={:.3} p={:.4} (tgt_mult {:.2} cover {:.2} vis {:.2} qual {:.2} mdef {:.2}) defeat={:.3} leth={:.2} cas={:.3}",
                            self.t, e.name, t.name, r, firing, shots, w.p_at(r), p, tm, terr_cover_fire, vis, qual, missile_def, defeat, w.lethality, cas);
                    }
                }
                FireMode::Canister => {
                    let tm = if geo { geo_mult(w) } else { tf.target_mult.sqrt() };
                    dbg_tm = tm;
                    let p = w.p_at(r) * self.tun.art_mult * tm * terr_cover_fire * vis * qual * first_mult;
                    cas = shots * w.pellets * p * w.lethality * defeat;
                    if prone && !geo {
                        cas /= 1.0 + self.tun.prone_k;
                    }
                }
                FireMode::Roundshot => {
                    let p = (w.p_at(r) * self.tun.art_mult * vis * qual * elev_bonus).min(0.95);
                    // men struck along the ball's path through the target block (true geometry: frontal vs oblique vs enfilade)
                    let shot = (t.pos - e.pos).norm();
                    let c = shot.dot(t_obb.fwd).abs().max(1e-3);
                    let sn = shot.dot(t_obb.right).abs().max(1e-3);
                    let path = (t.depth / c).min(t.width / sn).max(0.5);
                    let density = t.men / (t.width * t.depth).max(1.0);
                    // effective width of the ball's lethal lane incl. bounce: 0.7 m for a man seen from
                    // the front; (fire_geo) the body's presented width + the same 0.25 m of ball and bounce
                    let lane = match &tgeo {
                        Some((_, b)) => b.a_front * c + b.a_side * sn + 0.25,
                        None => 0.7,
                    };
                    let files_in_path = (path * density * lane).clamp(0.3, self.tun.roundshot_max_files);
                    // (hollow_sq_k) a hollow square: the ball crosses the two faces in its path, n ranks
                    // each, not the men of all four faces spread over the hollow
                    let files_in_path = if self.tun.hollow_sq_k > 0.0 && tf.all_round {
                        files_in_path.min((2.0 * t.ranks.max(1.0) * lane / tf.file_w.max(0.3)).max(0.3))
                    } else {
                        files_in_path
                    };
                    let mud = self.terrain.wet_at(t.pos, self.env.wet) * tterr.mud_sens * self.tun.ricochet_wet_k;
                    let ricochet = (1.0 - mud).clamp(0.3, 1.0);
                    // (graze_k) the ball's graze and bound on the ground under fire (sim::graze)
                    let (ricochet, files_in_path) = if self.tun.graze_k > 0.0 && !w.descent.is_empty() {
                        let el = |p: V2| self.terrain.elev_at(p);
                        let sigma = (crate::graze::RANGE_SD * r).max(5.0);
                        let front = t.pos - shot * (0.5 * path);
                        let slope_t = (el(t.pos + shot * 15.0) - el(t.pos - shot * 15.0)) / 30.0;
                        let slope_f = (el(front) - el(front - shot * sigma)) / sigma;
                        let soft_t = (self.env.wet * tterr.mud_sens).clamp(0.0, 1.0);
                        let soft_f = (self.env.wet * self.terrain.def_at(front - shot * (0.5 * sigma)).mud_sens).clamp(0.0, 1.0);
                        // the standing man's height: men lying down are the prone_k factor below
                        let h = crate::firegeo::body_of(t.kind, tf.mounted, false).h;
                        // a gun above its target: the ball comes down steeper by dz / r (graze.rs 5)
                        let rise = (el(e.pos) - el(t.pos)) / r.max(1.0);
                        let desc = |x: f32| (crate::data::interp(&w.descent, x).max(if x > w.descent[w.descent.len() - 1][0] { w.descent[w.descent.len() - 1][1] } else { 0.0 }) + rise).max(0.0);
                        let (pm, fm) = crate::graze::factors(&desc, r, path, h, slope_t, slope_f, soft_t, soft_f);
                        if crate::dbg_env("BSIM_DEBUG_FIRE").map(|n| n == "GRAZE" || n == t.name).unwrap_or(false) {
                            eprintln!("graze t={:.0} {} -> {} r={:.0} desc={:.1}deg path={:.1} slope_t={:.3} slope_f={:.3} soft={:.2}/{:.2} p_mult={:.2} files_mult={:.2} old={:.2}",
                                self.t, e.name, t.name, r, desc(r).datan().to_degrees(), path, slope_t, slope_f, soft_t, soft_f, pm, fm, ricochet);
                        }
                        (pm, (files_in_path * fm).max(0.3))
                    } else {
                        (ricochet, files_in_path)
                    };
                    let mounted = if tf.mounted && !geo { 1.4 } else { 1.0 };
                    let cover = terr_cover_art;
                    // (prone_k) men lying down: the ball strikes only where it grazes among them
                    let files_in_path = if prone { files_in_path / (1.0 + 3.0 * self.tun.prone_k) } else { files_in_path };
                    cas = shots * p * w.lethality * files_in_path.dpowf(0.85) * ricochet * mounted * cover * if geo { 1.0 } else { tf.target_mult.sqrt() };
                    supp *= 2.0;
                }
                FireMode::Shell => {
                    let p = w.p_at(r) * self.tun.art_mult * vis * qual;
                    let density = (t.men / (t.width * t.depth).max(1.0)).min(3.0);
                    let area = std::f32::consts::PI * w.blast_radius * w.blast_radius;
                    let wet_dud = 1.0 - 0.3 * self.terrain.wet_at(t.pos, self.env.wet) * tterr.mud_sens; // shells bury in mud
                    cas = shots * p * density * area * w.lethality * terr_cover_art * wet_dud;
                }
                FireMode::AntiTank => {
                    cas = 0.0;
                }
            }
            // bonus vs tags (e.g. javelins vs elephants)
            cas *= self.tag_bonus(e.ut, t.ut, t.state);
            // (eleph_crew_k) an elephant body's men are its crew: of the missiles that strike a beast
            // and its riders only the share falling on the riders (presented area) puts men down; the
            // rest wound the beast, which fights on (Curtius 8.14.25-30: the drivers shot down, the
            // beasts covered with wounds; Arrian 5.17.3; Raphia, Pol. 5.86.6: of 102 beasts 5 died)
            if self.tun.eleph_crew_k > 0.0 && t.kind == Kind::Elephant && !is_gun {
                cas *= self.crew_share(tj, e.pos);
            }
            if !cas.is_finite() {
                cas = 0.0;
            }
            if crate::dbg_env("BSIM_DEBUG_FIRE").is_some() {
                eprintln!("fire {} -> {} w={} r={:.0} count={:.1} firing={:.1} shots={:.3} cas={:.4} form={} tm={:.3}", e.name, t.name, w.id, r, count, firing, shots, cas, tf.id, dbg_tm);
            }
            out.hits.push(Hit { target: tj as u32, src: i as u32, cas, supp, fear: w.fear, cause: if is_gun { Cause::Artillery } else { Cause::Fire }, aspect });
            if w.ammo > 0.0 {
                // (fire_ranks_k >= 2) a thrown weapon is the thrower's own: the firing ranks throw
                // their own javelins (two pila a man, Polybius 6.23.8-11), not the rear ranks' as well
                let thrown = w.class == DamageClass::Missile && !w.lob && w.range <= 60.0;
                let pool = if self.tun.fire_ranks_k >= 2.0 && thrown { firing.max(1.0) } else { count };
                out.ammo_use.push((k, shots / (pool * w.ammo).max(1e-3)));
            }
            out.reload_add.push((k, rof * self.dt / 60.0));
            out.smoke += shots * w.smoke;
            out.fired = true;
        }
        let _ = (cas_dummy(), wet);
        out
    }

    /// A weapon's effective range, the one range law for where troops open fire (tactics.rs
    /// effective_range) and where guns come to husband their rounds (art_husband_k): the range at
    /// which its hit chance has fallen to half its point-blank value (its p_hit table), the
    /// "effective range" of the period range tables (artillery.md: 6-pdr ~720 m, 9-pdr ~800 m, 3-pdr
    /// ~550 m against effective 550-825, 725-825, 400 m). A weapon whose data give a sourced
    /// `eff_range` (rifles: aimed fire opened at 200-300 yd, Haythornthwaite 1979; Hughes, Firepower
    /// p. 31) uses that: the men aimed, their range is not where the table's chance halves.
    pub fn half_hit_range(w: &crate::data::WeaponDef) -> f32 {
        if w.eff_range > 0.0 {
            return w.eff_range;
        }
        let t = &w.p_hit;
        if t.is_empty() {
            return w.range;
        }
        let half = 0.5 * t[0][1];
        for p in t.windows(2) {
            if p[1][1] <= half {
                let f = (p[0][1] - half) / (p[0][1] - p[1][1]).max(1e-6);
                return p[0][0] + f * (p[1][0] - p[0][0]);
            }
        }
        w.range
    }

    /// (prone_k) Foot under a `reverse_slope` doctrine lying down: standing still (holding), not in
    /// contact, steady or shaken, and no enemy foot or horse within 250 m -- only guns playing on
    /// them (Wellington's battalions at Waterloo stood up to meet the attack: Siborne 1844).
    pub fn lying_down(&self, j: usize) -> bool {
        let t = &self.els[j];
        if t.kind != Kind::Infantry || t.melee_any || !matches!(t.state, MState::Steady | MState::Shaken) {
            return false;
        }
        if !matches!(t.act, crate::world::Act::Idle | crate::world::Act::Firing) || t.vel.len() > 0.3 {
            return false;
        }
        if self.cmds[t.cmd].doctrine.reverse_slope != Some(true) {
            return false;
        }
        match t.nearest_enemy {
            Some((k, d)) => {
                let o = &self.els[k as usize];
                // nearest_enemy is the nearest of any kind; a gun at 400 m does not make them stand
                o.kind == Kind::Artillery || d > 250.0
            }
            None => true,
        }
    }

    /// Multiplier from the attacker type's `bonus_vs` table against the defender's tags.
    pub fn tag_bonus(&self, aut: usize, dut: usize, dstate: MState) -> f32 {
        let a = &self.reg.unit_types[aut];
        if a.bonus_vs.is_empty() {
            return 1.0;
        }
        let d = &self.reg.unit_types[dut];
        let mut m = 1.0;
        for tag in &d.tags {
            if let Some(b) = a.bonus_vs.get(tag) {
                m *= b;
            }
        }
        let kind_tag = match d.kind {
            Kind::Infantry => "infantry",
            Kind::Cavalry => "cavalry",
            Kind::Chariot => "chariot",
            Kind::Elephant => "elephant",
            Kind::Artillery | Kind::Engine => "artillery",
            Kind::Vehicle => "vehicle",
        };
        if !d.tags.iter().any(|t| t == kind_tag) {
            if let Some(b) = a.bonus_vs.get(kind_tag) {
                m *= b;
            }
        }
        if dstate.fleeing() {
            if let Some(b) = a.bonus_vs.get("broken") {
                m *= b;
            }
        }
        m
    }

    pub fn fire_phase(&mut self) {
        let n = self.els.len();
        let outs: Vec<FireOut> = {
            #[cfg(feature = "parallel")]
            {
                use rayon::prelude::*;
                let me = &*self;
                // (one thread: in order on this thread, as the pool would run it, without handing
                // every tick's job to the pool's worker and waiting on it)
                if rayon::current_num_threads() <= 1 {
                    (0..n).map(|i| me.compute_fire(i)).collect()
                } else {
                    (0..n).into_par_iter().map(|i| me.compute_fire(i)).collect()
                }
            }
            #[cfg(not(feature = "parallel"))]
            {
                (0..n).map(|i| self.compute_fire(i)).collect()
            }
        };
        for (i, o) in outs.into_iter().enumerate() {
            let e = &mut self.els[i];
            if o.fired {
                if e.idle_fire_s > 90.0 {
                    e.first_left = 60.0 / 2.0;
                }
                e.idle_fire_s = 0.0;
                e.first_left = (e.first_left - self.dt).max(0.0);
                for (k, a) in o.ammo_use {
                    e.ammo[k] = (e.ammo[k] - a).max(0.0);
                }
                for (k, rl) in o.reload_add {
                    e.reload[k] += rl;
                    if k == 0 && e.reload[k] >= 1.0 {
                        e.reload[k] -= 1.0;
                        e.volleys += 1;
                        e.fire_seq += 1;
                    } else if e.reload[k] >= 1.0 {
                        e.reload[k] -= 1.0;
                        if self.reg.unit_weapons[e.ut].len() > 1 && e.reload[0] < 0.01 {
                            e.volleys += 1;
                        }
                    }
                }
                let p = e.pos;
                self.env.add_smoke(p, o.smoke);
                self.els[i].fatigue += self.tun.f_fire * self.dt / 60.0;
            } else {
                e.idle_fire_s += self.dt;
                // (art_resupply_k) a battery shot out sends for the reserve: the waggons come up from
                // the park at the battery's own draught pace and are exchanged at the guns
                if self.tun.art_resupply_k > 0.0 && matches!(e.kind, Kind::Artillery | Kind::Engine) && e.supply_left > 0.0 && !e.state.fleeing() && !e.ammo.is_empty() && e.ammo.iter().all(|&a| a <= 0.0) {
                    if let Some(sp) = e.supply_at {
                        let pace = self.reg.unit_types[e.ut].walk.max(0.5);
                        let trip = e.pos.dist(sp) / pace + e.supply_handle_s;
                        e.refill_s += self.dt;
                        if e.refill_s >= trip {
                            let take = e.supply_left.min(1.0);
                            for a in e.ammo.iter_mut() {
                                *a = take * e.supply_quiver;
                            }
                            e.supply_left -= take;
                            e.refill_s = 0.0;
                        }
                    }
                }
                // (resupply) at the carts: take up one fresh load (Tuning::resupply)
                if self.tun.resupply > 0.0 && e.supply_left > 0.0 && !e.state.fleeing() && !e.melee_any && e.ammo.iter().all(|&a| a <= 0.0) {
                    if let Some(sp) = e.supply_at {
                        if e.pos.dist(sp) <= 25.0 {
                            e.refill_s += self.dt;
                            if e.refill_s >= e.supply_handle_s {
                                let take = e.supply_left.min(1.0);
                                for a in e.ammo.iter_mut() {
                                    *a = take * e.supply_quiver;
                                }
                                e.supply_left -= take;
                                e.refill_s = 0.0;
                                // re-form the order they shoot in before going forward again
                                if e.form != e.base_form && e.form_left <= 0.0 {
                                    e.form_target = e.base_form;
                                    e.form_left = -1.0;
                                }
                            }
                        }
                    }
                }
                let e = &mut self.els[i];
                if e.idle_fire_s > 90.0 {
                    e.first_left = 0.0;
                    e.fire_seq = 0;
                }
            }
            for h in o.hits {
                self.apply_hit(h);
            }
        }
    }

    /// Apply a hit: stochastic casualties, suppression, fear.
    pub fn apply_hit(&mut self, h: Hit) {
        let ti = h.target as usize;
        if !self.els[ti].active() {
            return;
        }
        let mut rng = self.rng(ti as u64 * 7919 + h.src as u64, h.cause as u64);
        let cas = rng.poisson(h.cas).min(self.els[ti].men);
        {
            let t = &mut self.els[ti];
            t.suppression = (t.suppression + h.supp).min(2.0);
            t.incoming_tick += h.cas.max(0.01);
        }
        if matches!(h.cause, Cause::Fire | Cause::Artillery) {
            self.fid.fire_tick.push((h.src, h.target));
        }
        if cas > 0.0 {
            // aimed rifle fire picks out officers ("aim for the epaulettes")
            let src = &self.els[h.src as usize];
            let marksmen = self.reg.unit_weapons[src.ut].iter().any(|&(wi, _)| self.reg.weapons[wi].marksman);
            self.officer_bias = if marksmen && h.cause == Cause::Fire { 4.0 } else { 1.0 };
            // (leader_risk_k) the weapon's penetration, for the leader's armour factor
            self.hit_pen = match h.cause {
                Cause::Melee | Cause::Impact => self.reg.unit_types[src.ut].melee_pen,
                Cause::Fire => self.reg.unit_weapons[src.ut].iter().map(|&(wi, _)| self.reg.weapons[wi].pen).fold(-1.0, f32::max),
                _ => -1.0,
            };
            self.casualties(ti, cas, h.cause, h.fear);
            self.officer_bias = 1.0;
            self.hit_pen = -1.0;
        }
    }

    /// Remove men from an element with killed/wounded/captured split and leader risk.
    pub fn casualties(&mut self, ti: usize, cas: f32, cause: Cause, fear: f32) {
        let before = self.els[ti].men;
        if before <= 0.0 {
            return;
        }
        // (eleph_crew_k) blows in a hand fight with an elephant body fall on beast and riders by
        // the area each shows face on; only those on the riders put men down (crew_share)
        let cas = if self.tun.eleph_crew_k > 0.0 && self.els[ti].kind == Kind::Elephant && matches!(cause, Cause::Melee | Cause::Impact) {
            let ahead = self.els[ti].pos + V2::from_bearing(self.els[ti].facing);
            cas * self.crew_share(ti, ahead)
        } else {
            cas
        };
        let cas = cas.min(before);
        let side = self.els[ti].side as usize;
        self.cas_cause[side][cause as usize] += cas;
        let (kill_frac, capture_frac) = match cause {
            Cause::Fire => (0.25, 0.0),
            Cause::Artillery => (0.35, 0.0),
            // stand-up fight between formed bodies: Ilerda, five hours, ~70 killed and ~600 wounded on
            // the side that held (Caesar BC 1.46, verified; classical_melee_passages.md) = 0.11. Most hits
            // were cuts on limbs and shield side (Vegetius 1.12); the killing came in the rout (Pursuit).
            // (melee_kill: Ilerda was a missile fight; see Tuning::melee_kill)
            Cause::Melee => (self.tun.melee_kill, 0.0),
            Cause::Impact => (0.3, 0.0),
            Cause::Pursuit => (0.45, self.tun.capture_frac * match self.era {
                crate::scenario::Era::Ancient => 0.4,
                crate::scenario::Era::Medieval => 0.6,
                _ => 1.0,
            }),
            Cause::Trample => (0.5, 0.0),
            // (press_k) the asphyxia hazard is a death hazard (Hopkins et al. 1993 death estimates,
            // armour_breathing_press.md 2a); none is taken prisoner out of the press
            Cause::Crush => (1.0, 0.0),
        };
        // (press_k) a man struck down in a packed press cannot be passed to the rear: he falls under
        // the feet of the men pressed over him and is smothered (Agincourt, the heaps of the fallen:
        // Gesta Henrici Quinti c.13, Monstrelet; Livy 22.51.6-8, men found at Cannae next day who had
        // suffocated). Of the wounded, the share that falls where the ranks are closed up dies:
        // kill = k + (1 - k) * packed, the press's own closed-up share of the rank slack.
        let kill_frac = if cause == Cause::Melee && self.tun.press_k > 0.0 {
            let p = self.els[ti].packed.clamp(0.0, 1.0);
            kill_frac + (1.0 - kill_frac) * p
        } else {
            kill_frac
        };
        let kill_frac = if self.kill_over >= 0.0 { self.kill_over } else { kill_frac };
        let cas_band = self.cas_band;
        if crate::dbg_env("BSIM_DEBUG_CAS").is_some() && cas > 0.0 {
            let e = &self.els[ti];
            eprintln!("cas\t{:.0}\t{}\t{}\t{:?}\t{:?}\t{:.2}\t{:.2}\t{}\t{:.2}\t{:.3}\t{:?}", self.t, e.side, e.name, cause, e.state, e.cohesion, e.packed, cas_band, cas, kill_frac, e.kind);
        }
        // (leader_risk_k) where the losses fell: men lost from the front (fighting) band and from
        // the rear, against each band's strength before the hit (an unbanded body is one crowd)
        let (mut lr_f, mut lr_r, mut lr_nf, mut lr_nr) = (cas, 0.0f32, before, 0.0f32);
        {
            let t = &mut self.els[ti];
            if t.band {
                // depth bands: a face-to-face fight strikes the front ranks (their places are then
                // filled from the rear, band_reconcile); an attack from behind the rear; missiles
                // and flank attacks fall across the depth
                let tot = t.front_men + t.rear_men;
                if tot > 0.0 {
                    let rear_share = match (cas_band, cause) {
                        (1, _) => 0.0,
                        (2, _) => 1.0,
                        (3, _) => t.rear_men / tot,
                        (_, Cause::Melee | Cause::Impact) => 0.0,
                        _ => t.rear_men / tot,
                    };
                    let from_r = (cas * rear_share).min(t.rear_men);
                    let from_f = (cas - from_r).min(t.front_men);
                    let from_r = (cas - from_f).min(t.rear_men);
                    (lr_f, lr_r, lr_nf, lr_nr) = (from_f, from_r, t.front_men, t.rear_men);
                    t.front_men -= from_f;
                    t.rear_men -= from_r;
                }
            }
            t.men -= cas;
            let cap = cas * capture_frac;
            t.captured += cap;
            t.killed += (cas - cap) * kill_frac;
            t.wounded += (cas - cap) * (1.0 - kill_frac);
            t.cas_tick += cas;
            t.fear_tick += cas * fear;
            // officers stand in front, are conspicuous and lead charges: they fall disproportionately
            let exposure = match cause {
                Cause::Fire => 1.6,
                Cause::Melee | Cause::Impact => 2.0,
                _ => 1.0,
            } * self.officer_bias;
            // comrades help the wounded to the rear (and some use it as an excuse to leave):
            // common among militia and raw troops, rare where officers and file closers hold the ranks
            if t.kind == Kind::Infantry && !t.state.fleeing() && matches!(cause, Cause::Fire | Cause::Artillery) {
                let wounded = (cas - cap) * (1.0 - kill_frac);
                let k = (0.6 * (1.0 - t.discipline) * (1.15 - 0.5 * t.officers)).clamp(0.0, 0.8);
                let leave = (wounded * k).min(t.men);
                t.men -= leave;
                t.absent += leave;
            }
            let lost = (cas / before * exposure).min(1.0);
            t.officers = (t.officers * (1.0 - lost)).max(0.0);
            t.discipline = t.disc0 * (0.5 + 0.5 * t.officers);
        }
        // leader risk: leaders standing with this element
        let pos = self.els[ti].pos;
        let rad = self.els[ti].obb().radius() + 25.0;
        let mut c = Some(self.els[ti].cmd);
        let frac = cas / before;
        // Walk the hit body's chain of command as before. At each post, also
        // check leaders sent there from another branch of the same army.
        // Advance before the risk roll so a horse loss only skips this leader.
        let mut slot = 0;
        while let Some(post) = c {
            let visitors = &self.visiting_leaders[post];
            let ci = if slot == 0 { post } else { visitors[slot - 1] };
            if slot == visitors.len() {
                c = self.cmds[post].parent;
                slot = 0;
            } else {
                slot += 1;
            }
            // A visitor posted to a superior may be standing with his own
            // men, in which case he already took his roll lower in the tree.
            if ci != post && self.cmds[ci].all_elements.contains(&ti) {
                continue;
            }
            if let Some(l) = &self.cmds[ci].leader {
                let new_model = self.tun.leader_risk_k > 0.0;
                // (only asked of a leader still on the field)
                let near = if !(l.alive && !l.fled) {
                    false
                } else if new_model {
                    // he shares the danger of the one body he stands with, if any (none he is
                    // surely more than 10 m from)
                    !self.obb_of(ti).surely_clear_of(l.pos, 0.5, 0.5, 10.0) && self.leader_with(l.pos, self.els[ti].side) == Some(ti)
                } else {
                    l.pos.dist(pos) < rad && (self.tun.leader_one_el <= 0.0 || self.leader_body(l.pos, self.els[ti].side) == Some(ti))
                };
                if l.alive && !l.fled && near {
                    // leaders lead the charge and fight in the front rank (melee exposure), but against
                    // missiles they are one target among many, usually the best-armoured man present
                    let by_cause: f32 = match cause {
                        // front rank, but armoured and shielded by a bodyguard
                        Cause::Melee | Cause::Impact => 1.5,
                        Cause::Artillery => 1.5,
                        Cause::Fire => if matches!(self.era, crate::scenario::Era::Ancient | crate::scenario::Era::Medieval) { 0.5 } else { 1.0 },
                        _ => 1.0,
                    };
                    let exposure = if l.spec.leads_from_front { by_cause } else { 0.4 * by_cause.min(1.5) } * self.tun.leader_exposure;
                    let mut p_unshielded = 0.0f32;
                    let p = if new_model {
                        // the hazard of his post in the body: blows in a face-to-face fight fall on the
                        // fighting ranks, so a leader in the front rank takes the front band's loss rate
                        // and one directing from behind it the rear band's; missiles, pursuit, trampling
                        // and attacks from several sides fall across the depth (the band split above)
                        let h = match cause {
                            Cause::Melee | Cause::Impact if lr_nr > 0.0 => {
                                if l.spec.leads_from_front { lr_f / lr_nf.max(1.0) } else { lr_r / lr_nr }
                            }
                            _ => frac,
                        };
                        // his armour: the blow or missile that would wound a man of this body is
                        // defeated by the leader's own armour with the engine's own penetration law
                        // (defeat_prob, the same that scales the body's losses). A commander wore the
                        // best harness his army had (Plut. Alex. 32: Alexander's iron helmet and
                        // double linen corselet; the men-at-arms' plate of Henry V and his lords at
                        // Agincourt), so his protection is the best of the unit types he commands.
                        // Factor = defeat_prob(pen, his) / defeat_prob(pen, theirs) <= 1.
                        // (lead_harness_k) the hand-to-hand paths apply their losses without a hit's
                        // penetration (hit_pen -1, set only for apply_hit): the blows are those of the
                        // formed enemies in contact with the body, the hardest-hitting of them
                        let armour = self.leader_armour(ci, ti, cause);
                        // his mount: a commander rides unless he fights on foot in the front rank of a
                        // foot body; a rider among foot stands above their ranks and their shields and is
                        // the target of a mounted man (the formation target size of a cavalry line, 1.0
                        // in the formation data, against the foot body's), e.g. 1/0.85 against a shield
                        // wall. Only for missiles: in a melee or a pursuit the blows reach him where his
                        // men are.
                        let foot_body = !self.reg.formations[self.els[ti].form].mounted;
                        let riding = foot_body && !l.spec.leads_from_front;
                        let mount = if riding && cause == Cause::Fire { 1.0 / self.reg.formations[self.els[ti].form].target_mult.max(0.25) } else { 1.0 };
                        // (chief_shield_k) a commander-in-chief inside his household: only the share s of
                        // the blows that would reach a front-rank man reach him. s comes from one law on
                        // both sides, s = ln(1 - P_cinc) / ln(1 - P_file): the share of commanders-in-chief
                        // killed against the death chance of a front-rank file of the same side, at the
                        // officer ratio (derivation: Tuning). A winner's household holds the press round
                        // him (s_hold, from winners); one being overwhelmed lets more through, up to the
                        // losers' share (s_over). How far it is overwhelmed is read from the body he is
                        // with, not from the battle: its morale between the shaken and wavering
                        // thresholds, and the share of the shove it is losing beyond an even press; in
                        // flight, wholly.
                        let shield = if self.tun.chief_shield_k > 0.0 && self.sides[self.cmds[ci].side as usize].root_cmd.and_then(|r| self.chief_of(r)) == Some(ci) {
                            let k = self.tun.leader_risk_k;
                            let law = |p_c: f32, dead: f32| -> f32 {
                                let p_f = 1.0 - (1.0f32 - (dead * 4.0).min(0.95)).dpowf(k);
                                ((1.0 - p_c).dln() / (1.0 - p_f).dln()).clamp(0.0, 1.0)
                            };
                            // winners: 4 of 58 C-in-Cs killed, ~5% of the men dead; losers: 24 of 58, ~14%
                            // (leader_risk.md section 3; Krentz, GRBS 26, 1985)
                            let (s_hold, s_over) = (law(4.0 / 58.0, 0.05), law(24.0 / 58.0, 0.14));
                            let b = &self.els[ti];
                            let o_m = ((self.tun.th_shaken - b.morale) / (self.tun.th_shaken - self.tun.th_waver).max(1e-3)).clamp(0.0, 1.0);
                            let tot = b.press_recv_prev + b.press_out_prev;
                            let o_p = if tot > 1e-6 { (2.0 * b.press_recv_prev / tot - 1.0).clamp(0.0, 1.0) } else { 0.0 };
                            let o = if b.state.fleeing() || matches!(b.state, MState::Wavering) { 1.0 } else { o_m.max(o_p) };
                            s_hold + (s_over - s_hold) * o
                        } else {
                            1.0
                        };
                        p_unshielded = (h * armour * mount * self.tun.leader_risk_k).min(0.5);
                        (h * armour * mount * self.tun.leader_risk_k * shield).min(0.5)
                    } else {
                        (frac * exposure).min(0.5)
                    };
                    let mut rng = self.rng(0x1EAD0 ^ ci as u64, ti as u64);
                    if crate::dbg_env("BSIM_DEBUG_LEADER").map(|n| n == l.spec.name).unwrap_or(false) {
                        eprintln!("leader_risk t={:.0} {} with {} cause={:?} cas={:.2} frac={:.4} p={:.4} st={:?} flank={}", self.t, l.spec.name, self.els[ti].name, cause, cas, frac, p, self.els[ti].state, self.els[ti].threat_flank);
                    }
                    let u = rng.f32();
                    // (chief_post_k) a blow his household and horse took for him: a mounted commander's
                    // horse is killed under him (the blows that would have reached him unshielded), and
                    // his army, seeing him go down, may believe him dead (chief_rumour_k)
                    let horse_down = u >= p && u < p_unshielded && self.tun.chief_post_k > 0.0 && l.spec.mounted && self.tun.chief_shield_k > 0.0 && new_model
                        && self.sides[self.cmds[ci].side as usize].root_cmd.and_then(|r| self.chief_of(r)) == Some(ci);
                    if horse_down {
                        let name = l.spec.name.clone();
                        let sd = self.cmds[ci].side as usize;
                        self.event("horse_killed", sd as i32, ci as i32, ti as i32, format!("{name}'s horse is killed under him"));
                        if self.tun.chief_rumour_k > 0.0 && !self.sides[sd].chief_rumour {
                            self.sides[sd].chief_rumour = true;
                            self.event("chief_rumour", sd as i32, ci as i32, ti as i32, format!("{name} is believed dead"));
                            self.leader_lost_shock(ci, 0.3);
                        }
                        continue;
                    }
                    if u < p {
                        // (leader_kill_k) killed or wounded as his men are by the same cause: the
                        // officers' split follows the men's (British Peninsula officers 15% of hits
                        // killed outright vs 17% for the men, Dumas & Vedel-Petersen 1923). A second
                        // wound puts him out of action (carried off, as Cleombrotus was, Xen. Hell.
                        // 6.4.13; Paullus, wounded by a sling bullet, fell later, Livy 22.49).
                        // 0 = old flat 0.55.
                        let killed = if self.tun.leader_kill_k > 0.0 {
                            l.wounded || rng.chance(kill_frac)
                        } else {
                            rng.chance(0.55)
                        };
                        let name = l.spec.name.clone();
                        // The chief may command a wing, and a separate root may have its own leader.
                        let sd = self.cmds[ci].side as usize;
                        let chief = self.sides[sd].root_cmd.and_then(|r| self.chief_of(r)) == Some(ci);
                        let side = sd as i32;
                        if killed {
                            let lm = self.cmds[ci].leader.as_mut().unwrap();
                            lm.alive = false;
                            lm.killed_t = Some(self.t);
                            self.event("leader_killed", side, ci as i32, ti as i32, format!("{name} is killed!"));
                            let shock = if chief { 0.3 } else { 0.15 };
                            self.leader_lost_shock(ci, shock);
                        } else if !self.cmds[ci].leader.as_ref().unwrap().wounded {
                            self.cmds[ci].leader.as_mut().unwrap().wounded = true;
                            self.cmds[ci].leader.as_mut().unwrap().wounded_t = Some(self.t);
                            self.event("leader_wounded", side, ci as i32, ti as i32, format!("{name} is wounded"));
                            // (chief_rumour_k) the commander-in-chief seen to go down is believed dead
                            if self.tun.chief_rumour_k > 0.0 && chief && !self.sides[sd].chief_rumour {
                                self.sides[sd].chief_rumour = true;
                                self.event("chief_rumour", side, ci as i32, ti as i32, format!("{name} is believed dead"));
                                self.leader_lost_shock(ci, 0.3);
                            } else {
                                self.leader_lost_shock(ci, 0.05);
                            }
                            self.cmds[ci].leaderless_until = self.t;
                        }
                    }
                }
            }
        }
        if self.els[ti].men < 1.0 {
            let t = &mut self.els[ti];
            t.dispersed += t.men.max(0.0);
            t.men = 0.0;
            t.state = MState::Gone;
            let name = t.name.clone();
            let (s, cm) = (t.side as i32, t.cmd as i32);
            self.event("destroyed", s, cm, ti as i32, format!("{name} destroyed"));
        }
    }

    /// (leader_one_el) The friendly body a leader at `p` stands with: the active body of `side`
    /// whose footprint is nearest him.
    pub fn leader_body(&self, p: V2, side: u8) -> Option<usize> {
        let me = crate::geom::Obb::new(p, 0.0, 0.5, 0.5);
        let mut best: Option<(f32, usize)> = None;
        self.grid.query(p, 120.0, |j| {
            let j = j as usize;
            let o = &self.els[j];
            if o.side != side || !o.active() {
                return;
            }
            let g = me.gap(&self.obb_of(j));
            if best.map(|b| g < b.0).unwrap_or(true) {
                best = Some((g, j));
            }
        });
        best.map(|b| b.1)
    }

    /// (leader_risk_k) The friendly body a leader at `p` is physically with: the nearest active body
    /// of `side` whose footprint he is within 10 m of (in its ranks, at its head or just behind
    /// it). None when he is farther from every body: a post behind the line.
    pub fn leader_with(&self, p: V2, side: u8) -> Option<usize> {
        let me = crate::geom::Obb::new(p, 0.0, 0.5, 0.5);
        let mut best: Option<(f32, usize)> = None;
        self.grid.query(p, 120.0, |j| {
            let j = j as usize;
            let o = &self.els[j];
            if o.side != side || !o.active() {
                return;
            }
            if me.surely_clear_of(o.pos, o.width, o.depth, 10.0) {
                return;
            }
            let g = me.gap(&self.obb_of(j));
            if g <= 10.0 && best.map(|b| g < b.0).unwrap_or(true) {
                best = Some((g, j));
            }
        });
        best.map(|b| b.1)
    }

    /// Steadiness of a target facing a charge, 0..1.
    pub fn steadiness(&self, ti: usize) -> f32 {
        let t = &self.els[ti];
        let sf = match t.state {
            MState::Steady => 1.0,
            MState::Shaken => 0.75,
            MState::Wavering => 0.45,
            MState::Rallying => 0.3,
            _ => 0.0,
        };
        let forming = if t.form_left > 0.0 { 0.45 } else { 1.0 };
        let fb = self.reg.formations[t.form].morale_bonus;
        // the charge is met by the front ranks: their morale and fatigue (depth bands)
        (t.morale_front() * (0.4 + 0.6 * t.cohesion) * sf * forming * (1.0 - 0.3 * t.fatigue_front()) * (0.6 + 0.4 * t.quality) + fb * 0.1 + 0.1 * t.experience).clamp(0.0, 1.0)
    }

    /// (unwilling_k) Body `i`'s will to close with body `t`, 1 + unwilling_k * min(motivation, 0)
    /// in [0, 1] while `t` stands Steady, else 1: men who do not want the fight do not press an
    /// attack home on an enemy that stands firm, and join in once it is shaken (Hdt. 9.67, 7.233;
    /// see Tuning::unwilling_k).
    /// (last_stand_k) Body `i`'s men have resolved to die where they stand: no rout, no surrender.
    pub fn last_stand(&self, i: usize) -> bool {
        self.tun.last_stand_k > 0.0 && self.cmds[self.els[i].cmd].doctrine.last_stand == Some(true)
    }

    pub fn will_to_close(&self, i: usize, t: usize) -> f32 {
        if self.els[t].state != MState::Steady {
            return 1.0;
        }
        // (driven_k) the lash takes them in (Hdt. 7.223.3, 7.103.4)
        if self.tun.driven_k > 0.0 && self.cmds[self.els[i].cmd].doctrine.driven == Some(true) {
            return 1.0;
        }
        (1.0 + self.tun.unwilling_k * self.els[i].motivation.min(0.0)).clamp(0.0, 1.0)
    }

    /// Aspect from which body `a` strikes body `t`, allowing for the line: a "flank" that rests on an
    /// adjacent friendly body (within 30 m, on that side) which is at least as close to the attacker
    /// is the junction of two fronts, not a naked flank. Used by contact and charge resolution alike.
    /// Which way attacker `a` comes at body `t` off its front: 0 left flank, 1 right flank, 2 rear.
    pub fn threat_dir(&self, t: usize, a: usize, asp: Aspect) -> usize {
        if asp == Aspect::Rear {
            2
        } else if (self.els[a].pos - self.els[t].pos).dot(self.obbs[t].right) < 0.0 {
            0
        } else {
            1
        }
    }

    /// Whether body `t` has re-faced enough cells to meet attacker `a` (coming at aspect `asp`)
    /// face on: the end segments wheeled to that flank cover its frontage, or the rear ranks have
    /// faced about (second front; subunits.md phase 2).
    pub fn turned_covers(&self, t: usize, a: usize, asp: Aspect) -> bool {
        let e = &self.els[t];
        if e.turned == [0.0; 2] && e.turned_rear == 0.0 {
            return false;
        }
        match self.threat_dir(t, a, asp) {
            2 => e.turned_rear >= 0.99,
            k => e.turned[k] >= Self::segs_to_face(e.width, self.els[a].width) - 0.01,
        }
    }

    pub fn segs_to_face(width: f32, enemy_w: f32) -> f32 {
        let segw = (width / NSEG as f32).max(1.0);
        (enemy_w / segw).ceil().clamp(1.0, NSEG as f32)
    }

    pub fn line_aspect(&self, t: usize, a: usize) -> Aspect {
        let tf = &self.reg.formations[self.els[t].form];
        let t_obb = self.obb_of(t);
        let a_obb = self.obb_of(a);
        let asp = if tf.all_round { Aspect::Front } else { aspect_obb(&t_obb, &a_obb) };
        if asp != Aspect::Front && self.turned_covers(t, a, asp) {
            return Aspect::Front;
        }
        if asp != Aspect::Flank {
            return asp;
        }
        let gap_ta = t_obb.gap(&a_obb);
        let side_sign = (self.els[a].pos - self.els[t].pos).dot(t_obb.right).signum();
        let (side, pos) = (self.els[t].side, self.els[t].pos);
        let covered = self.grid.query_any(pos, 120.0, |k| {
            let k = k as usize;
            if k == t {
                return false;
            }
            let f = &self.els[k];
            if f.side == side && f.active() && !f.state.fleeing() && !t_obb.surely_clear_of(f.pos, f.width, f.depth, 30.0) {
                let fo = self.obb_of(k);
                fo.gap(&t_obb) < 30.0 && (f.pos - pos).dot(t_obb.right).signum() == side_sign && fo.gap(&a_obb) < gap_ta + 5.0
            } else {
                false
            }
        });
        if covered { Aspect::Front } else { Aspect::Flank }
    }

    /// Failed charges by horse `i` at body `ti` still remembered: one is forgiven per 30 min
    /// (horse recovery at the walk 30-60 min, docs/research/cavalry_charges.md table).
    pub fn charge_fails(&self, i: usize, ti: usize) -> f32 {
        let e = &self.els[i];
        if e.fail_tgt != ti as u32 {
            return 0.0;
        }
        (e.fails - (self.t - e.fail_t) / 1800.0).max(0.0)
    }

    /// A charge by `i` refused at, or thrown back by, body `ti` (hedge resistance `resist`,
    /// steadiness `s`): remember it (refuse_mem / refuse_max) and pay for it (refuse_cost).
    pub fn note_failed_charge(&mut self, i: usize, ti: usize, resist: f32, s: f32) {
        let tn = &self.tun;
        if tn.refuse_mem <= 0.0 && tn.refuse_cost <= 0.0 && tn.refuse_max <= 0.0 {
            return;
        }
        // only a hedge of points (HEDGE_RESIST: pikes, spears, bayonets in square, stakes) costs
        // and is remembered; horses turned from a looser body or from elephants (riders not
        // demoralised: cav_shun_eleph note) are not
        if resist < HEDGE_RESIST || self.els[ti].kind == Kind::Elephant {
            return;
        }
        let prior = self.charge_fails(i, ti);
        let k = tn.refuse_cost;
        // (cav_strike) the men lost at the hedge are the strike bout's casualties, not counted again
        let strike = tn.cav_strike > 0.0;
        if k > 0.0 {
            // men and horses lost on the points while the squadron swirls at the hedge
            let af = &self.reg.formations[self.els[i].form];
            let files = (self.els[i].width.min(self.els[ti].width) / af.file_w).max(1.0);
            let mut rng = self.rng(i as u64, 0x5EF05E + (self.t as u64));
            let cas = if strike { 0.0 } else { rng.poisson(k * 0.02 * files * resist.clamp(0.0, 1.0) * s) };
            let e = &mut self.els[i];
            e.blown = (e.blown + 0.25 * k).min(1.0);
            e.fatigue = (e.fatigue + 0.1 * k).min(1.0);
            e.morale -= 0.03 * k * prior;
            self.casualties(i, cas, Cause::Impact, 1.0);
        }
        let t = self.t;
        let e = &mut self.els[i];
        e.fails = prior + 1.0;
        e.fail_tgt = ti as u32;
        e.fail_s = s;
        e.fail_t = t;
    }

    /// (cav_strike) Riders whose horses would not crash into foot body `t` (struck on its face
    /// `asp`) come up to it and fight from the saddle for `secs` seconds: the ordinary melee rate
    /// both ways over the overlap of the two fronts (melee_power x casualty_mult, as melee_pair),
    /// with no impact, no shove and no break-before-contact.
    fn strike_bout(&mut self, c: usize, t: usize, asp: Aspect, secs: f32, rng: &mut crate::rng::Rng) {
        if secs <= 0.0 {
            return;
        }
        let w = self.els[c].width.min(self.els[t].width).max(2.0);
        let hit_t = 1u8 << (asp as u8);
        let hit_c = 1u8 << (Aspect::Front as u8);
        let pc = self.melee_power(c, t, w, Aspect::Front, asp, hit_c);
        let pt = self.melee_power(t, c, w, asp, Aspect::Front, hit_t);
        let cas_t = pc.0 * self.casualty_mult(t, asp, hit_t) * secs / 60.0;
        let cas_c = pt.0 * self.casualty_mult(c, Aspect::Front, hit_c) * secs / 60.0;
        let (kt, kc) = (rng.poisson(cas_t), rng.poisson(cas_c));
        let fear_t = self.reg.unit_types[self.els[c].ut].terror;
        let fear_c = self.reg.unit_types[self.els[t].ut].terror;
        if crate::dbg_env("BSIM_DEBUG_CHARGE").is_some() {
            eprintln!("strike t={:.0} {} <-> {} w={:.0} secs={:.0} cas {:.2}/{:.2} -> {}/{}", self.t, self.els[c].name, self.els[t].name, w, secs, cas_t, cas_c, kt, kc);
        }
        self.casualties(t, kt, Cause::Melee, fear_t);
        self.casualties(c, kc, Cause::Melee, fear_c);
        self.els[c].engaged_t = self.t;
        self.els[t].engaged_t = self.t;
    }

    /// (wall_walk_k) Whether the riders of horse `i`, refused at foot body `t`, come on at a walk
    /// to fight it hand to hand: horse (not chariots, not against elephants) at formed foot,
    /// before firearms, whose weapons the foot's do not outreach by more than reach_gap_m (as
    /// held_off: a pike hedge holds riders off as it holds foot), with the way to it (`gap`) clear
    /// of other bodies (its own foot fighting before it: the riders cannot come up through them).
    fn walk_up_ok(&self, i: usize, t: usize, horse_vs_elephant: bool, gap: f32) -> bool {
        if self.tun.wall_walk_k <= 0.0 || horse_vs_elephant {
            return false;
        }
        let (e, o) = (&self.els[i], &self.els[t]);
        if e.kind != Kind::Cavalry || o.kind != Kind::Infantry || !matches!(self.era, crate::scenario::Era::Ancient | crate::scenario::Era::Medieval) {
            return false;
        }
        let (ue, uo) = (&self.reg.unit_types[e.ut], &self.reg.unit_types[o.ut]);
        if uo.reach - ue.reach > self.tun.reach_gap_m {
            return false;
        }
        let dir = (o.pos - e.pos).norm();
        self.collide_len(i, dir, gap.max(0.0) + 1.0) >= gap - 0.5
    }

    /// (refuse_max) Whether horse `i` should not be thrown at body `j` again: it has failed
    /// against it often enough and the hedge stands as it did (not shaken, not engaged).
    pub fn hedge_holds(&self, i: usize, j: usize) -> bool {
        if self.tun.refuse_max <= 0.0 || !matches!(self.els[i].kind, Kind::Cavalry | Kind::Chariot) {
            return false;
        }
        let aggr = self.cmds[self.els[i].cmd].leader.as_ref().map(|l| l.spec.aggression).unwrap_or(0.5);
        let n_max = (self.tun.refuse_max * (0.5 + aggr)).round().max(1.0);
        if self.charge_fails(i, j) < n_max {
            return false;
        }
        let o = &self.els[j];
        if self.reg.formations[o.form].cav_resist < HEDGE_RESIST {
            return false;
        }
        // the hedge is shaken, or other troops are at it: the horse comes on again (Falkirk)
        !(o.state != MState::Steady || o.melee_any || o.form_left > 0.0 || self.steadiness(j) < self.els[i].fail_s - 0.15)
    }

    /// A short recoil must first clear the opponent. A wing can approach
    /// across its army's retreat bearing, or even from behind the enemy.
    /// Turning a wide front onto that bearing can itself start a fight.
    fn recoil_direction(&self, i: usize, opponent: usize) -> V2 {
        let army = self.sides[self.els[i].side as usize].retreat;
        let (me, other) = (self.obb_of(i), self.obb_of(opponent));
        let (gap, away) = me.gap_axis(&other);
        let turned = Obb { fwd: army, right: army.perp(), ..me };
        if army.dot(away) > 0.0 && turned.gap(&other) >= gap.min(2.5) {
            return army;
        }
        // About-facing preserves the footprint. Prefer it when backing
        // straight out opens the contact, even on an oblique approach.
        if -me.fwd.dot(away) > me.right.dot(away).abs() {
            -me.fwd
        } else {
            away
        }
    }

    /// Keep the short withdrawal on reachable ground. Leave room for the
    /// movement probe (half the depth plus 3 m) so it can reach the halt
    /// and start re-forming instead of sliding along a bank or map edge.
    fn recoil_goal(&self, i: usize, direction: V2) -> V2 {
        let e = &self.els[i];
        let t = &self.terrain;
        let look = e.depth * 0.5 + 3.0;
        let probe = e.pos + direction * (300.0 + look);
        let mut limit = 1.0;
        let exiting = self.tun.map_edge_k > 0.0 && self.tun.retreat_off_k > 0.0 && self.sides[e.side as usize].broken;
        if !exiting && !t.in_bounds(probe) {
            let map = Obb::new(V2::new(t.width, t.height) * 0.5, 0.0, t.width, t.height);
            limit = map.clip_segment(e.pos, probe).map_or(0.0, |(_, end)| end);
        }
        // A narrow obstacle can split the leg even if its endpoint is clear.
        for (x, y) in t.traverse(e.pos, probe).into_iter().skip(1) {
            let p = t.center_of(x, y);
            if t.in_bounds(p) && t.move_cost(p, e.kind, false, true, self.env.wet) >= 99.0 {
                if let Some((entry, _)) = Obb::new(p, 0.0, t.cell, t.cell).clip_segment(e.pos, probe) {
                    limit = limit.min(entry);
                    break;
                }
            }
        }
        let length = if limit < 1.0 { ((300.0 + look) * limit - look).max(0.0) } else { 300.0 };
        e.pos + direction * length
    }

    /// The attack's route belongs to the standing order. After milling
    /// ends, Withdraw follows the first queued turn before the local goal.
    /// Give the recoil its own path until the unit re-forms and rejoins.
    fn start_mounted_recoil(&mut self, i: usize, opponent: usize, mill: f32) -> V2 {
        let direction = self.recoil_direction(i, opponent);
        let goal = self.recoil_goal(i, direction);
        let e = &mut self.els[i];
        e.walk_up = 0.0;
        e.charge = None;
        e.act = Act::Milling;
        e.mill_left = mill;
        e.goal = goal;
        e.mode = Mode::Withdraw;
        e.recoil = true;
        e.recoil_t = 0.0;
        e.clear_waypoints();
        e.route.clear();
        e.route_for = crate::path::UNPLANNED;
        e.route_t = 0.0;
        direction
    }

    /// Charge resolution: the moment of truth ~25 m out, then impact.
    pub fn resolve_charges(&mut self) {
        let n = self.els.len();
        for i in 0..n {
            let Some(ti) = self.els[i].charge else {
                self.els[i].walk_up = 0.0;
                continue;
            };
            let ti = ti as usize;
            if !self.els[i].fighting() || !self.els[ti].active() {
                self.els[i].charge = None;
                continue;
            }
            if !matches!(self.els[i].act, Act::Charging | Act::Pursuing) {
                continue;
            }
            let gap = self.els[i].obb().gap(&self.els[ti].obb());
            // (wall_walk_k) riders that have not reached the wall in the time the squadron would have
            // swirled at it (the refusal's 30-90 s) fall back as from the refusal
            if self.els[i].walk_up > 0.0 && gap >= 2.0 {
                self.els[i].walk_up -= self.dt;
                if self.els[i].walk_up <= 0.0 {
                    self.start_mounted_recoil(i, ti, 40.0);
                    let resist = self.reg.formations[self.els[ti].form].cav_resist;
                    let s = self.steadiness(ti);
                    self.note_failed_charge(i, ti, resist, s);
                    continue;
                }
            }
            let a_kind = self.els[i].kind;
            let mounted = matches!(a_kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
            let t_fleeing = self.els[ti].state.fleeing();
            if !self.els[i].charge_decided && gap < 25.0 && !t_fleeing {
                self.els[i].charge_decided = true;
                let s = self.steadiness(ti);
                let asp = self.line_aspect(ti, i);
                let tf = &self.reg.formations[self.els[ti].form];
                let mut resist = if self.els[ti].form_left > 0.0 {
                    let tgt = &self.reg.formations[self.els[ti].form_target];
                    tf.cav_resist.min(tgt.cav_resist) * 0.5
                } else {
                    tf.cav_resist
                };
                if matches!(self.els[ti].kind, Kind::Cavalry | Kind::Chariot) {
                    resist = 0.0;
                }
                if self.terrain.def_at(self.els[ti].pos).blocks_cav && a_kind != Kind::Elephant {
                    resist = 1.0;
                }
                let aspf = match asp {
                    Aspect::Front => 1.0,
                    Aspect::Flank => 0.3,
                    Aspect::Rear => 0.1,
                };
                let aut = &self.reg.unit_types[self.els[i].ut];
                let shock = aut.shock.max(0.2);
                let terror = aut.terror;
                let aq = self.els[i].quality;
                let mut rng = self.rng(i as u64, 0xC4A6 + ti as u64);
                // horses facing elephants (untrained) refuse
                let horse_vs_elephant = a_kind == Kind::Cavalry && self.els[ti].kind == Kind::Elephant;
                if mounted {
                    let mut p_ref = self.tun.refuse_k * resist * smoothstep(0.3, 0.85, s) * aspf * (1.0 - 0.35 * aq);
                    if a_kind == Kind::Elephant {
                        p_ref *= 0.5;
                    }
                    if horse_vs_elephant {
                        p_ref = p_ref.max(0.75);
                    }
                    // A volley staggers the body receiving it. The defender's
                    // first-volley timer can outlast a shot at another target.
                    let under_fire = if self.tun.refuse_fire_fix > 0.0 {
                        self.els[i].incoming_tick > 0.0
                    } else {
                        self.els[ti].first_left > 0.0 || self.els[ti].incoming_tick > 0.0
                    };
                    if under_fire {
                        p_ref += 0.05;
                    }
                    // (refuse_mem) horses already turned from this hedge refuse it more readily
                    if self.tun.refuse_mem > 0.0 && resist >= HEDGE_RESIST {
                        let n = self.charge_fails(i, ti);
                        p_ref = 1.0 - (1.0 - p_ref.min(1.0)) * (1.0 - self.tun.refuse_mem.min(1.0)).dpowf(n);
                    }
                    // (unwilling_k) the share of the riders without the will to close turns off
                    let will = self.will_to_close(i, ti);
                    if will < 1.0 {
                        p_ref = 1.0 - (1.0 - p_ref.clamp(0.0, 1.0)) * will;
                    }
                    if rng.chance(p_ref.min(0.97)) {
                        let mill = rng.range(30.0, 90.0);
                        // (wall_walk_k) the riders come on at a walk and fight at the wall
                        if self.walk_up_ok(i, ti, horse_vs_elephant, gap) {
                            let e = &mut self.els[i];
                            e.walk_up = mill;
                            e.coh_acc[6] += e.cohesion.min(0.12);
                            e.cohesion = (e.cohesion - 0.12).max(0.0);
                            e.morale -= 0.04;
                            let (an, tn) = (e.name.clone(), self.els[ti].name.clone());
                            let fname = self.reg.formations[self.els[ti].form].id.clone();
                            self.event("charge_refused", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{an}'s horses refuse to crash into {tn} ({fname}); the riders come on at a walk to fight at the wall"));
                            continue;
                        }
                        // (cav_strike) the riders come up to the hedge and exchange blows while the
                        // horses swirl at it, then wheel off (see Tuning::cav_strike)
                        if self.tun.cav_strike > 0.0 && a_kind == Kind::Cavalry && self.els[ti].kind == Kind::Infantry && !horse_vs_elephant {
                            self.strike_bout(i, ti, asp, mill * self.tun.cav_strike.min(1.0), &mut rng);
                            if !self.els[i].active() {
                                continue;
                            }
                        }
                        self.start_mounted_recoil(i, ti, mill);
                        let e = &mut self.els[i];
                        e.coh_acc[6] += e.cohesion.min(0.12);
                        e.cohesion = (e.cohesion - 0.12).max(0.0);
                        e.morale -= 0.04;
                        let (an, tn) = (e.name.clone(), self.els[ti].name.clone());
                        let fname = self.reg.formations[self.els[ti].form].id.clone();
                        self.note_failed_charge(i, ti, resist, s);
                        self.event("charge_refused", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{an}'s horses refuse to close with {tn} ({fname}); they swirl around and fall back"));
                        continue;
                    }
                }
                // a body already locked in melee is not "receiving a charge": a fresh enemy adds weight
                // and disorder to the fight it is in, but does not break a steady unit on its own
                // before reaching it (Agincourt, Cannae; docs/research/params/charge_nerve.md R7)
                // ... nor is one standing a few yards off in a lull between bouts (the test would
                // otherwise be re-run after every step-back)
                let locked = self.els[ti].melee_any || self.els[ti].lull_left > 0.0;
                if locked {
                } else if mounted {
                    // cavalry that did not refuse: will the target break before the horses arrive?
                    let asp_m = match asp {
                        Aspect::Front => 0.5,
                        Aspect::Flank => 1.3,
                        Aspect::Rear => 1.8,
                    };
                    let resist_eff = resist * smoothstep(0.2, 0.8, s);
                    let mut p_break = self.tun.break_before_k * shock * terror * asp_m * (1.15 - s).max(0.0).powi(2) * (1.0 - 0.9 * resist_eff).dpowf(1.5) * self.els[i].cohesion.max(0.2);
                    if self.tun.cav_era_k != 1.0 && asp == Aspect::Front && self.els[ti].kind == Kind::Infantry && matches!(self.era, crate::scenario::Era::Ancient | crate::scenario::Era::Medieval) {
                        // (cav_era_k) heavy foot before firearms charged in front, as in the infantry
                        // test below; taken in flank or rear it is as helpless as any foot
                        let tu = &self.reg.unit_types[self.els[ti].ut];
                        if tu.protection.melee >= 0.4 || tu.protection.shield >= 0.15 {
                            p_break *= self.tun.cav_era_k;
                        }
                    }
                    let mut shied = false;
                    if self.els[ti].kind == Kind::Cavalry && a_kind == Kind::Elephant {
                        // (eleph_horse_k) horses that can outrun the beast draw off instead of breaking
                        if self.tun.eleph_horse_k > 0.0 && self.horse_shy(ti, i) {
                            shied = true;
                            p_break = 0.0;
                        } else {
                            p_break += 0.3;
                        }
                    }
                    if crate::dbg_env("BSIM_DEBUG_CHARGE").is_some() {
                        eprintln!("mcharge t={:.0} {} -> {} asp={:?} s={:.2} resist={:.2} coh={:.2} p_break={:.3}",
                            self.t, self.els[i].name, self.els[ti].name, asp, s, resist, self.els[i].cohesion, p_break);
                    }
                    // (jav_horse) javelin horse charged by horse it can outrun rides off before the
                    // charge, it is not broken by it: "neither inflicted nor suffered much ... attacking
                    // from all sides" (Polybius 3.116.5)
                    let outrun = !shied && self.tun.jav_horse > 0.0 && self.jav_horse_kind(ti) && self.els[ti].blown < 0.8
                        && self.reg.unit_types[self.els[ti].ut].run > self.reg.unit_types[self.els[i].ut].run;
                    if outrun {
                        let away = (self.els[ti].pos - self.els[i].pos).norm();
                        let goal = self.ha_evade_goal(ti).unwrap_or(self.els[ti].pos + away * 200.0);
                        let t = &mut self.els[ti];
                        t.evade_left = t.evade_left.max(30.0);
                        t.goal = goal;
                        t.act = Act::Evading;
                        t.charge = None;
                    } else if self.tun.evade_once_k > 0.0 {
                        // (evade_once_k) one roll, and none for javelin horse that has ridden off
                        if rng.chance(p_break.clamp(0.0, 0.95)) {
                            self.break_before(i, ti, true);
                        }
                    } else {
                        // old: a leftover debug roll (its print removed; the roll is kept so the
                        // default stays bit-identical), then a second roll made even after `outrun`
                        let _ = rng.chance(p_break.clamp(0.0, 0.95));
                    }
                    if self.tun.evade_once_k <= 0.0 && rng.chance(p_break.clamp(0.0, 0.95)) {
                        self.break_before(i, ti, true);
                    }
                } else {
                    // infantry charge: a contest of nerve (du Picq). Attacker resolve vs defender steadiness.
                    let sa = self.steadiness(i);
                    let asp_m = match asp {
                        Aspect::Front => 1.0,
                        Aspect::Flank => 1.6,
                        Aspect::Rear => 2.2,
                    };
                    // the charge daunts by its impetus (du Picq: the effect of a charge is moral):
                    // men wading in at a walk, spent, are no charge (Agincourt mud)
                    let ut_a = &self.reg.unit_types[self.els[i].ut];
                    let speed_f = (self.els[i].vel.len() / ut_a.run.max(0.5)).clamp(0.0, 1.0);
                    let impetus = (0.4 + 0.6 * speed_f) * (1.0 - 0.5 * self.els[i].fatigue.min(1.0));
                    let a = sa * (0.5 + 0.5 * shock) * terror * asp_m * self.els[i].cohesion.max(0.2) * impetus;
                    let fired = if self.els[ti].idle_fire_s < 30.0 { 1.0 } else { 0.0 };
                    let tdef = self.reg.formations[self.els[ti].form].melee_def.sqrt() * self.ground_melee_def(self.els[ti].pos) * self.behind_barrier(ti, i).1;
                    // a hedge of longer points faced frontally by a formed body daunts the attacker
                    // (Paullus at Pydna; Polybius 18.29-30: five sarissa points per legionary)
                    let reach_gap = self.reg.unit_types[self.els[ti].ut].reach - self.reg.unit_types[self.els[i].ut].reach;
                    // (cv_halt_k) horsemen's spears are no hedge: the riders' reach is used from a
                    // moving horse, and a halted line of horse presents no wall of points
                    let horse_t = self.tun.cv_halt_k > 0.0 && self.els[ti].kind == Kind::Cavalry;
                    let hedge = if asp == Aspect::Front && reach_gap > 0.0 && !horse_t { 1.0 + (reach_gap / 3.0).min(1.5) * self.els[ti].cohesion } else { 1.0 };
                    // (cv_halt_k) horse resists a charge by its own impetus: at the halt it cannot
                    // stand the foot's onset (Caesar BC 3.93; Plut. Pomp. 69, Caes. 45)
                    let t_imp = if horse_t {
                        let tw = (self.els[i].pos - self.els[ti].pos).norm();
                        let tv = self.els[ti].vel.dot(tw).max(0.0);
                        0.4 + 0.6 * (tv / self.reg.unit_types[self.els[ti].ut].run.max(0.5)).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let d = s * (0.8 + 0.4 * fired) * tdef * hedge * t_imp;
                    let r = a / (a + d).max(1e-3);
                    // (fudge removed 2026-12-09, fudge_inventory.md B: an unsourced era_k 0.35 cut this for
                    // pre-gunpowder heavy foot. That no volley kills at contact before firearms is already
                    // in `d` through `fired`; the size 0.35 had no source.)
                    let mut p_break = ((r - 0.45) * 2.0 * self.tun.break_before_k).clamp(0.0, 0.9);
                    // (nerve_state_k) du Picq: the charge is decided by the moral state of the men at the
                    // closing, the side that wavers first gives way. A steady body charged in front
                    // stands to receive it (close-order foot collided: Hanson; Livy 22.47; Hdt 6.113);
                    // one already shaken, or struck in flank or rear, breaks with the attacker's share
                    // r of the contest (charge_nerve.md 1, 3, 6). Replaces the unsourced knee 0.45,
                    // slope 2 and cap 0.9 (fudge_inventory.md B).
                    let nerve = self.tun.nerve_state_k > 0.0;
                    if nerve {
                        let steady_front = self.els[ti].state == MState::Steady && asp == Aspect::Front;
                        // (disorder_k) the steady front stands only with the men in their ranks
                        let out_of_order = if self.tun.disorder_k > 0.0 { (1.0 - self.els[ti].cohesion).clamp(0.0, 1.0) } else { 0.0 };
                        p_break = if steady_front { r * self.tun.break_before_k * out_of_order } else { r * self.tun.break_before_k };
                    }
                    // (ha_disengage) horse archers charged by foot ride off, they are not routed by it
                    if self.tun.ha_disengage > 0.0 && self.tun.ha_evade > 0.0 && self.horse_archer_kind(ti, false) {
                        p_break = 0.0;
                    }
                    // ... and the same holds for the attacker: armoured spearmen charging at the run
                    // came to grips (Hdt 6.112: the Athenians "charged the barbarians at a run" and
                    // fought hand to hand, 6.113). Faltering short to trade fire is the musket age's
                    // (du Picq); a body with no missiles has no fire to halt and open.
                    // (fudge removed: the same 0.35 cut the falter of such an attacker, attacker_era_k)
                    let p_falter = if nerve {
                        // (nerve_state_k) a steady attacker presses home; one already shaken halts short
                        // with the defender's share of the contest
                        if self.els[i].state == MState::Steady { 0.0 } else { 1.0 - r }
                    } else {
                        ((0.55 - r) * 2.0).clamp(0.0, 0.9)
                    };
                    // (unwilling_k) the share of the men without the will to close halts short: a
                    // charge not pressed home neither goes in nor breaks the enemy (Hdt. 9.67)
                    let will = self.will_to_close(i, ti);
                    // (standard_k) a standard thrown into the enemy's ranks commits the body: the men
                    // go in after it ("pressed forward to recapture the standard", Frontinus 2.8.2;
                    // "fought so furiously that they not only regained the standard", 2.8.1; the
                    // Paelignians at Pydna, Plut. Aem. 20.1-2, Livy 44.40.7, Frontinus 2.8.5)
                    let thrown = self.tun.standard_k > 0.0 && self.cmds[self.els[i].cmd].order.as_ref().and_then(|o| o.spec.standard_thrown) == Some(true);
                    let (will, p_falter) = if thrown { (1.0, 0.0) } else { (will, p_falter) };
                    let (p_break, p_falter) = if will < 1.0 { (p_break * will, 1.0 - (1.0 - p_falter) * will) } else { (p_break, p_falter) };
                    let roll = rng.f32();
                    if crate::dbg_env("BSIM_DEBUG_CHARGE").is_some() {
                        eprintln!("charge t={:.0} {} -> {} asp={:?} sa={:.2} shock={:.2} terror={:.2} coh={:.2} a={:.2} | s={:.2} fired={} tdef={:.2} hedge={:.2} d={:.2} t_imp={:.2} | r={:.2} p_break={:.2} p_falter={:.2} roll={:.2}",
                            self.t, self.els[i].name, self.els[ti].name, asp, sa, shock, terror, self.els[i].cohesion, a, s, fired, tdef, hedge, d, t_imp, r, p_break, p_falter, roll);
                    }
                    if roll < p_break {
                        self.break_before(i, ti, false);
                    } else if roll < p_break + p_falter {
                        // (falter_once_k) the check costs heart once: halting short of the same enemy
                        // again in the same face-off (the charge re-tried within the refuse memory's
                        // 30 min, charge_fails) is that check standing, not a new one
                        let t = self.t;
                        let again = self.tun.falter_once_k > 0.0 && self.els[i].falter_tgt == ti as u32 && t - self.els[i].falter_t < 1800.0;
                        let e = &mut self.els[i];
                        e.charge = None;
                        e.stalled = true;
                        e.act = Act::Firing;
                        e.goal = e.pos;
                        if !again {
                            e.morale -= 0.05;
                        }
                        e.falter_tgt = ti as u32;
                        e.falter_t = t;
                        let (an, tn) = (e.name.clone(), self.els[ti].name.clone());
                        self.event("charge_faltered", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{an}'s charge falters short of {tn}; they halt and open fire"));
                    } else {
                        // (rush_k) the charge is pressed home: the body comes in among the points
                        self.els[i].rushed = Some(ti as u32);
                    }
                }
            }
            if gap < 2.0 && self.els[i].act == Act::Charging && self.els[i].walk_up > 0.0 {
                // (wall_walk_k) the riders reach the wall at a walk: hand contact, no impact
                let e = &mut self.els[i];
                e.walk_up = 0.0;
                e.charge_bonus = 0.0;
                e.charge = None;
                e.act = Act::Melee;
                let (an, tn) = (e.name.clone(), self.els[ti].name.clone());
                self.event("walk_up", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{an} comes up to {tn} at a walk and fights at the wall"));
            } else if gap < 2.0 && self.els[i].act == Act::Charging {
                // impact
                let s = self.steadiness(ti);
                let tf = self.reg.formations[self.els[ti].form].clone();
                let resist = if matches!(self.els[ti].kind, Kind::Cavalry | Kind::Chariot) { 0.0 } else { tf.cav_resist };
                let aut = self.reg.unit_types[self.els[i].ut].clone();
                let speed = self.els[i].vel.len();
                // (impact_rel_k) the closing speed: the attacker's velocity less the target's along
                // the line between them (capped at its own speed: a foe coming on meets the charge
                // with its own impact)
                let (speed, close_share) = if self.tun.impact_rel_k > 0.0 {
                    let u = (self.els[ti].pos - self.els[i].pos).norm();
                    let close = (self.els[i].vel - self.els[ti].vel).dot(u).max(0.0).min(speed);
                    (close, if speed > 0.1 { (close / speed).min(1.0) } else { 1.0 })
                } else {
                    (speed, 1.0)
                };
                let speed_f = (speed / aut.run.max(1.0)).clamp(0.2, 1.2);
                let blown_f = 1.0 - 0.5 * self.els[i].blown;
                let af = &self.reg.formations[self.els[i].form];
                let files = (self.els[i].width.min(self.els[ti].width) / af.file_w).max(1.0);
                let asp = self.line_aspect(ti, i);
                let held = if mounted { resist * s } else { 0.0 };
                let prot = self.protection(ti, DamageClass::Missile, asp, true);
                let impact = self.tun.impact_k * files * 0.04 * aut.shock * speed_f * blown_f * (1.0 - held).max(0.05) * defeat_prob(aut.melee_pen, prot) * self.els[i].cohesion.max(0.3);
                let recoil = if mounted { files * 0.03 * held * (1.0 + resist) } else { files * 0.005 * close_share };
                let mut rng = self.rng(i as u64, 0x1A9AC7);
                let ci = rng.poisson(impact);
                let cr = rng.poisson(recoil);
                self.casualties(ti, ci, Cause::Impact, aut.terror * 1.5);
                self.casualties(i, cr, Cause::Impact, 1.0);
                // deform defender's line at the point of impact
                let push = aut.shock * 3.0 * speed_f * (1.0 - held).max(0.1);
                self.deform(ti, self.els[i].pos, self.els[i].width, push);
                let t_now = self.t;
                let e = &mut self.els[i];
                e.impact_tgt = ti as u32;
                e.impact_t = t_now;
                e.charge_bonus = aut.shock * speed_f * blown_f * 0.6;
                e.rushed = Some(ti as u32);
                e.charge = None;
                e.act = Act::Melee;
                let (an, tn) = (e.name.clone(), self.els[ti].name.clone());
                self.event("impact", self.els[i].side as i32, self.els[i].cmd as i32, i as i32, format!("{an} crashes into {tn}"));
            }
        }
    }

    /// Flight changes the remaining combat pairs immediately. Defer its
    /// effects on witnesses to the common morale pass, once per transition.
    fn combat_rout(&mut self, i: usize) {
        let e = &mut self.els[i];
        debug_assert!(e.fighting());
        e.morale = e.morale.min(self.tun.th_rout - 0.05);
        e.state = MState::Routing;
        e.rout_t = self.t;
        e.routs += 1;
        e.charge = None;
        e.feigning = false;
        e.repulsed = false;
        e.repulse_clear = false;
        self.combat_routs.push(i);
    }

    fn break_before(&mut self, i: usize, ti: usize, mounted: bool) {
        if self.last_stand(ti) {
            return;
        }
        self.combat_rout(ti);
        if mounted {
            self.els[ti].broken_by_cav_in = Some(self.els[ti].form);
        }
        let (an, tn) = (self.els[i].name.clone(), self.els[ti].name.clone());
        self.event("broke_before_contact", self.els[ti].side as i32, self.els[ti].cmd as i32, ti as i32, format!("{tn} breaks before {an}'s charge"));
        // The charge succeeded. Following the fugitives is a separate action.
        // A restrained body can still break ranks on the usual temptation roll.
        if !self.may_follow_rout(i, ti) {
            let e = &mut self.els[i];
            e.charge = None;
            e.charge_decided = false;
            e.walk_up = 0.0;
            if e.target == Some(ti as u32) {
                e.target = None;
            }
            if e.eng_tgt == Some(ti as u32) {
                e.eng_tgt = None;
            }
            // No pursuit began, so retain the distributed route and order time.
            if e.via.is_empty() {
                e.goal = e.slot;
            }
            e.act = if !e.via.is_empty() || e.pos.dist(e.goal) > 3.0 { Act::Moving } else { Act::Idle };
            return;
        }
        // The same limited follow-up is authorized whether the opponent
        // broke during contact or just before it. Otherwise this branch
        // treats an ordered pursuit as disobedience, with the longer chase
        // and an extra cohesion penalty on recall.
        let e = &mut self.els[i];
        if matches!(self.cmds[e.cmd].doctrine.pursuit, Some(crate::scenario::PursuitPolicy::Limited)) {
            e.pursue_ok = true;
        }
        e.act = Act::Pursuing;
        e.pursue_origin = e.pos;
    }

    /// Push segments of element ti near world point p (attacker of width w) back by `amount` metres.
    /// Mark the lateral segments of body `ti` covered by a contact of width `w` centred on the
    /// enemy at `p` (in the body's own frame).
    pub fn mark_engaged(&mut self, ti: usize, p: V2, w: f32) {
        let (u, _) = self.obbs[ti].local(p);
        let width = self.els[ti].width.max(1.0);
        let segw = width / NSEG as f32;
        let (lo, hi) = (u - w * 0.5, u + w * 0.5);
        let e = &mut self.els[ti];
        for s in 0..NSEG {
            let s0 = -width * 0.5 + s as f32 * segw;
            let ov = ((s0 + segw).min(hi) - s0.max(lo)).max(0.0) / segw;
            e.seg_engaged[s] = (e.seg_engaged[s] + ov).min(1.0);
        }
    }

    /// Ground `d` (m) given before the enemy face to face. The first paces back are the ordinary
    /// sway of bouts -- lines stepped back to a safety distance and came on again (Sabin, JRS 90,
    /// 2000, p. 14) -- but ground given step after step breaks a line that is never breached: the
    /// Athenians at Delium pushed back "step by step at first" and then fled (Thuc. 4.96.3-6); the
    /// Spartan right at Leuctra "pushed back by the mass" and then the whole army gave way (Xen.
    /// Hell. 6.4.14); du Picq: "if the withdrawal has a certain duration, terror comes". Each metre
    /// costs morale and order in proportion to the ground already given in this fight (G), so the
    /// cost of a retreat grows with its square: 50 m of sway is cheap, 150 m of steady retreat is
    /// ruinous. G decays in a respite (morale.rs). push_ground_k / push_ground_coh; 0 = off.
    ///
    /// `held` (0..1): the winner is an intact pike hedge holding the loser at arm's length. Men
    /// stepping back from points they cannot reach are not being beaten man to man: the Romans at
    /// Pydna fell back on the hill in order and came on again when the phalanx broke up (Plut. Aem.
    /// 20; Livy 44.41), as Polybius (18.31-32) says Roman lines would give way before the phalanx and
    /// return. Their ground counts at 0.2.
    ///
    /// `exch` (0..1, exchange_give_k): the share of the morale cost paid, by how far the body is
    /// losing the killing exchange with the enemy driving it back (1 when the switch is off).
    pub fn give_ground(&mut self, x: usize, d: f32, held: f32, exch: f32) {
        let d = d * (1.0 - 0.8 * held);
        if d <= 0.0 {
            return;
        }
        let (km, kc, g0) = (self.tun.push_ground_k, self.tun.push_ground_coh, self.tun.push_ground_m.max(1.0));
        let e = &mut self.els[x];
        e.ground_given += d;
        let esc = (e.ground_given / g0).min(3.0);
        if km > 0.0 {
            let sens = (1.3 - 0.6 * e.quality - 0.25 * e.experience).max(0.3);
            let hit = km * sens * d * esc * exch;
            e.morale = (e.morale - hit).max(0.0);
            e.mdrain_acc[7] += hit;
        }
        if kc > 0.0 {
            e.coh_acc[2] += e.cohesion.min(kc * d * esc);
            e.cohesion = (e.cohesion - kc * d * esc).max(0.0);
        }
    }

    /// (press_k) How far body `l`, driven back along `back`, can give the ground `want` (m) before
    /// something stops it; the rest closes up its ranks (`packed`). With abreast_room_k, friends
    /// abreast of it in its line and bodies the step does not close on do not stop it
    /// (Movement::clear_step_abreast).
    pub fn give_free(&self, l: usize, back: V2, want: f32) -> f32 {
        let le = &self.els[l];
        let loose = self.reg.formations[le.form].file_w >= 2.0;
        if self.tun.abreast_room_k > 0.0 {
            self.clear_step_abreast(l, le.pos, back, want, loose)
        } else {
            self.clear_step(l, le.pos, back, want, false, loose).0
        }
    }

    /// (exchange_give_k) How far body `l`, driven back by `w`, is losing the killing exchange with
    /// it this tick: (cas_l - cas_w) / (cas_l + cas_w) clamped to 0..1, from the pair's expected
    /// casualties; 1 when the switch is off or neither side is losing men.
    fn give_exchange(&self, cas_l: f32, cas_w: f32) -> f32 {
        if self.tun.exchange_give_k <= 0.0 || cas_l + cas_w <= 1e-9 {
            return 1.0;
        }
        ((cas_l - cas_w) / (cas_l + cas_w)).clamp(0.0, 1.0)
    }

    /// How far winner `w` (facing loser `l` on aspect `asp_w`) holds it off at pike length: an
    /// intact longer-reach front (0..1, files_intact of its cohesion), else 0.
    fn held_off(&self, w: usize, l: usize, asp_w: Aspect) -> f32 {
        let (ew, el) = (&self.els[w], &self.els[l]);
        let (uw, ul) = (&self.reg.unit_types[ew.ut], &self.reg.unit_types[el.ut]);
        if uw.reach - ul.reach > self.tun.reach_gap_m && asp_w == Aspect::Front && ew.breach_left <= 0.0 {
            files_intact(ew.cohesion)
        } else {
            self.nobay_held(l, w, asp_w)
        }
    }

    /// (nobay_k) How far foot body `x`, whose firearms carry no bayonet (tag `no_bayonet`), is held off
    /// by enemy foot `y` facing it on aspect `asp_y` with a longer melee reach (bayonets, pikes): the
    /// intact share of y's files (files_intact, the hedge's measure), else 0. Men with a clubbed musket
    /// cannot close on a line of bayonets any more than a swordsman on a pike hedge (Tarleton 1787
    /// p. 216: the militia 'after a short contest, were dislodged'; Tuning::nobay_k).
    pub(crate) fn nobay_held(&self, x: usize, y: usize, asp_y: Aspect) -> f32 {
        if self.tun.nobay_k <= 0.0 {
            return 0.0;
        }
        let (ex, ey) = (&self.els[x], &self.els[y]);
        let (ux, uy) = (&self.reg.unit_types[ex.ut], &self.reg.unit_types[ey.ut]);
        let nobay = |u: &crate::data::UnitTypeDef| u.tags.iter().any(|t| t == "no_bayonet");
        if ex.kind != Kind::Infantry || ey.kind != Kind::Infantry || ex.side == ey.side || !nobay(ux) || nobay(uy) || uy.reach <= ux.reach {
            return 0.0;
        }
        if asp_y != Aspect::Front || ey.breach_left > 0.0 || ey.state.fleeing() || !self.has_firearm(x) {
            return 0.0;
        }
        files_intact(ey.cohesion)
    }

    /// (pedem_k) Can body `l` give ground step by step on aspect `asp`: formed foot in close order,
    /// in its ranks, struck on its front, not broken into.
    fn pedem_can(&self, l: usize, asp: Aspect) -> bool {
        let e = &self.els[l];
        let f = &self.reg.formations[e.form];
        e.kind == Kind::Infantry && !e.state.fleeing() && asp == Aspect::Front && e.breach_left <= 0.0 && e.flank_hit_left <= 0.0 && !f.all_round && f.file_w < 2.0
    }

    /// (pedem_k) "Pedem referre": body `l`, held off by `w`'s points, steps back from them in its
    /// ranks, still facing the enemy (Livy 8.8.9, the hastati "pedem referentes"; BG 1.25 the Helvetii
    /// fell back step by step and fought on; Polybius 18.25.3 the Roman left "slowly retiring"). It
    /// gives ground at its walk -- the ordinary step, ut.walk x formation speed x (1 - fatigue/2) on
    /// its ground's cost, the march's terms without the quick step's 1.44 (drill_paces.md) -- under
    /// displace's cap and only as far as its supports behind leave room (room_step). It is then marked
    /// to keep at the points' length (tactics.rs pedem_hold) instead of walking back into them.
    fn pedem_referre(&mut self, l: usize, w: usize, back: V2) {
        let e = &self.els[l];
        let ut = &self.reg.unit_types[e.ut];
        let f = &self.reg.formations[e.form];
        let cost = self.terrain.move_cost(e.pos, e.kind, false, false, self.env.wet);
        let cost = if cost >= 99.0 { 1.0 } else { cost.max(0.3) };
        let v = ut.walk * f.speed.max(0.05) * (1.0 - 0.5 * e.fatigue) / cost;
        let step = self.room_step(l, back, v * self.dt);
        // (pedem_oblique_k) a body falling back under orders whose way straight back is shut by a
        // formed friend (the line it is retiring on) steps back by the oblique step instead, still
        // facing the enemy -- each man half-faces 45 deg and marches on, the drill's oblique
        // (line_dressing.md; the same 45 deg as line_room_k's going round) -- to the side of the
        // point it retires to, and so works along the friend's front to its end or an interval:
        // the Cowpens militia 'retired around the American left' (Wikipedia after Babits [S];
        // conduct/cowpens.md 4.3), not stood pinned before Howard's front
        // (pedem_oblique_k) a body falling back under orders whose way straight back is shut by a
        // formed friend (the line it is retiring on) steps back by the oblique step instead, still
        // facing the enemy -- each man half-faces 45 deg and marches on, the drill's oblique
        // (line_dressing.md; the same 45 deg as line_room_k's going round) -- whichever way gains
        // most ground toward the point it retires to, and so works along the friend's front to its
        // end or an interval: the Cowpens militia 'retired around the American left' (Wikipedia
        // after Babits [S]; conduct/cowpens.md 4.3), not stood pinned before Howard's front
        let (back, step) = if self.tun.pedem_oblique_k > 0.0 && self.els[l].mode == Mode::Withdraw && step < 0.5 * v * self.dt {
            let g = (self.els[l].goal - self.els[l].pos).norm();
            let mut best = (back, step, step * back.dot(g).max(0.0));
            for a in [0.7854f32, -0.7854] {
                let d2 = V2::from_bearing(back.bearing() + a);
                let s2 = self.room_step(l, d2, v * self.dt);
                let p2 = s2 * d2.dot(g).max(0.0);
                if p2 > best.2 + 1e-3 {
                    best = (d2, s2, p2);
                }
            }
            (best.0, best.1)
        } else {
            (back, step)
        };
        let d = self.displace(l, back * step, crate::phys::Cause::Push);
        if let Some(n) = crate::dbg_env("BSIM_DEBUG_GIVE") {
            if n == "*" || self.els[l].name.starts_with(&n[..]) {
                eprintln!("pedem t={:.0} {} from {} step {:.2} made {:.2}", self.t, self.els[l].name, self.els[w].name, step, d.len());
            }
        }
        let anchor = self.tun.x_hold_anchor > 0.0;
        let e = &mut self.els[l];
        if e.mode == Mode::Hold && !anchor {
            e.goal += d;
            e.slot += d;
        }
        e.pedem = Some(w as u32);
        e.rushed = None;
    }

    /// (pedem_k) Does `w` still hold body `i` off at its points: an intact longer-reach front, not
    /// broken into, its files at least half whole (files_intact, the hedge's own measure), facing `i`.
    pub(crate) fn pedem_hedge(&self, i: usize, w: usize) -> bool {
        let (e, o) = (&self.els[i], &self.els[w]);
        if !o.active() || o.state.fleeing() || o.side == e.side || o.breach_left > 0.0 {
            return false;
        }
        let (ue, uo) = (&self.reg.unit_types[e.ut], &self.reg.unit_types[o.ut]);
        let nobay = self.tun.nobay_k > 0.0 && self.nobay_held(i, w, Aspect::Front) > 0.0;
        if (uo.reach - ue.reach <= self.tun.reach_gap_m && !nobay) || files_intact(o.cohesion) < 0.5 {
            return false;
        }
        let ob = o.obb();
        (e.pos - o.pos).norm().dot(ob.fwd) > 0.5
    }

    pub fn deform(&mut self, ti: usize, p: V2, w: f32, amount: f32) {
        let obb = self.els[ti].obb();
        let (u, _) = obb.local(p);
        let width = self.els[ti].width.max(1.0);
        let segw = width / NSEG as f32;
        let lo = u - w * 0.5;
        let hi = u + w * 0.5;
        let depth = self.els[ti].depth;
        let breach_at = self.tun.breach_m.min((depth * 0.8).max(2.0));
        let mut breach = false;
        let mut hit = [false; NSEG];
        {
            let t = &mut self.els[ti];
            for s in 0..NSEG {
                let s0 = -width * 0.5 + s as f32 * segw;
                let s1 = s0 + segw;
                if s1 >= lo && s0 <= hi {
                    t.seg[s] = (t.seg[s] + amount).min(depth + 10.0);
                    hit[s] = true;
                }
            }
            // A line pushed back evenly along its whole front is giving ground, not broken:
            // remove the common-mode displacement (the body's movement already represents it).
            // Only a stretch driven in further than the rest is a breach.
            let common = t.seg.iter().cloned().fold(f32::MAX, f32::min).max(0.0);
            for sg in t.seg.iter_mut() {
                *sg -= common;
            }
            // A sector driven back with its ranks is a bend, not a breach. The line tears where
            // adjacent stretches are displaced relative to each other by more than files can
            // stretch (a kink), or where a disordered line is driven in past its own depth.
            // A bowed line is not a broken one: the enemy gets through only where the files' order
            // has disintegrated under the pressure (cohesion lost) while being driven in.
            let _ = segw;
            let max_d = t.seg.iter().cloned().fold(0.0, f32::max);
            if t.cohesion < 0.35 && max_d > breach_at {
                breach = true;
            }
        }
        if breach && self.els[ti].breach_left <= 0.0 {
            self.open_breach(ti, Some(hit), "line is broken through");
        }
    }

    /// The enemy is in through body `ti`'s line: for 60 s it fights as if flanked, its hedge (if
    /// any) no longer holds, and the shock costs order and nerve. `hit`: the lateral cells the
    /// enemy came through (for seg_breach_shock), or None for openings along the whole contact.
    fn open_breach(&mut self, ti: usize, hit: Option<[bool; NSEG]>, what: &str) {
        {
            let t = &mut self.els[ti];
            t.breach_left = 60.0;
            t.flank_hit_left = 60.0;
            // (breach_coh_k) the files the enemy came through, once per breach (tuning.rs)
            let dc = if self.tun.breach_coh_k > 0.0 {
                match (t.breach_shk, hit) {
                    (false, Some(h)) => h.iter().filter(|&&x| x).count() as f32 / NSEG as f32,
                    _ => 0.0,
                }
            } else {
                0.2
            };
            t.coh_acc[3] += t.cohesion.min(dc);
            t.cohesion = (t.cohesion - dc).max(0.0);
            // (breach_once_k) once per breach, re-armed when the files close (morale.rs)
            let once = self.tun.breach_once_k;
            if once <= 0.0 || !t.breach_shk {
                let hit = if once >= 2.0 { self.tun.m_contagion_shock } else { 0.12 } * (1.3 - 0.6 * t.quality);
                t.morale -= hit;
                // logged with the shock drain (column 7) so the drain tables show it
                t.mdrain_acc[7] += hit;
                t.breach_shk = true;
            }
            // ... and the men where the enemy came through feel it most (lateral cells)
            let k = self.tun.seg_breach_shock;
            if let (true, Some(hit)) = (k > 0.0, hit) {
                let nh = hit.iter().filter(|&&h| h).count() as f32;
                if nh > 0.0 && nh < NSEG as f32 {
                    let mean = k * nh / NSEG as f32;
                    for s in 0..NSEG {
                        t.seg_mor[s] += mean - if hit[s] { k } else { 0.0 };
                    }
                }
            }
        }
        let name = self.els[ti].name.clone();
        self.event("breach", self.els[ti].side as i32, self.els[ti].cmd as i32, ti as i32, format!("{name}'s {what}"));
    }

    /// (pike_gap_k) Openings in a pike hedge. A long-weapon front keeps shorter weapons off only
    /// while its files are closed; where they have come apart -- over broken ground, or where some
    /// stretches press on and others are held (Plut. Aem. 20.4: "the ground was uneven and the line
    /// so long that shields could not be kept continuously locked together", so the phalanx got
    /// "many clefts and intervals"; Polybius 18.31.5-7: ditches, clefts, ridges and water courses
    /// suffice to break the formation up) -- the enemy can step in among the pikes, and a phalanx
    /// entered anywhere loses its effect: the man inside is struck "in the flank where the armour
    /// did not shield", or from behind, and the phalangites fight with "small daggers" (Plut. 20.5-6;
    /// Polybius 18.32.2-11, Livy 44.41.6-9). The opening is the broken share of the files on the
    /// contact (1 - files_intact, the same share by which the hedge already weakens) times the
    /// contact width; the enemy gets in when it is as wide as one of his men needs to fight (his
    /// formation's file width: three feet of room for a Roman, Polybius 18.30.6-8). Then the hedge is
    /// breached (the breach state), whatever drove it in. The swordsman must be formed foot able to
    /// go in; not a fugitive. 0 = off.
    fn pike_gap(&mut self, x: usize, y: usize, asp_x: Aspect, w: f32) {
        if self.tun.pike_gap_k <= 0.0 || asp_x != Aspect::Front {
            return;
        }
        let (ex, ey) = (&self.els[x], &self.els[y]);
        if ex.breach_left > 0.0 || ex.kind != Kind::Infantry || ey.kind != Kind::Infantry || ey.state.fleeing() || ex.state.fleeing() {
            return;
        }
        let (ux, uy) = (&self.reg.unit_types[ex.ut], &self.reg.unit_types[ey.ut]);
        if ux.reach - uy.reach <= self.tun.reach_gap_m {
            return;
        }
        let opening = (1.0 - files_intact(ex.cohesion)) * w;
        let room = self.reg.formations[ey.form].file_w * self.tun.pike_gap_k;
        // (cleft_k) ... or a cleft beside it: its front stands ahead of its neighbour's by more than
        // that neighbour's points reach, and the enemy is at that corner
        let opening = if self.tun.cleft_k > 0.0 { opening.max(self.cleft(x, y)) } else { opening };
        if opening >= room {
            if let Some(n) = crate::dbg_env("BSIM_DEBUG_MELEE") {
                if ex.name == n || ey.name == n {
                    eprintln!("pike_gap t={:.0} {} coh {:.2} opening {:.1} m >= {:.1} m: {} gets in", self.t, ex.name, ex.cohesion, opening, room, ey.name);
                }
            }
            self.open_breach(x, None, "pike front is entered through its gaps");
        }
    }

    /// (cleft_k) The cleft beside pike body `x` that enemy `y`, at grips with its front, can step
    /// into (m along x's flank). A line of syntagmata breaks into "clefts and intervals" where some
    /// parts are pushed back while others press on (Plut. Aem. 20.4; Livy 44.41.6-7: the line
    /// "fluctuating", gaps opening where parts were held and parts went on; Polybius 18.31.5-7). Where
    /// x's front stands ahead of its neighbour's in the line by more than that neighbour's points
    /// project (its reach), x's flank files beside the step are covered by no point: the opening is
    /// that excess, on the side where y's frontage reaches x's corner. A neighbour is a formed
    /// friendly long-weapon body facing within 45 deg of x whose near edge is within its own reach
    /// of x's edge (closer than that its points still sweep the interval), held in hand contact (a
    /// neighbour still coming up is closing the step, not leaving it); with none, x's edge is the
    /// line's end, a flank and not a cleft. The step is measured along the line's front (the
    /// command's order facing), so a saw-tooth of bodies each turned a little is one front. The room the enemy needs is pike_gap's (his file width).
    fn cleft(&self, x: usize, y: usize) -> f32 {
        let (ex, ey) = (&self.els[x], &self.els[y]);
        let ox = ex.obb();
        let (uy, _) = ox.local(ey.pos);
        let my_reach = self.reg.unit_types[ex.ut].reach;
        let front = self.cmds[ex.cmd].order.as_ref().map(|o| V2::from_bearing(o.facing)).filter(|f| f.dot(ox.fwd) > 0.5).unwrap_or(ox.fwd);
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(ex.pos, ex.width + ex.depth + 20.0, |j| nb.push(j));
        let mut best = 0.0f32;
        for side in [-1.0f32, 1.0] {
            // does y's frontage reach x's corner on this side?
            if side * uy + 0.5 * ey.width < ox.hw {
                continue;
            }
            // the neighbour on this side whose points cover x's flank the most
            let mut cover: Option<f32> = None;
            for &j in &nb {
                let j = j as usize;
                let o = &self.els[j];
                if j == x || o.side != ex.side || !o.fighting() || o.kind != Kind::Infantry || o.state.fleeing() {
                    continue;
                }
                let rz = self.reg.unit_types[o.ut].reach;
                // a neighbour still coming up is closing the step; only one held where it stands by
                // the enemy before it (in hand contact) leaves the step open
                if rz - self.reg.unit_types[ey.ut].reach <= self.tun.reach_gap_m || o.breach_left > 0.0 || !(o.melee_any || o.lull_left > 0.0) {
                    continue;
                }
                let oz = o.obb();
                if oz.fwd.dot(ox.fwd) < std::f32::consts::FRAC_1_SQRT_2 {
                    continue;
                }
                let (uz, vz) = ox.local(o.pos);
                if side * uz <= 0.0 {
                    continue;
                }
                let gap = side * uz - oz.hw - ox.hw;
                if gap > rz.max(my_reach) {
                    continue;
                }
                // how far x's front stands ahead of z's front, beyond z's points, measured along the
                // line's front (its command's order facing): bodies of a line each turned a little to
                // their own enemy stand in a saw-tooth that is still one front
                let _ = vz;
                let step = (ex.pos + ox.fwd * ox.hd - (o.pos + oz.fwd * oz.hd)).dot(front) - rz;
                cover = Some(cover.map_or(step, |c: f32| c.min(step)));
            }
            if let Some(c) = cover {
                best = best.max(c);
            }
        }
        best.max(0.0)
    }

    /// Melee and pursuit for all contacting pairs.
    /// (engage_k) Is the pair (i, j) standing off at the safety distance?
    pub fn standoff_pair(&self, i: usize, j: usize) -> bool {
        let k = if i < j { (i as u32, j as u32) } else { (j as u32, i as u32) };
        self.engagements.get(&k).map(|g| g.state == EngState::Standoff).unwrap_or(false)
    }

    /// (engage_k) Put the engagement of pair (x, y) in state `st`.
    fn engage_set(&mut self, x: usize, y: usize, st: EngState) {
        let k = if x < y { (x as u32, y as u32) } else { (y as u32, x as u32) };
        if let Some(g) = self.engagements.get_mut(&k) {
            if g.state != st && st == EngState::Standoff {
                self.eng_stats[3] += 1.0;
            }
            g.state = st;
        }
    }

    /// (engage_k) Keep the engagement of every pair in contact this tick (new ones start in
    /// Clash) and drop the rest: pairs no longer in contact, pairs where either body flees, and
    /// pairs at standoff where either body is ordered off (it may walk away from the safety
    /// distance; from hand strokes it cannot). Returns the pairs that were at standoff.
    fn engage_update(&mut self, pairs: &[(usize, usize, Aspect, Aspect)]) -> std::collections::BTreeSet<(u32, u32)> {
        let mut keep = std::collections::BTreeMap::new();
        let mut was_off = std::collections::BTreeSet::new();
        let going = |e: &crate::world::Element| matches!(e.mode, Mode::Withdraw | Mode::Leave | Mode::Move);
        for &(i, j, _, _) in pairs {
            let k = (i as u32, j as u32);
            let prev = self.engagements.get(&k).copied();
            if prev.map(|g| g.state == EngState::Standoff).unwrap_or(false) {
                was_off.insert(k);
            }
            let (ei, ej) = (&self.els[i], &self.els[j]);
            if !ei.active() || !ej.active() || ei.state.fleeing() || ej.state.fleeing() {
                continue;
            }
            let g = prev.unwrap_or(Engagement { state: EngState::Clash, clash_s: 0.0, standoff_s: 0.0, surges: 0 });
            if g.state == EngState::Standoff && (going(ei) || going(ej)) {
                continue;
            }
            keep.insert(k, g);
        }
        self.engagements = keep;
        was_off
    }

    /// (engage_k) A pair standing off: no blows; the next surge is random, likelier the fresher
    /// the front ranks of the side that would surge and if it has an attack order. The surging
    /// side closes the gap and the pair is in Clash again.
    fn engage_standoff(&mut self, i: usize, j: usize) {
        let dt = self.dt;
        let key = (i as u32, j as u32);
        if let Some(g) = self.engagements.get_mut(&key) {
            g.standoff_s += dt;
        }
        if self.els[i].kind == Kind::Infantry && self.els[j].kind == Kind::Infantry {
            self.eng_stats[1] += dt as f64;
        }
        let will = |e: &crate::world::Element| (1.0 - e.fatigue_front()).max(0.0) * if e.mode == Mode::Attack { 1.0 } else { 0.5 };
        let (wi, wj) = (will(&self.els[i]), will(&self.els[j]));
        let per_min = 60.0 / self.tun.bout_lull_s.max(1.0) * wi.max(wj);
        let mut rng = self.rng(i as u64 * 131 + j as u64, 0xE16A6E);
        if !rng.chance((per_min * dt / 60.0).min(0.9)) {
            return;
        }
        let (s, o) = if wi >= wj { (i, j) } else { (j, i) };
        let gap = self.els[s].obb().gap(&self.els[o].obb());
        if gap > 0.5 {
            let to = (self.els[o].pos - self.els[s].pos).norm();
            let face = V2::from_bearing(self.els[s].facing);
            let dir = if to.dot(face) > 0.3 { face } else { to };
            self.displace_defer(s, dir * (gap - 0.5), crate::phys::Cause::Bout);
        }
        if let Some(g) = self.engagements.get_mut(&key) {
            g.state = EngState::Clash;
            g.surges += 1;
        }
        self.eng_stats[2] += 1.0;
        for x in [i, j] {
            self.els[x].act = Act::Melee;
        }
    }

    /// Perception stops the two formation boxes at hand range. A bend in
    /// either line can put even the closest occupied files out of reach.
    /// Keep the boxes solid while the ranks dress back into the gap.
    pub(crate) fn files_apart(&self, i: usize, j: usize) -> bool {
        self.lat_body(i) && self.lat_body(j) && !self.lattice_gap_below(i, j, -2.5)
    }

    /// Freeze the pair widths before any displacement or losses. Projecting
    /// onto the perpendicular to the line of centres puts both projected
    /// centres at the same point, even when only the end files meet.
    /// A facing line can commit only the interval opposite its opponent.
    /// Keep side and rear combat separate from the frontal file budget.
    fn melee_frontage(&self, pairs: &[(usize, usize, Aspect, Aspect)]) -> Vec<(f32, [f32; 2])> {
        if pairs.is_empty() {
            return Vec::new();
        }
        let mut fronts = std::collections::BTreeMap::<usize, Vec<(usize, f32, f32)>>::new();
        let mut result = vec![(0.0f32, [0.0; 2]); pairs.len()];
        let engage = self.tun.engage_k > 0.0;
        for (p, &(i, j, ai, aj)) in pairs.iter().enumerate() {
            let (a, b) = (&self.els[i], &self.els[j]);
            let absent = |e: &Element| !e.active() || (e.state.fleeing() && !e.feigning) || (!engage && e.lull_left > 0.0);
            if absent(a) || absent(b) || (engage && self.standoff_pair(i, j)) || self.files_apart(i, j) {
                continue;
            }
            let (oa, ob) = (self.obb_of(i), self.obb_of(j));
            let perp = (ob.c - oa.c).norm().perp();
            let mut width = oa.overlap_on(&ob, perp).min(a.width).min(b.width).max(2.0);
            for (id, aspect, me, other) in [(i, ai, oa, ob), (j, aj, ob, oa)] {
                if aspect != Aspect::Front {
                    continue;
                }
                let offset = (other.c - me.c).dot(me.right);
                let half = other.proj_extent(me.right);
                // At a junction the end files can be within reach across a
                // small lateral gap. Keep a single file for this contact.
                let file = self.reg.formations[self.els[id].form].file_w.min(2.0 * me.hw);
                let lo = (offset - half).clamp(-me.hw, me.hw - file);
                let hi = (offset + half).max(lo + file).min(me.hw);
                width = width.min(hi - lo);
                fronts.entry(id).or_default().push((p, lo, hi));
            }
            result[p].0 = width;
        }
        let mut cuts = Vec::new();
        for claims in fronts.values().filter(|v| v.len() > 1) {
            cuts.clear();
            for &(_, lo, hi) in claims {
                cuts.extend([lo, hi]);
            }
            cuts.sort_unstable_by(f32::total_cmp);
            cuts.dedup();
            let mut credit = vec![0.0f32; claims.len()];
            for part in cuts.windows(2) {
                let covers = |lo: f32, hi: f32| lo <= part[0] && hi >= part[1];
                let n = claims.iter().filter(|&&(_, lo, hi)| covers(lo, hi)).count();
                if n > 0 {
                    let share = (part[1] - part[0]) / n as f32;
                    for (k, &(_, lo, hi)) in claims.iter().enumerate() {
                        if covers(lo, hi) {
                            credit[k] += share;
                        }
                    }
                }
            }
            for (&(p, _, _), w) in claims.iter().zip(credit) {
                result[p].0 = result[p].0.min(w);
            }
        }
        // The two sides receive the same width. If several physical faces are
        // involved, distribute whole-body fatigue and movement by width as well.
        let mut total = vec![0.0f32; self.els.len()];
        for (&(i, j, _, _), &(w, _)) in pairs.iter().zip(&result) {
            total[i] += w;
            total[j] += w;
        }
        for (&(i, j, _, _), (w, shares)) in pairs.iter().zip(&mut result) {
            *shares = [i, j].map(|x| *w / total[x].max(self.els[x].width).max(1.0));
        }
        result
    }

    pub fn melee_phase(&mut self) {
        let n = self.els.len();
        let mut pairs: Vec<(usize, usize, Aspect, Aspect)> = vec![];
        for i in 0..n {
            // Widths measure this phase only. An exchange can span several phases.
            self.els[i].contact_w.clear();
            if !self.els[i].active() {
                continue;
            }
            for &(j, asp_i) in &self.els[i].contacts {
                let j = j as usize;
                if j <= i {
                    continue;
                }
                let asp_j = self.els[j].contacts.iter().find(|c| c.0 as usize == i).map(|c| c.1).unwrap_or(0);
                pairs.push((i, j, aspect_from(asp_i), aspect_from(asp_j)));
            }
        }
        // (engage_k) the lasting per-pair engagements: created on contact, dropped when it ends
        let engage = self.tun.engage_k > 0.0;
        let was_off = if engage { self.engage_update(&pairs) } else { Default::default() };
        // contact count for crowding (multi-sided pressure: Cannae)
        let frontage = self.melee_frontage(&pairs);
        let mut sides_hit: Vec<u8> = vec![0; n];
        for (&(i, j, ai, aj), &(width, _)) in pairs.iter().zip(&frontage) {
            // (engage_k) an enemy standing off at the safety distance presses no face
            if engage && was_off.contains(&(i as u32, j as u32)) {
                continue;
            }
            // A pursuit puts pressure on the fugitive alone. A paused
            // pair or a near miss adds no extra face to a separate fight.
            let (a, b) = (&self.els[i], &self.els[j]);
            let (runs_a, runs_b) = (a.state.fleeing() && !a.feigning, b.state.fleeing() && !b.feigning);
            if a.active() && b.active() {
                if !runs_b && (runs_a || width > 0.0) {
                    sides_hit[i] |= 1 << (ai as u8);
                }
                if !runs_a && (runs_b || width > 0.0) {
                    sides_hit[j] |= 1 << (aj as u8);
                }
            }
        }
        for ((i, j, asp_i, asp_j), (width, shares)) in pairs.into_iter().zip(frontage) {
            if !self.els[i].active() || !self.els[j].active() {
                continue;
            }
            let fi = self.els[i].state.fleeing() && !self.els[i].feigning;
            let fj = self.els[j].state.fleeing() && !self.els[j].feigning;
            if fi && fj {
                continue;
            }
            if fi || fj {
                // (engage_k) a body that runs from the safety distance is not yet caught
                if engage && was_off.contains(&(i as u32, j as u32)) {
                    continue;
                }
                let (p, r) = if fi { (j, i) } else { (i, j) };
                self.pursuit_hit(p, r, sides_hit[r]);
                continue;
            }
            if engage {
                // (engage_k) the pair's own state, not either body's: a body standing off one
                // enemy can still be struck by another
                let key = (i as u32, j as u32);
                match self.engagements.get(&key).map(|g| g.state) {
                    Some(EngState::Standoff) => {
                        self.hold_lap(i, j);
                        self.engage_standoff(i, j);
                        continue;
                    }
                    Some(EngState::Clash) => {
                        let dt = self.dt;
                        if let Some(g) = self.engagements.get_mut(&key) {
                            g.clash_s += dt;
                        }
                        if self.els[i].kind == Kind::Infantry && self.els[j].kind == Kind::Infantry {
                            self.eng_stats[0] += dt as f64;
                        }
                    }
                    None => {}
                }
            } else if self.els[i].lull_left > 0.0 || self.els[j].lull_left > 0.0 {
                self.hold_lap(i, j);
                if crate::dbg_env("BSIM_DEBUG_MTERMS").is_some() {
                    for y in [i, j] {
                        let e = &self.els[y];
                        eprintln!("ml\t{:.0}\t{}\t{}\t{}\t{:.1}", self.t, e.side, y, e.name, e.men);
                    }
                }
                continue;
            }
            if width > 0.0 {
                self.melee_pair(i, j, asp_i, asp_j, sides_hit[i], sides_hit[j], width, shares);
            }
        }
        self.press_phase(&sides_hit);
        // record melee time
        let mut first: Vec<usize> = vec![];
        for (k, e) in self.els.iter_mut().enumerate() {
            if e.melee_any {
                if e.melee_s <= 0.0 {
                    first.push(k);
                    e.first_melee_t = self.t;
                }
                e.melee_s += self.dt;
                if e.coh_low_s < 0.0 && e.cohesion < 0.35 {
                    e.coh_low_s = e.melee_s;
                }
            }
        }
        if self.tun.reserve_shock > 0.0 {
            for i in first {
                self.reserve_shock(i);
            }
        }
    }

    /// Can body `l` give ground away from `w`? Not if a formed friendly body stands close behind it
    /// (its own supports pressing up: the Agincourt crush, Hdt 7.223) or the ground behind is impassable.
    /// (bend_k) The direction and length of the step back body `l` can take from `back` (want m):
    /// straight back if there is room (room_step); else, where a formed friend abreast blocks it --
    /// its centre within the two bodies' half-depths of this body's along `back`, so beside it, not
    /// behind -- along that friend's side: the component of `back` into the friend's flank removed,
    /// so the line bends at the junction instead of the step stopping at the friend's corner, and
    /// never onto any friend's ground. Plut. Aem. 20.4 (parts of the line pushed back while others
    /// pressed on); Livy 44.41.6-7; Polybius 2.68-69 via Sabin, men 'stepped back gradually while
    /// still facing the enemy'.
    pub(crate) fn bend_step(&self, l: usize, back: V2, want: f32) -> (V2, f32) {
        let free0 = self.room_step(l, back, want);
        if self.tun.bend_k <= 0.0 || free0 >= 0.5 * want {
            return (back, free0);
        }
        let le = &self.els[l];
        let mut best = (back, free0);
        let mut nb: Vec<u32> = Vec::with_capacity(32);
        self.grid.query(le.pos, le.width + le.depth + 20.0, |j| nb.push(j));
        for &j in &nb {
            let j = j as usize;
            let o = &self.els[j];
            if j == l || o.side != le.side || !o.active() || o.state.fleeing() || self.reg.formations[o.form].file_w >= 2.0 {
                continue;
            }
            let rel = o.pos - le.pos;
            if rel.dot(back).abs() > 0.5 * (le.depth + o.depth) || self.obb_of(j).gap(&le.obb()) > 1.0 {
                continue;
            }
            // the friend's flank face toward this body, and its outward normal
            let ob = self.obb_of(j);
            let n = ob.right * if (le.pos - o.pos).dot(ob.right) >= 0.0 { 1.0 } else { -1.0 };
            let into = back.dot(n);
            if into >= 0.0 {
                continue;
            }
            let slide = back - n * into;
            if slide.len() < 1e-3 {
                continue;
            }
            let dir = slide.norm();
            let free = self.room_step(l, dir, want);
            let moved = crate::geom::Obb::new(le.pos + dir * free, le.facing, le.width, le.depth);
            let onto = nb.iter().any(|&k| {
                let k = k as usize;
                let f = &self.els[k];
                k != l && f.side == le.side && f.active() && !f.state.fleeing() && self.obb_of(k).gap(&moved) < 0.0 && self.obb_of(k).gap(&le.obb()) >= 0.0
            });
            if free > best.1 && !onto {
                best = (dir, free);
            }
        }
        best
    }

    fn room_behind(&self, l: usize, w: usize) -> bool {
        let (le, we) = (&self.els[l], &self.els[w]);
        let back = (le.pos - we.pos).norm();
        let step = self.tun.bout_step_m;
        let probe = crate::geom::Obb::new(le.pos + back * (le.depth * 0.5 + step), le.facing, le.width * 0.8, step * 2.0);
        if !self.terrain.in_bounds(probe.c) || self.terrain.def_at(probe.c).foot <= 0.05 {
            return false;
        }
        !self.grid.query_any(probe.c, le.width + 40.0, |j| {
            let o = &self.els[j as usize];
            if j as usize == l || o.side != le.side || !o.active() || o.state.fleeing() || o.mode != Mode::Attack || probe.surely_clear_of(o.pos, o.width, o.depth, 1.0) {
                return false;
            }
            // a friend behind pins you only if it is pressing forward (attacking toward the enemy:
            // the following French battles at Agincourt); a body standing behind gives ground with you
            let pressing = o.mode == Mode::Attack && o.vel.dot(-back) > 0.1;
            // (line_room_k) ... or one that would advance but is stopped by the body before it:
            // the press of the ranks behind is their will to go forward, held up by the men in
            // front (Agincourt: "pressed forward by eager soldiers behind them", compression_crush.md)
            let pressing = pressing
                || (self.tun.line_room_k > 0.0
                    && o.mode == Mode::Attack
                    && match o.act {
                        Act::Charging => true,
                        Act::Moving => (o.goal - o.pos).dot(-back) > 0.0,
                        _ => false,
                    });
            // (bend_k) ... and only a friend that stands behind it, facing the enemy: its centre
            // behind this body's centre by more than half its depth, within its frontage, its front
            // toward the enemy. A neighbour abreast in the line, or one charging past across its back,
            // is not the press of ranks behind (Polybius 18.30.4; Hdt. 7.223; Tuning::bend_k)
            let behind = self.tun.bend_k <= 0.0 || {
                let rel = o.pos - le.pos;
                let ob = self.obb_of(j as usize);
                rel.dot(back) > 0.5 * le.depth && rel.dot(V2::new(-back.y, back.x)).abs() < 0.5 * le.width && ob.fwd.dot(-back) > 0.5
            };
            j as usize != l && o.side == le.side && o.active() && !o.state.fleeing() && pressing && behind && self.obb_of(j as usize).gap(&probe) < 1.0
        })
    }

    /// Melee defence of the ground a body stands on. A barrier cell (planted stakes) protects the
    /// body standing behind it (`behind_barrier`), not the man who has walked in among the stakes.
    fn ground_melee_def(&self, p: V2) -> f32 {
        let d = self.terrain.def_at(p);
        if d.barrier && self.tun.barrier_k > 0.0 { 1.0 } else { d.melee_def }
    }

    /// (share of the enemy's shove taken off, blow divisor) for body `x` holding just behind a
    /// barrier on its front toward `y`: stakes planted a few paces before the line (Gesta c.11).
    /// A body attacking forward has left its stakes (the archers going in with mallets).
    fn behind_barrier(&self, x: usize, y: usize) -> (f32, f32) {
        let k = self.tun.barrier_k;
        if k <= 0.0 {
            return (0.0, 1.0);
        }
        let (ex, ey) = (&self.els[x], &self.els[y]);
        if ex.mode == Mode::Attack || self.terrain.def_at(ex.pos).barrier {
            return (0.0, 1.0);
        }
        let ob = ex.obb();
        let to = (ey.pos - ex.pos).norm();
        if to.dot(ob.fwd) < 0.0 {
            return (0.0, 1.0);
        }
        // probe the band just before our front (where the stakes were driven), across our width,
        // and straight toward the enemy
        for d in [-2.0f32, 1.0, 4.0, 8.0] {
            for p in [
                ex.pos + to * (ob.hd + d),
                ex.pos + ob.fwd * (ob.hd + d),
                ex.pos + ob.fwd * (ob.hd + d) + ob.right * (0.5 * ob.hw),
                ex.pos + ob.fwd * (ob.hd + d) - ob.right * (0.5 * ob.hw),
            ] {
                if self.terrain.in_bounds(p) {
                    let td = self.terrain.def_at(p);
                    if td.barrier {
                        return (k, td.melee_def.max(1.0));
                    }
                }
            }
        }
        (0.0, 1.0)
    }

    /// (press_k) The slack between the ranks of body `i`, m: how far its files can close up before
    /// the men stand chest to back, (ranks - 1) x (rank_d - push_rank_min).
    pub(crate) fn press_slack(&self, i: usize) -> f32 {
        let e = &self.els[i];
        let rd = self.reg.formations[e.form].rank_d;
        ((e.ranks - 1.0).max(1.0) * (rd - self.tun.push_rank_min).max(0.1)).max(0.5)
    }

    /// (press_k) The formed friend close at `l`'s back that is trying to go forward toward the enemy
    /// -- marching or charging on, held up by `l` -- if any. A supporting line standing in its place
    /// does not press (Polyb. 15.13-14; Sabin JRS 2000 p.15: rear lines held back), and loose order
    /// is no press: its men slip between the files (the velites withdrawing through the intervals).
    fn press_friend(&self, l: usize, w: usize) -> Option<usize> {
        let (le, we) = (&self.els[l], &self.els[w]);
        if self.reg.formations[le.form].file_w >= 2.0 {
            return None;
        }
        let back = (le.pos - we.pos).norm();
        let step = self.tun.bout_step_m;
        let probe = crate::geom::Obb::new(le.pos + back * (le.depth * 0.5 + step), le.facing, le.width * 0.8, step * 2.0);
        let mut nb: Vec<u32> = Vec::new();
        self.grid.query(probe.c, le.width + 40.0, |j| nb.push(j));
        nb.into_iter().map(|j| j as usize).find(|&j| {
            let o = &self.els[j];
            let pressing = o.mode == Mode::Attack
                && (o.vel.dot(-back) > 0.1
                    || match o.act {
                        Act::Charging => true,
                        Act::Moving => (o.goal - o.pos).dot(-back) > 0.0,
                        _ => false,
                    });
            j != l && o.side == le.side && o.active() && !o.state.fleeing() && o.kind == Kind::Infantry && self.reg.formations[o.form].file_w < 2.0 && pressing && o.obb().gap(&probe) < 1.0
        })
    }

    /// (press_k) Compression of the packed bodies after the tick's melee: the rear pressing in on a
    /// held front, the press opening again where the men have room, and the men crushed and
    /// smothered in it. See Tuning::press_k.
    fn press_phase(&mut self, sides_hit: &[u8]) {
        if self.tun.press_k <= 0.0 {
            return;
        }
        let dt = self.dt;
        for i in 0..self.els.len() {
            let e = &self.els[i];
            if !e.active() || e.kind != Kind::Infantry {
                continue;
            }
            let fleeing = e.state.fleeing();
            let faces = sides_hit[i].count_ones();
            let front = e.contact_w.iter().find(|c| c.1 == Aspect::Front as u8).map(|c| c.0 as usize);
            let slack = self.press_slack(i);
            // the following ranks press in while the front is held by the enemy: the files close up
            // at the pace the rear walks on ("pressed forward by eager soldiers behind them",
            // compression_crush.md 1; Hdt 7.223, the Persians driven on from behind)
            // pushers in the friend pressing on its back: its men who press on instead of halting
            // at their station, 1 - discipline (Agincourt: the French battles, eager and ill-ordered,
            // "pressed forward by eager soldiers behind them", compression_crush.md 1; against a
            // Roman second line held back out of the fight, Polyb. 15.13-14, Sabin JRS 2000 p.15)
            let mut friend_push = 0.0f32;
            if !fleeing {
                if let Some(o) = front {
                    if let Some(f) = self.press_friend(i, o) {
                        let fe = &self.els[f];
                        // (press_order_k) the men behind press on because they were sent forward and
                        // cannot see the front halt: a friend under an attack order presses in full, one
                        // held back at its station by orders does not (the French battles sent forward
                        // together at Agincourt, compression_crush.md 1; Scipio's lines held back out of
                        // the fight, Polyb. 15.13-14). 0 = old: 1 - discipline, which made the crush a
                        // matter of one nation's stat (fudge_inventory.md, removal 5).
                        // Scope (sourced attributes): lines drilled to relieve the front ('relief'
                        // doctrine: the Roman manipular lines, Polyb. 6.23, Livy 8.8; the Greek contingents
                        // fighting in turn at Thermopylae, Hdt 7.212) wait to relieve it and do not press;
                        // foot that fights by fire does not shove into its own front (steel seldom crossed,
                        // steel_k).
                        let relief = self.cmds[fe.cmd].doctrine.relief == Some(true);
                        let eager = if self.tun.press_order_k > 0.0 {
                            if fe.mode == Mode::Attack && !relief && !self.has_firearm(f) { 1.0 } else { 0.0 }
                        } else {
                            (1.0 - fe.discipline).clamp(0.0, 1.0)
                        };
                        let v = self.reg.unit_types[fe.ut].walk * eager;
                        friend_push = fe.ranks.max(1.0) * eager * (1.0 - 0.6 * fe.fatigue);
                        // the eager men close up the share of the slack that is theirs to fill:
                        // the rest of the friend halts at its station
                        if v > 0.0 && self.els[i].packed < eager {
                            let e = &mut self.els[i];
                            e.packed = (e.packed + v * dt / slack).min(eager);
                            e.packed_in = true;
                        } else if v > 0.0 {
                            self.els[i].packed_in = true;
                        }
                    }
                }
            }
            // the press opens again only as fast as the men have room to move: fugitives as they
            // get away (their own pace, ~0 when hemmed in), a formed body at a walk when nothing
            // holds it -- not while it is held on two faces or with no room behind it
            if !self.els[i].packed_in && self.els[i].packed > 0.0 {
                let e = &self.els[i];
                let v = if fleeing {
                    e.vel.len()
                } else {
                    let pinned = faces >= 2 || front.map(|o| !self.room_behind(i, o)).unwrap_or(false);
                    if pinned { 0.0 } else { self.reg.unit_types[e.ut].walk }
                };
                let e = &mut self.els[i];
                e.packed = (e.packed - v * dt / slack).max(0.0);
            }
            self.els[i].packed_in = false;
            let e = &self.els[i];
            let p = e.packed.clamp(0.0, 1.0);
            if p <= 0.0 {
                continue;
            }
            // files under load: the whole body when enclosed or a mass of fugitives hemmed in, else
            // the share of its front held by the enemy
            let share = if fleeing || faces >= 2 { 1.0 } else { e.engaged_share.clamp(0.0, 1.0) };
            if share <= 0.0 {
                continue;
            }
            let t = &self.tun;
            let ut = &self.reg.unit_types[e.ut];
            let ranks = e.ranks.max(1.0);
            let files = e.men / ranks;
            // he tolerates more when he can brace and push back (the share with room, 1 - p)
            let tol = t.press_tol_n + (t.press_tol_push_n - t.press_tol_n) * (1.0 - p);
            let h1 = 1.0 / t.press_fatal_min.max(0.01);
            let h2 = 1.0 / t.press_acute_min.max(0.01);
            let hazard = |l: f32| -> f32 {
                if l <= tol {
                    0.0
                } else if l <= t.press_fatal_n {
                    h1 * (l - tol) / (t.press_fatal_n - tol).max(1.0)
                } else {
                    h1 + (h2 - h1) * (l - t.press_fatal_n) / (t.press_acute_n - t.press_fatal_n).max(1.0)
                }
            };
            // The men who push on the file: the friend's pressing ranks (above), and a crowd of
            // fugitives hemmed in, every man pushing to get out (panic; Fruin, armour_breathing_
            // press.md 2a). A formed body's own ranks brace on their feet and transmit the shove
            // with the engine's diminishing law (depth_k), which never approaches a crushing load.
            // Each man pushes press_force_n, less as he tires (the engine's exhaustion law of blows).
            let own = if fleeing { 1.0 - 0.6 * e.fatigue } else { 0.0 };
            // packed, the men's feet are carried and the pushes add down the file (Fruin's domino of
            // leaning bodies: 3 persons 609 N, 5 persons 3430 N); with room the men brace and it
            // does not (x packed). No crowd load in the sources exceeds the acute 6227 N (Hopkins;
            // bent railings > 4500 N, Still): the load saturates there. The men who die are those
            // against the obstacle -- the enemy's front, or the press they are driven into: the
            // dead of crowd crushes lie at the barrier, and at Agincourt in heaps along the line
            // of contact (Gesta c.13) -- the front rank, whose place the next man then takes.
            let n = own * (ranks - 1.0) + friend_push;
            let load = (p * t.press_force_n * n).min(t.press_acute_n);
            let h_sum = hazard(load);
            if h_sum <= 0.0 {
                continue;
            }
            // breathing: demand over capacity -- a tired man is short of breath already, and armour
            // and a closed helm restrict the chest (Askew et al. 2011)
            let demand = 1.0 + e.fatigue_front();
            let capacity = 1.0 - t.press_vent * (ut.load_kg / t.press_harness_kg.max(1.0)).min(1.0);
            let cas = files * share * h_sum * demand / capacity.max(0.1) * dt / 60.0;
            let mut rng = self.rng(i as u64 * 7919, 0xC2054);
            let c = rng.poisson(cas).min(e.men);
            if c > 0.0 {
                if let Some(n) = crate::dbg_env("BSIM_DEBUG_PRESS") {
                    if self.els[i].name == n || n == "*" {
                        eprintln!("press t={:.0} {} men={:.0} packed={:.2} faces={} share={:.2} ranks={:.0}+{:.0} h={:.2} cas={} fl={}", self.t, self.els[i].name, self.els[i].men, p, faces, share, ranks, friend_push, h_sum, c, fleeing as u8);
                    }
                }
                self.cas_band = 1;
                self.casualties(i, c, Cause::Crush, 1.0);
                self.cas_band = 0;
            }
        }
    }

    fn engaged_men(&self, ei: usize, w: f32, asp: Aspect) -> f32 {
        let e = &self.els[ei];
        let f = &self.reg.formations[e.form];
        match e.kind {
            Kind::Elephant | Kind::Chariot | Kind::Artillery | Kind::Engine => {
                let crew = self.reg.unit_types[e.ut].crew.max(self.reg.unit_types[e.ut].crew_per_gun).max(1.0);
                let units = (e.men / crew).max(1.0);
                let frac = (w / e.width.max(1.0)).min(1.0);
                return units * frac * crew.min(4.0);
            }
            _ => {}
        }
        let ranks = e.ranks.max(1.0);
        let fr = f.melee_ranks.min(ranks);
        let men = e.men;
        // (strike_room_k) the files that can strike: one per the room the weapon needs, where the
        // body is drawn closer than that (Polybius 18.30.6-8, 3.114.3)
        let sw = self.strike_file_w(ei);
        let v = match (asp, f.all_round) {
            (_, true) => (w / sw) * fr.min(2.0),
            // gaps in the front band not yet filled from the rear do not strike
            // the segments wheeled back to a flank no longer fight to the front (second front)
            (Aspect::Front, _) => (w / sw) * fr * self.front_fill(ei) * (1.0 - (e.turned[0] + e.turned[1]) / NSEG as f32).max(0.0),
            (Aspect::Flank, _) => (w / f.rank_d.max(0.5)).min(ranks) * 1.5,
            (Aspect::Rear, _) => (w / sw) * 0.5,
        };
        v.min(men)
    }

    /// (strike_room_k) Lateral metres per striking file of body `ei`: its formation's file width, or
    /// the room its men's weapon needs (UnitTypeDef::strike_w) where that is wider. At 0, file_w.
    fn strike_file_w(&self, ei: usize) -> f32 {
        let e = &self.els[ei];
        let fw = self.reg.formations[e.form].file_w;
        if self.tun.strike_room_k > 0.0 {
            fw.max(self.reg.unit_types[e.ut].strike_w.unwrap_or(0.0))
        } else {
            fw
        }
    }

    fn melee_pair(&mut self, a: usize, b: usize, asp_a: Aspect, asp_b: Aspect, hit_a: u8, hit_b: u8, w: f32, mut shares: [f32; 2]) {
        let dt = self.dt;
        let axis = (self.els[b].pos - self.els[a].pos).norm();
        // breach makes the broken side fight as if flanked
        let asp_a = if self.els[a].flank_hit_left > 0.0 && asp_a == Aspect::Front { Aspect::Flank } else { asp_a };
        let asp_b = if self.els[b].flank_hit_left > 0.0 && asp_b == Aspect::Front { Aspect::Flank } else { asp_b };
        // share of each body's front this contact engages; overlapping contacts cannot engage
        // more than the whole front (a maniple pressed by several syntagmata is one front)
        // experiment: a contact cannot be wider than the free front left on either body
        let fi = |x: Aspect| match x { Aspect::Front => 0usize, Aspect::Flank => 1, Aspect::Rear => 2 };
        let w = if self.tun.x_contact_cap > 0.0 {
            let face_w = |e: &Element, x: Aspect| if x == Aspect::Flank { e.depth.max(2.0) * 2.0 } else { e.width };
            let (ea_, eb_) = (&self.els[a], &self.els[b]);
            let fa = if self.tun.x_contact_cap >= 2.0 { (1.0 - ea_.x_eng[fi(asp_a)]).max(0.0) * face_w(ea_, asp_a) } else { (1.0 - ea_.engaged_share).max(0.0) * ea_.width };
            let fb = if self.tun.x_contact_cap >= 2.0 { (1.0 - eb_.x_eng[fi(asp_b)]).max(0.0) * face_w(eb_, asp_b) } else { (1.0 - eb_.engaged_share).max(0.0) * eb_.width };
            let wc = w.min(fa).min(fb);
            if self.tun.x_contact_cap >= 2.0 {
                let (wa, wb) = (face_w(&self.els[a], asp_a), face_w(&self.els[b], asp_b));
                self.els[a].x_eng[fi(asp_a)] += wc / wa.max(1.0);
                self.els[b].x_eng[fi(asp_b)] += wc / wb.max(1.0);
            }
            wc
        } else { w };
        if self.tun.x_contact_cap > 0.0 && w < 1.0 {
            return;
        }
        self.els[a].contact_w.push((b as u32, asp_a as u8, w));
        self.els[b].contact_w.push((a as u32, asp_b as u8, w));
        // A real exchange commits both fronts, even if neither scored an
        // impact or the charge was aimed at a neighbour. Pairs arrive in
        // index order, with positive width, outside lulls and standoffs.
        let fighting = !self.els[a].state.fleeing() && !self.els[b].state.fleeing();
        if self.tun.recharge_k > 0.0 && fighting && (self.els[a].kind == Kind::Infantry || self.els[b].kind == Kind::Infantry) {
            let began = self.melee_bouts.insert((a as u32, b as u32));
            if began && crate::dbg_env("BSIM_DEBUG_CHARGE") == Some("bouts") {
                eprintln!("bout t={:.0} pair={a},{b} begin width={w:.2}", self.t);
            }
        }
        // (recharge_k 2) Time spent fighting the same body cannot also be the lull
        // that readies another charge. Standoffs and lulls never reach melee_pair.
        for (k, (x, y)) in [(a, b), (b, a)].into_iter().enumerate() {
            let e = &mut self.els[x];
            if self.tun.recharge_k >= 2.0 && fighting && e.kind == Kind::Infantry
                && e.impact_tgt == y as u32 && self.t - e.impact_t < self.tun.bout_lull_s
            {
                e.impact_t = self.t;
            }
            if self.tun.x_contact_cap > 0.0 {
                shares[k] = shares[k].min(w / e.width.max(1.0));
            }
            e.engaged_share = (e.engaged_share + shares[k]).min(1.0);
        }
        // per-cell contacts: mark the segments of each body that this contact touches (frontal only)
        for (x, y, asp) in [(a, b, asp_a), (b, a, asp_b)] {
            if asp == Aspect::Front {
                self.mark_engaged(x, self.els[y].pos, w);
            }
        }
        self.pike_gap(a, b, asp_a, w);
        self.pike_gap(b, a, asp_b, w);
        let pa = self.melee_power(a, b, w, asp_a, asp_b, hit_a);
        let pb = self.melee_power(b, a, w, asp_b, asp_a, hit_b);
        // casualties
        let (bar_a, bdef_a) = self.behind_barrier(a, b);
        let (bar_b, bdef_b) = self.behind_barrier(b, a);
        let cas_b = pa.0 * self.casualty_mult(b, asp_b, hit_b) * dt / 60.0 / bdef_b;
        let cas_a = pb.0 * self.casualty_mult(a, asp_a, hit_a) * dt / 60.0 / bdef_a;
        // (safety_k) blows reach men who keep the safety distance only in the flurries
        let (cas_a, cas_b) = if self.tun.safety_k > 0.0 {
            (cas_a * self.standoff_duty(a, b, asp_a, hit_a), cas_b * self.standoff_duty(b, a, asp_b, hit_b))
        } else {
            (cas_a, cas_b)
        };
        // (respite_k) the share of the tick in which blows reached each body
        if self.tun.respite_k > 0.0 {
            for (y, o, asp_y, hit_y) in [(a, b, asp_a, hit_a), (b, a, asp_b, hit_b)] {
                let d = if self.tun.safety_k > 0.0 { self.standoff_duty(y, o, asp_y, hit_y) } else { 1.0 };
                let e = &mut self.els[y];
                e.blow_duty = e.blow_duty.max(d);
            }
        }
        if crate::dbg_env("BSIM_DEBUG_MTERMS").is_some() {
            for (y, x, asp_y, asp_x, hit_y, hit_x, p, bdef, cas) in [(b, a, asp_b, asp_a, hit_b, hit_a, pa.0, bdef_b, cas_b), (a, b, asp_a, asp_b, hit_a, hit_b, pb.0, bdef_a, cas_a)] {
                let tm = self.melee_terms(x, y, w, asp_x, asp_y, hit_x);
                let ey = &self.els[y];
                let fw = self.reg.formations[ey.form].file_w.max(0.5);
                let em = (w / fw * 2.0).min(ey.men);
                let duty = if self.tun.safety_k > 0.0 { self.standoff_duty(y, x, asp_y, hit_y) } else { 1.0 };
                let ts: Vec<String> = tm.iter().map(|v| format!("{:.5}", v)).collect();
                eprintln!("mt\t{:.0}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.3}\t{:.3}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.6}\t{}", self.t, ey.side, y, ey.name, ey.kind, asp_y, ey.state, hit_y.count_ones(), em, ey.men, ey.width, w, ey.ranks, ey.cohesion, p, self.casualty_mult(y, asp_y, hit_y), bdef, duty, cas, ts.join("\t"));
            }
        }
        let mut rng = self.rng(a as u64 * 131 + b as u64, 0x4E1EE);
        let ca = rng.poisson(cas_a);
        let cb = rng.poisson(cas_b);
        let fear_a = self.reg.unit_types[self.els[b].ut].terror;
        let fear_b = self.reg.unit_types[self.els[a].ut].terror;
        // instrumentation: engaged men = files in contact x 2 fighting ranks (melee_dynamics.md 9)
        for (x, c) in [(a, ca), (b, cb)] {
            let fw = self.reg.formations[self.els[x].form].file_w.max(0.5);
            let side = (self.els[x].side as usize).min(3);
            let formed = self.els[x].cohesion > 0.5;
            let st = &mut self.melee_stat[side];
            st[0] += (w / fw * 2.0).min(self.els[x].men) as f64 * dt as f64 / 60.0;
            st[1] += c as f64;
            if formed {
                st[2] += (w / fw * 2.0).min(self.els[x].men) as f64 * dt as f64 / 60.0;
                st[3] += c as f64;
            }
        }
        let band_of = |asp: Aspect| match asp {
            Aspect::Front => 1u8,
            Aspect::Flank => 3,
            Aspect::Rear => 2,
        };
        self.cas_band = band_of(asp_a);
        self.casualties(a, ca, Cause::Melee, fear_a);
        self.cas_band = band_of(asp_b);
        self.casualties(b, cb, Cause::Melee, fear_b);
        self.cas_band = 0;
        if !self.els[a].active() || !self.els[b].active() {
            return;
        }
        // envelopment: the unengaged overhang of a wider line wheels in on the enemy flank (Cannae curl)
        self.overhang_wrap(a, b, w, Some(&mut rng));
        self.overhang_wrap(b, a, w, Some(&mut rng));
        if !self.els[a].active() || !self.els[b].active() {
            return;
        }
        // pressure / push
        // the shove is decided by the total weight on each front, not pair by pair: one body pressed
        // by three gives ground even if it matches each singly (last tick's totals; this pair's own
        // values as the floor on the first tick of contact)
        let bal = self.tun.push_bal_k > 0.0;
        // (the balance contest uses each pair's pressure as it stands: `melee_power` already scales
        // it with the contact width, so a further discount by share would count frontage twice)
        let k = if bal { 0.0 } else { self.tun.push_share_k };
        let (fa, fb) = (pa.1 * (1.0 - k + k * shares[0]), pb.1 * (1.0 - k + k * shares[1]));
        self.els[b].press_recv += fa;
        self.els[a].press_recv += fb;
        self.els[a].press_out += fa;
        self.els[b].press_out += fb;
        let (on_b, on_a) = if self.tun.push_sum_k > 0.0 {
            (self.els[b].press_recv_prev.max(fa), self.els[a].press_recv_prev.max(fb))
        } else {
            (fa, fb)
        };
        let s = if bal {
            // Balance of each body's whole front: what all its contacts push onto it against what
            // it pushes onto all of them (last tick's totals; this pair as the floor). The `push_sum`
            // contest compared the pressure received by a with that received by b; when one wide
            // body faces two narrow ones, the wide one receives from both but each narrow one only
            // from its part of the wide one, so the wide body lost the shove even at greater weight
            // per metre (Marathon: 101 m taxeis against 54 m hazarabam blocks). Here a body pressed
            // by three gives ground only if the three together outweigh what it pushes back on
            // them (Polybius 3.113-115, the deepened legions at Cannae), and with a single pair
            // this reduces exactly to the pair contest (on_b - on_a)/(on_b + on_a).
            let bal_of = |e: &Element, pin: f32, pout: f32| {
                let (i, o) = (e.press_recv_prev.max(pin), e.press_out_prev.max(pout));
                (i - o) / (i + o).max(1e-3)
            };
            let ba = bal_of(&self.els[a], fb, fa);
            let bb = bal_of(&self.els[b], fa, fb);
            (0.5 * (bb - ba)).clamp(-1.0, 1.0)
        } else {
            (on_b - on_a) / (on_b + on_a).max(1e-3)
        };
        if let Some(n) = crate::dbg_env("BSIM_DEBUG_MELEE") {
            if self.els[a].name == n || self.els[b].name == n {
                eprintln!("melee t={:.0} bar {:.2}/{:.2} on_a {:.0} on_b {:.0} s {:.2} {} [{:?} coh {:.2} sh {:.2}] p=({:.1},{:.1}) vs {} [{:?} coh {:.2} sh {:.2}] p=({:.1},{:.1}) w {:.0}", self.t, bar_a, bar_b, on_a, on_b, s, self.els[a].name, asp_a, self.els[a].cohesion, shares[0], pa.0, pa.1, self.els[b].name, asp_b, self.els[b].cohesion, shares[1], pb.0, pb.1, w);
            }
        }
        // (press_k) A body held on one face and struck on its flank or rear is crowded in on itself
        // by that blow (Sabin JRS 2000 p.15: flank and rear attacks "crowded the victims in on one
        // another, removing their ability to re-establish the 'safety distance'"). The shove on a
        // flank or rear is not answered by the push of its own front, which faces the other way:
        // what packs it is this pair's own imbalance, at the speed of the push.
        if self.tun.press_k > 0.0 {
            for (x, asp_x, hx, sh, fin, fout) in [(a, asp_a, hit_a, shares[0], fb, fa), (b, asp_b, hit_b, shares[1], fa, fb)] {
                if asp_x == Aspect::Front || hx.count_ones() < 2 || self.els[x].kind != Kind::Infantry {
                    continue;
                }
                let local = (fin - fout) / (fin + fout).max(1e-3);
                if local > 0.0 {
                    let d = local * self.tun.push_speed * dt * 0.5 * sh.max(0.05);
                    let slack = self.press_slack(x);
                    let e = &mut self.els[x];
                    e.packed = (e.packed + d / slack).min(1.0);
                    e.packed_in = true;
                }
            }
        }
        let (loser, winner, mag) = if s < 0.0 { (a, b, -s) } else { (b, a, s) };
        // stakes between the two fronts take the shove: neither side can be pushed through them
        // (the holder is not driven back, nor does he drive the enemy back across his own stakes)
        let bar = bar_a.max(bar_b);
        let mag = mag * (1.0 - bar);
        let push = mag * self.tun.push_speed * dt;
        let wpos = self.els[winner].pos;
        self.deform(loser, wpos, w, push * 0.6);
        {
            // each contact acts on the share of the body's front it engages: four narrow enemy
            // blocks against one wide line are one push spread along it, not four whole-body pushes
            // a garrison behind walls cannot be shoved out of its position, only stormed
            let share = shares[if loser == a { 0 } else { 1 }] * (1.0 - 0.85 * self.terrain.fortified_at(self.els[loser].pos));
            let back = (self.els[loser].pos - wpos).norm();
            // Being driven back by an intact pike hedge is not being crushed: the points hold the
            // loser's front rank at arm's length, so it gives ground step by step instead of being
            // compressed into its own rear ranks (the Romans at Pydna fell back on the hill in
            // order, Plutarch 20; Livy 44.41). Disorder from pressure needs bodies pressing together.
            let held = self.held_off(winner, loser, if winner == a { asp_a } else { asp_b });
            let mut l_cramped: f32 = if self.room_behind(loser, winner) { 0.0 } else { 1.0 };
            // (pedem_k) held at the points with room behind, it is not shoved: it steps back
            let asp_l = if loser == a { asp_a } else { asp_b };
            let pedem = self.tun.pedem_k > 0.0 && held > 0.0 && l_cramped <= 0.0 && self.pedem_can(loser, asp_l);
            if pedem {
                self.pedem_referre(loser, winner, back);
            } else if !self.reg.formations[self.els[loser].form].all_round || mag > 0.5 {
                let d = back * push * 0.5 * share;
                // (press_k) ground the loser is driven but cannot give -- its own pressing ranks or
                // impassable ground behind it (room_behind), or a friend or an enemy body in the way
                // -- closes up its ranks instead (compression_crush.md 4)
                if self.tun.press_k > 0.0 && self.els[loser].kind == Kind::Infantry {
                    let want = d.len();
                    // held on two faces, it cannot slide away from either: the contact on the other
                    // face holds it, and a blow on the flank or rear crowds the files in on one
                    // another (Sabin JRS 2000 p.15: flank and rear attacks "crowded the victims in
                    // on one another, removing their ability to re-establish the 'safety distance'")
                    let held_two = (if loser == a { hit_a } else { hit_b }).count_ones() >= 2;
                    let free = if l_cramped > 0.0 || held_two { 0.0 } else { self.give_free(loser, back, want) };
                    // driven by an intact pike hedge the loser is held at the points' length, not
                    // pressed into its own ranks (the same (1 - 0.8 held) as its disorder below;
                    // Pydna, the Romans fell back in order, Plut. Aem. 20, Livy 44.41)
                    let blocked = (want - free).max(0.0) * (1.0 - 0.8 * held);
                    if blocked > 0.0 {
                        let slack = self.press_slack(loser);
                        let l = &mut self.els[loser];
                        l.packed = (l.packed + blocked / slack).min(1.0);
                        l.packed_in = true;
                    }
                }
                // (line_room_k) not into its own supports' ground: driven onto them it is crammed
                // against them (compression_crush.md), which is the `cramped` disorder below
                let d = if self.tun.line_room_k > 0.0 {
                    // (bend_k) blocked by a friend abreast, it gives ground along that friend's side
                    let (dir, free) = self.bend_step(loser, back, d.len());
                    if free < 0.5 * d.len() {
                        l_cramped = 1.0;
                    }
                    dir * free
                } else {
                    d
                };
                // (phys.rs) ground is given at the pace men can step back, no faster
                let want_d = d.len();
                let d = self.displace(loser, d, crate::phys::Cause::Push);
                if let Some(n) = crate::dbg_env("BSIM_DEBUG_GIVE") {
                    if self.els[loser].name.starts_with(&n[..]) {
                        eprintln!("give t={:.0} {} by {} mag {:.2} held {:.2} cramped {} want {:.3} got {:.3} share {:.2}", self.t, self.els[loser].name, self.els[winner].name, mag, held, l_cramped, want_d, d.len(), share);
                    }
                }
                let l = &mut self.els[loser];
                // ground given stays given: a holding body driven back holds where it now stands, it
                // does not walk forward again into the enemy -- that is how Hannibal's convex centre
                // became concave under the legions' pressure (Polybius 3.115; Sabin p. 7)
                if l.mode == Mode::Hold && self.tun.x_hold_anchor <= 0.0 {
                    l.goal += d;
                    l.slot += d;
                }
            }
            // Ground given with room behind is given in order -- men "stepped back gradually while
            // still facing the enemy" (Polybius 2.68-9 via Sabin p. 7); the Helvetii fell back a mile
            // and fought on (BG 1.25). Disorder from pressure needs bodies compressed into friends or
            // an obstacle behind them (compression_crush.md). `cramped` is that compression.
            let cramped = l_cramped.max(self.tun.give_ground_disorder);
            let l = &mut self.els[loser];
            let c0 = l.cohesion;
            // (push_order_k) foot that cannot give ground is packed (press_k above): that is its disorder
            let cramped = if self.tun.push_order_k > 0.0 && self.tun.press_k > 0.0 && l.kind == Kind::Infantry { 0.0 } else { cramped };
            l.cohesion = (l.cohesion - mag * self.tun.push_coh * dt / 60.0 * share * (1.0 - 0.8 * held) * cramped).max(0.0);
            l.coh_acc[1] += c0 - l.cohesion;
            // (pedem_k) a body stepping back from the points in its ranks is not being shoved
            let shoved = if pedem { 1.0 - held } else { 1.0 };
            l.push_tick = (l.push_tick + mag * share * shoved).min(1.0);
            if mag > 0.1 {
                l.beaten_t = self.t;
            }
        }
        if self.tun.push_ground_k > 0.0 || self.tun.push_ground_coh > 0.0 {
            // the ground this body has just given (its whole body moved back by push*0.5*share)
            let share = shares[if loser == a { 0 } else { 1 }] * (1.0 - 0.85 * self.terrain.fortified_at(self.els[loser].pos));
            let all_round = self.reg.formations[self.els[loser].form].all_round;
            let pinned = self.tun.push_ground_room > 0.0 && !self.room_behind(loser, winner);
            if (!all_round || mag > 0.5) && !pinned {
                let held = self.held_off(winner, loser, if winner == a { asp_a } else { asp_b });
                let exch = if loser == a { self.give_exchange(cas_a, cas_b) } else { self.give_exchange(cas_b, cas_a) };
                self.give_ground(loser, push * 0.5 * share, held, exch);
            }
        }
        // fatigue from fighting is the energy budget in physio.rs (engaged_share)
        // A bout lost face to face ends in a step back, not a rout. Sabin (JRS 90, 2000, pp. 14-15):
        // lines stood at a 'safety distance' of a few yards and surged into brief, local flurries of
        // hand-to-hand fighting; "the flurry of combat would end when one side got the worst of the
        // exchange, and its troops would step back to re-impose the 'safety distance' while
        // brandishing their weapons to deter immediate enemy pursuit". Battles so lasted hours
        // (Vegetius 3.9: two or three; Caesar BC 1.45-7: five at Ilerda) with victors rarely above
        // 5% dead. The break comes from a breach, a flank, the general's death, or accumulated loss
        // and fatigue (ibid. p. 15) -- not from one bout. A body taken in flank or rear, or breached,
        // cannot step back (Cannae: "killed where they stood", Polybius 3.116).
        {
            // Who gets the worse of a flurry is chance weighted by the pressure, not settled by it:
            // with `bout_luck` the side ahead on pressure by share s loses the bout with probability
            // (1 - s)/2 (near-even contests trade ground both ways; Sabin p. 14: flurries "local",
            // ending when "one side got the worst of the exchange"). 0 = always the side behind.
            let (loser, winner) = if self.tun.bout_luck > 0.0 && rng.chance((1.0 - mag) * 0.5 * self.tun.bout_luck) {
                (winner, loser)
            } else {
                (loser, winner)
            };
            let (le, we) = (&self.els[loser], &self.els[winner]);
            let asp_l = if loser == a { asp_a } else { asp_b };
            let foot = le.kind == Kind::Infantry && we.kind == Kind::Infantry;
            let free = asp_l == Aspect::Front && le.flank_hit_left <= 0.0 && le.breach_left <= 0.0 && !le.state.fleeing();
            // ... and only with room behind: a body with its own formed ranks pressing up close behind
            // cannot step back -- the Agincourt crush, the French "so tightly packed ... they could not
            // lift their arms" (compression_crush.md); Hdt 7.223 the Persians driven on from behind
            // a body holding behind its stakes keeps its place: the stakes are its safety distance
            // (both probes only when the rest allows a step back)
            if self.tun.engage_k > 0.0 {
                // (engage_k) instrumentation: clash pair-seconds by what keeps the bout from ending
                // in a step back [not foot on foot, loser not struck on its front, loser flanked or
                // breached, no room behind, behind a barrier, free to step back; sum of mag x dt]
                let r = if !foot {
                    0
                } else if asp_l != Aspect::Front {
                    1
                } else if !free {
                    2
                } else if !self.room_behind(loser, winner) {
                    3
                } else if self.behind_barrier(loser, winner).0 > 0.0 {
                    4
                } else {
                    5
                };
                self.eng_gate[r] += dt as f64;
                if r == 5 {
                    self.eng_gate[6] += (mag * dt) as f64;
                }
            }
            if foot && free && le.lull_left <= 0.0 && we.lull_left <= 0.0 && self.room_behind(loser, winner) && !(self.behind_barrier(loser, winner).0 > 0.0) {
                // the worse the exchange goes, the sooner it ends: mean bout ~1/(k*mag) min
                let p = (mag * self.tun.bout_end_k * dt / 60.0).min(0.9);
                if rng.chance(p) {
                    let back = (self.els[loser].pos - self.els[winner].pos).norm();
                    let anchor = self.tun.x_hold_anchor > 0.0;
                    if self.tun.push_ground_k > 0.0 || self.tun.push_ground_coh > 0.0 {
                        let held = self.held_off(winner, loser, if winner == a { asp_a } else { asp_b });
                        let exch = if loser == a { self.give_exchange(cas_a, cas_b) } else { self.give_exchange(cas_b, cas_a) };
                        self.give_ground(loser, self.tun.bout_step_m, held, exch);
                    }
                    for (x, d) in [(loser, self.tun.bout_step_m), (winner, 0.0)] {
                        // (line_room_k) the step back stops at the supports behind
                        let (dir, d) = if x == loser { self.bend_step(x, back, d) } else { (back, self.room_step(x, back, d)) };
                        self.displace_defer(x, dir * d, crate::phys::Cause::Bout);
                        let e = &mut self.els[x];
                        if self.tun.engage_k <= 0.0 {
                            e.lull_left = self.tun.bout_lull_s;
                        }
                        e.act = Act::Lull;
                        if e.mode == Mode::Hold && !anchor {
                            e.goal += back * d;
                            e.slot += back * d;
                        }
                    }
                    self.bouts += 1;
                    // (engage_k) the bout's end is the pair's step to the safety distance
                    if self.tun.engage_k > 0.0 {
                        self.engage_set(loser, winner, EngState::Standoff);
                    }
                }
            }
        }
        // Sabin pulse: both exhausted and neither winning -> lull, step apart
        let lf = self.tun.lull_fatigue;
        if self.els[a].fatigue_front() > lf && self.els[b].fatigue_front() > lf && mag < 0.3 {
            let away = axis;
            let engage = self.tun.engage_k > 0.0;
            // (engage_k) both step back to the same safety distance a lost bout re-imposes
            let step = if engage { 0.5 * self.tun.bout_step_m } else { 12.0 };
            for (x, dir) in [(a, -away), (b, away)] {
                let d = self.room_step(x, dir, step);
                self.displace_defer(x, dir * d, crate::phys::Cause::Lull);
                let e = &mut self.els[x];
                if !engage {
                    e.lull_left = 90.0;
                }
                e.act = Act::Lull;
            }
            if engage {
                self.engage_set(a, b, EngState::Standoff);
            }
            if self.tick % 20 == 0 {
                let (an, bn) = (self.els[a].name.clone(), self.els[b].name.clone());
                self.event("lull", -1, -1, a as i32, format!("{an} and {bn} draw apart, exhausted"));
            }
        }
        // cavalry does not stay in a static melee against formed infantry: recoil
        for (c, o) in [(a, b), (b, a)] {
            let ce = &self.els[c];
            let oe = &self.els[o];
            if ce.kind == Kind::Cavalry && oe.kind == Kind::Infantry && !oe.state.fleeing() && ce.charge_bonus < 0.1 {
                let winning = (c == winner) && mag > 0.35;
                if !winning {
                    let mut rng = self.rng(c as u64, 0x2EC011);
                    if rng.chance(0.25 * dt / 10.0) {
                        let retreat = self.start_mounted_recoil(c, o, 40.0);
                        let e = &mut self.els[c];
                        e.coh_acc[6] += e.cohesion.min(0.1);
                        e.cohesion = (e.cohesion - 0.1).max(0.0);
                        // (line_room_k >= 2) not into the ground of its own supports behind it
                        let d = if self.tun.line_room_k >= 2.0 { self.room_step(c, retreat, 10.0) } else { 10.0 };
                        self.displace_defer(c, retreat * d, crate::phys::Cause::Recoil);
                        // (refuse_*) a charge that came to grips and was thrown back by formed foot
                        // is a failed charge as much as a refusal (Courtrai, Waterloo)
                        let resist = self.reg.formations[self.els[o].form].cav_resist;
                        let so = self.steadiness(o);
                        self.note_failed_charge(c, o, resist, so);
                    }
                }
            }
        }
        // (cav_decide_k) horse against horse: decided in about a minute, one side turns
        if self.tun.cav_decide_k > 0.0 {
            self.cav_decide(a, b, pa.1, pb.1, w);
        }
        // (eleph_horse_k) horses in contact with an elephant draw off out of its reach
        if self.tun.eleph_horse_k > 0.0 {
            for (c, o) in [(a, b), (b, a)] {
                if self.els[c].active() && self.els[o].active() && self.els[c].kind == Kind::Cavalry && self.els[o].kind == Kind::Elephant {
                    self.horse_shy(c, o);
                }
            }
        }
    }

    /// (wheel_room_k) Whether mounted body `i` has room to wheel and face about: free ground beside
    /// it, on at least one flank, as wide as its own front. "Between each troop there must be a space
    /// equal in length to the front of a troop, so that there may be no difficulty in wheeling and
    /// facing round" (Polybius 12.18.3, Paton [V]). What closes a flank: any formed body (either side,
    /// foot or horse) standing beside it (overlapping its depth), or ground horse cannot cross. At
    /// Cannae the horse by the river, between the Aufidus and the legions: "there were none of the
    /// normal wheeling evolutions, but having once met they dismounted and fought man to man"
    /// (Polybius 3.115.2-3 [V]); "nullo circa ad euagandum relicto spatio hinc amnis, hinc peditum
    /// acies claudebant" (Livy 22.47.3 [V]).
    pub fn wheel_room(&self, i: usize) -> bool {
        let o = self.obb_of(i);
        let w = self.els[i].width.max(1.0);
        for dir in [-1.0f32, 1.0] {
            let edge = o.c + o.right * (dir * o.hw);
            // ground: probe out to one front's width
            let mut free = w;
            let mut d = 2.0;
            while d <= w {
                if self.terrain.move_cost(edge + o.right * (dir * d), Kind::Cavalry, false, true, self.env.wet) >= 99.0 {
                    free = d;
                    break;
                }
                d += 2.0;
            }
            // bodies beside it, overlapping its depth band
            self.grid.query_any(o.c, o.hw + w + 150.0, |k| {
                let k = k as usize;
                if k == i {
                    return false;
                }
                let f = &self.els[k];
                if !f.active() || f.state.fleeing() {
                    return false;
                }
                let fo = self.obb_of(k);
                let rel = fo.c - o.c;
                // the other body's half-extents along our right and forward axes
                let ext_r = fo.hw * fo.right.dot(o.right).abs() + fo.hd * fo.fwd.dot(o.right).abs();
                let ext_f = fo.hw * fo.right.dot(o.fwd).abs() + fo.hd * fo.fwd.dot(o.fwd).abs();
                if (rel.dot(o.fwd)).abs() > o.hd + ext_f {
                    return false;
                }
                let lat = rel.dot(o.right) * dir - o.hw - ext_r;
                if lat > -o.hw && lat < free {
                    free = lat.max(0.0);
                }
                false
            });
            if crate::dbg_env("BSIM_DEBUG_CAVDEC").is_some() {
                eprintln!("wheel t={:.0} {} dir={} w={:.0} free={:.0}", self.t, self.els[i].name, dir, w, free);
            }
            if free >= w {
                return true;
            }
        }
        false
    }

    /// (cav_decide_k) A melee between two mounted bodies is decided at the rate 1/cav_melee_s: the
    /// side with the smaller pressure in this contact (`melee_power`'s second term) turns and flies;
    /// the other may pursue by the ordinary pursuit rule. See Tuning::cav_decide_k for the sources.
    fn cav_decide(&mut self, a: usize, b: usize, p_a: f32, p_b: f32, w: f32) {
        let mounted = |k: Kind| matches!(k, Kind::Cavalry | Kind::Chariot);
        let (ea, eb) = (&self.els[a], &self.els[b]);
        if !mounted(ea.kind) || !mounted(eb.kind) || !ea.active() || !eb.active() || ea.state.fleeing() || eb.state.fleeing() {
            return;
        }
        let mut rng = self.rng(a as u64 * 977 + b as u64, 0xCA7DEC);
        let p = (self.dt / self.tun.cav_melee_s.max(self.dt)).min(1.0);
        if !rng.chance(p) {
            return;
        }
        let (wa, wb) = (p_a.max(1e-3), p_b.max(1e-3));
        // (cav_overlap_k) the files of the wider line beyond the other's front wheel onto its flank at the
        // shock and fight there as well (Warnery, Remarks on Cavalry, 1798)
        let (wa, wb) = if self.tun.cav_overlap_k > 0.0 { (wa + self.cav_overlap(a, b, wa, w), wb + self.cav_overlap(b, a, wb, w)) } else { (wa, wb) };
        // the side with less weight in the contact gives way, as the side behind on pressure loses a
        // bout on foot (bout_luck 0)
        let (l, w) = if wa < wb { (a, b) } else { (b, a) };
        // A losing command sworn to stand keeps fighting even with room to turn.
        if self.last_stand(l) {
            return;
        }
        // (wheel_room_k) the side that would give way cannot wheel and face about with no room on
        // either flank: it stands and the fight is fought out (Polybius 12.18.3, 3.115.2-3)
        if self.tun.wheel_room_k > 0.0 && !self.wheel_room(l) {
            return;
        }
        if crate::dbg_env("BSIM_DEBUG_CAVDEC").is_some() {
            let (ea, eb) = (&self.els[a], &self.els[b]);
            eprintln!("cavdec t={:.0} {} [m{:.0} M{:.2} C{:.2} q{:.2} w{:.0} {:?}] P={:.1} vs {} [m{:.0} M{:.2} C{:.2} q{:.2} w{:.0} {:?}] P={:.1} -> {} gives", self.t, ea.name, ea.men, ea.morale, ea.cohesion, ea.quality, ea.width, ea.state, wa, eb.name, eb.men, eb.morale, eb.cohesion, eb.quality, eb.width, eb.state, wb, self.els[l].name);
        }
        self.combat_rout(l);
        let (ln, wn) = (self.els[l].name.clone(), self.els[w].name.clone());
        self.event("cav_gives_way", self.els[l].side as i32, self.els[l].cmd as i32, l as i32, format!("{ln} gives way to {wn} in the horse fight and turns"));
        // whether the winner follows is the ordinary pursuit rule's (tactics: a fleeing enemy close
        // by, the pursuit doctrine and the body's orders), not decided here
    }

    /// (eleph_horse_k) Horses do not stand to an elephant: cavalry `c` charged by or touching
    /// elephant `o` draws off out of its reach when its horses can outrun the beast (run above the
    /// beast's, not blown); otherwise it is left to the break test and the melee. Tuning::eleph_horse_k.
    pub(crate) fn horse_shy(&mut self, c: usize, o: usize) -> bool {
        let (ec, eo) = (&self.els[c], &self.els[o]);
        if ec.state.fleeing() || ec.blown >= 0.8 {
            return false;
        }
        let (rc, ro) = (self.reg.unit_types[ec.ut].run, self.reg.unit_types[eo.ut].run);
        if rc <= ro {
            return false;
        }
        let away = (ec.pos - eo.pos).norm();
        // out of the beast's reach: the ground it covers at its run while the horses wheel off and
        // get away, a few hundred metres (its charge run, cavalry_charges.md 1)
        let goal = ec.pos + away * 200.0;
        let e = &mut self.els[c];
        e.evade_left = e.evade_left.max(30.0);
        e.goal = goal;
        e.act = Act::Evading;
        e.charge = None;
        // the beast does not run down horses that have got away: its charge on them is over
        let eo = &mut self.els[o];
        if eo.charge == Some(c as u32) {
            eo.charge = None;
            if eo.act == Act::Charging {
                eo.act = Act::Moving;
            }
        }
        true
    }

    /// (cav_overlap_k) The weight horse body `x` (weight `p` in the contact) adds in a horse fight with `y`
    /// by outflanking it: its files beyond y's front on either side, up to y's depth (the length of the
    /// flank they wheel onto), fighting as its engaged files do -- `p` per engaged metre of front.
    /// A side is not overlapped where x's own front there is held by another enemy, or where a friend of
    /// y stands within 30 m of its flank (overhang_wrap's tests). Warnery, Remarks on Cavalry (1798,
    /// archive.org remarks-on-cavalry-1798) [V]: 'The most simple manner of gaining an enemy's flank,
    /// is by extending the front, until it exceeds the length of that occupied by them, which is called
    /// outflanking'; Haddick's hussars 'outflanked ... at length by half a squadron', were 'fronted,
    /// charged, and dispersed'; 'a wing out flanked' among the accidents that overthrow the best horse.
    /// `w` is the contact's engaged width, the frontage `p` was reckoned over (melee_power): the
    /// pressure per metre is p / w, and the files beyond are at most x's width less w. (Before,
    /// the engaged width was re-derived from the centres and fell to 1 m when two squadrons met
    /// corner to corner, so p, reckoned over the contact's 2+ m, was multiplied up to 60-fold:
    /// Zama s1, Carthaginian horse 4 weight 857 against Italian horse 4's 14.)
    fn cav_overlap(&self, x: usize, y: usize, p: f32, w: f32) -> f32 {
        let (ex, ey) = (&self.els[x], &self.els[y]);
        let xo = self.obb_of(x);
        let (u, v) = xo.local(ey.pos);
        if v <= 0.0 {
            return 0.0;
        }
        let (hw, half_y) = (0.5 * ex.width, 0.5 * ey.width);
        let mut left = (u - half_y + hw).max(0.0);
        let mut right = (hw - (u + half_y)).max(0.0);
        for &(j, _) in &ex.contacts {
            let j = j as usize;
            if j == y || self.els[j].state.fleeing() {
                continue;
            }
            if xo.local(self.els[j].pos).0 < u {
                left = 0.0;
            } else {
                right = 0.0;
            }
        }
        let yo = self.obb_of(y);
        for (k, f) in self.els.iter().enumerate() {
            if k == y || f.side != ey.side || !f.active() || f.state.fleeing() || self.obb_of(k).gap(&yo) > 30.0 {
                continue;
            }
            if xo.local(f.pos).0 < u {
                left = 0.0;
            } else {
                right = 0.0;
            }
        }
        let beyond = (ex.width - w).max(0.0);
        if left + right > beyond {
            let k = beyond / (left + right);
            left *= k;
            right *= k;
        }
        p * (left.min(ey.depth) + right.min(ey.depth)) / w.max(1.0)
    }

    /// A pause in the blows does not withdraw files still beside the same opponent.
    fn hold_lap(&mut self, i: usize, j: usize) {
        if self.tun.lap_wheel_k <= 0.0 || !self.els[j].contacts.iter().any(|c| c.0 == i as u32)
            || self.obb_of(i).gap(&self.obb_of(j)) >= 2.5
        {
            return;
        }
        for (x, y) in [(i, j), (j, i)] {
            if self.els[x].lap_opponent.contains(&(y as u32)) {
                self.overhang_wrap(x, y, 0.0, None);
            }
        }
    }

    /// With no roll, only check which already wheeled wings can stay in place.
    fn overhang_wrap(&mut self, x: usize, y: usize, w: f32, rng: Option<&mut crate::rng::Rng>) {
        let ex = &self.els[x];
        let ey = &self.els[y];
        let fx = &self.reg.formations[ex.form];
        let fy = &self.reg.formations[ey.form];
        // (lap_wheel_k) foot only: a horse line's overlap is cav_overlap_k's (Warnery 1798)
        let lw = self.tun.lap_wheel_k > 0.0 && ex.kind == Kind::Infantry;
        if fx.all_round || fy.all_round || ex.state != MState::Steady && ex.state != MState::Shaken || ex.kind != ey.kind && ex.kind != Kind::Infantry && ex.kind != Kind::Cavalry {
            return;
        }
        // lateral overhang of x beyond y's extent, measured along x's frontage
        let xo = ex.obb();
        let (u, _) = xo.local(ey.pos);
        let half_y = ey.width * 0.5;
        let hw = ex.width * 0.5;
        let mut left = (u - half_y + hw).max(0.0); // x's files beyond y's left end
        let mut right = (hw - (u + half_y)).max(0.0); // ... beyond its right end
        // those files can only wheel in if that stretch of x's front is not itself engaged with
        // another enemy body (a flank covered by a neighbour cannot be enveloped)
        for &(j, _) in &ex.contacts {
            let j = j as usize;
            if j == y || self.els[j].state.fleeing() {
                continue;
            }
            let (uj, _) = xo.local(self.els[j].pos);
            if uj < u {
                left = 0.0;
            } else {
                right = 0.0;
            }
        }
        // (the survey below can only zero `left`/`right`, and the wrap needs an overhang of 8 m and
        // some drill and order: settle those first, from what is already known)
        if left + right < 8.0 || ex.width - w < 8.0 {
            return;
        }
        if !lw && ((ex.melee_s / 180.0).min(1.0) * ex.cohesion * (0.5 + 0.5 * ex.drill.min(1.2))).clamp(0.0, 1.0) <= 0.05 {
            return;
        }
        // nor can they wheel round a flank that rests on an adjacent friendly body of y
        // ((lap_wheel_k) judged instead by the ground the wheel needs, below: a neighbour 30 m off
        // leaves an interval a wing as deep as x can wheel into)
        if !lw {
            let yo = ey.obb();
            for (k, f) in self.els.iter().enumerate() {
                if left == 0.0 && right == 0.0 {
                    break;
                }
                if k == y || f.side != ey.side || !f.active() || f.state.fleeing() || yo.surely_clear_of(f.pos, f.width, f.depth, 30.0) || self.obb_of(k).gap(&yo) > 30.0 {
                    continue;
                }
                let (uf, _) = xo.local(f.pos);
                if uf < u {
                    left = 0.0;
                } else {
                    right = 0.0;
                }
            }
        }
        // (line_room_k >= 2) ... nor into ground where a formed body of x's own side stands: the
        // overhanging files wheel forward round y's flank into the ground beside it, as far as y's
        // depth; a friend already there (attacking that flank, or the next block of the line) holds
        // that ground and the files cannot curl through it
        if self.tun.line_room_k >= 2.0 && (left > 0.0 || right > 0.0) {
            let zone = |off: f32, len: f32| crate::geom::Obb::new(xo.c + xo.right * off + xo.fwd * (xo.hd + 0.5 * (ey.depth + 20.0)), ex.facing, len, ey.depth + 20.0);
            let zl = zone(u - half_y - 0.5 * left, left);
            let zr = zone(u + half_y + 0.5 * right, right);
            let mut nb: Vec<u32> = Vec::new();
            self.grid.query(ey.pos, ex.width + ey.width + ey.depth + 20.0, |k| nb.push(k));
            for k in nb {
                let k = k as usize;
                let f = &self.els[k];
                if k == x || f.side != ex.side || !f.fighting() || self.reg.formations[f.form].file_w >= 2.0 || !matches!(f.kind, Kind::Infantry | Kind::Cavalry) {
                    continue;
                }
                let fo = f.obb();
                if left > 0.0 && zl.gap(&fo) < 0.0 {
                    left = 0.0;
                }
                if right > 0.0 && zr.gap(&fo) < 0.0 {
                    right = 0.0;
                }
            }
        }
        // (lap_wheel_k) ... nor where the ground beside y's flank is impassable or held: the wing
        // wheels forward about y's front corner and its ranks stand along that flank, outward from
        // it as deep as x is (cliffs or the sea held against the flank leave no room: Hdt. 7.176,
        // 7.223; nor does a neighbouring block standing closer than that)
        if lw && (left > 0.0 || right > 0.0) {
            let yo = ey.obb();
            let mounted = ex.kind == Kind::Cavalry;
            let room = |s: f32, over: f32| {
                // y's flank on y's side s (+1 its right): from its front corner back along its depth
                let wide = ex.depth.max(1.0).min(over);
                let long = over.min(ey.depth.max(1.0));
                let corner = yo.c + yo.right * (s * yo.hw) + yo.fwd * yo.hd;
                let (nu, nv) = ((wide / 2.5).ceil() as usize + 1, (long / 2.5).ceil() as usize + 1);
                for a in 0..nu {
                    for b in 0..nv {
                        let p = corner + yo.right * (s * (0.5 + wide * a as f32 / (nu - 1).max(1) as f32)) - yo.fwd * (long * b as f32 / (nv - 1).max(1) as f32);
                        if !self.terrain.in_bounds(p) || self.terrain.move_cost(p, ex.kind, false, mounted, self.env.wet) >= 99.0 {
                            return false;
                        }
                        // ... and no other body (y's neighbour, a friend of x) stands on it
                        let mut held = false;
                        self.grid.query_centers(p, 200.0, |k| {
                            let k = k as usize;
                            let f = &self.els[k];
                            if !held && k != x && k != y && f.active() && f.men > 0.0 && !f.state.fleeing() && f.obb().contains(p) {
                                held = true;
                            }
                        });
                        if held {
                            return false;
                        }
                    }
                }
                true
            };
            // Project the attacker's right axis onto the defender's.
            let right_side = if xo.right.dot(yo.right) < 0.0 { -1.0 } else { 1.0 };
            if left > 0.0 && !room(-right_side, left) {
                left = 0.0;
            }
            if right > 0.0 && !room(right_side, right) {
                right = 0.0;
            }
        }
        let Some(rng) = rng else {
            let ex = &mut self.els[x];
            for (k, over) in [left, right].into_iter().enumerate() {
                if over > 0.0 && ex.lap_opponent[k] == y as u32 && ex.lap_wheel[k][1] > 0.0 {
                    ex.lap_hit[k] = true;
                }
            }
            return;
        };
        let overhang = (left + right).min(ex.width - w).max(0.0);
        if overhang < 8.0 {
            return;
        }
        // wrap develops over ~3 minutes of contact; needs drill & cohesion
        let wrap = if lw {
            // (lap_wheel_k) the wing wheels about y's front corner at a pace its order allows: a
            // quarter wheel in the same ~3 minutes at full order and drill, slower as it loses
            // order (the old form capped how far it ever got instead: a mass at cohesion 0.36 never
            // wheeled past a third, its files never reaching the flank, Thermopylae s1). The share
            // wrapped is the wheel's progress, side by side, weighted by each side's overhang.
            let rate = std::f32::consts::FRAC_PI_2 / 180.0 * (ex.cohesion * (0.5 + 0.5 * ex.drill.min(1.2))).clamp(0.0, 1.0);
            let (tot, dt) = (left + right, self.dt);
            let ex = &mut self.els[x];
            let mut frac = 0.0;
            for (k, (over, hinge)) in [(left, u - half_y), (right, u + half_y)].into_iter().enumerate() {
                if over <= 0.0 {
                    continue;
                }
                if ex.lap_opponent[k] != y as u32 {
                    if ex.lap_hit[k] {
                        continue;
                    }
                    ex.lap_opponent[k] = y as u32;
                    ex.lap_wheel[k][1] = 0.0;
                }
                if !ex.lap_hit[k] {
                    ex.lap_wheel[k][1] = (ex.lap_wheel[k][1] + rate * dt).min(std::f32::consts::FRAC_PI_2);
                    ex.lap_hit[k] = true;
                }
                ex.lap_wheel[k][0] = hinge;
                frac += over / tot * ex.lap_wheel[k][1] / std::f32::consts::FRAC_PI_2;
                if crate::dbg_env("BSIM_DEBUG_LAP").is_some() {
                    eprintln!("wheel t={:.0} {} side {} over {:.1} th {:.2}", self.t, ex.name, k, over, ex.lap_wheel[k][1]);
                }
            }
            frac
        } else {
            ((ex.melee_s / 180.0).min(1.0) * ex.cohesion * (0.5 + 0.5 * ex.drill.min(1.2))).clamp(0.0, 1.0)
        };
        let (ex, ey) = (&self.els[x], &self.els[y]);
        if wrap <= 0.05 {
            return;
        }
        let ux = &self.reg.unit_types[ex.ut];
        let fr = fx.melee_ranks.min(ex.ranks).max(1.0);
        let wrap_len = overhang.min(ey.depth + 20.0) * wrap;
        let men = (wrap_len / self.strike_file_w(x) * fr * 0.6).min(ex.men * 0.4);
        let q = 0.5 + 0.7 * ex.quality;
        let power = men * ux.melee * q * (1.0 - 0.6 * ex.fatigue_front()) * Self::morale_factor(ex.state) * self.tun.melee_mult;
        // (blow_fatigue_k) the measured fatigue factor in place of the design 1 - 0.6 x fatigue
        let power = if self.tun.blow_fatigue_k > 0.0 { power / (1.0 - 0.6 * ex.fatigue_front()).max(1e-3) * self.blow_fatigue(x) } else { power };
        let mult = 1.0 + (self.tun.flank_mult - 1.0) * fy.flank_exposure;
        let pen = self.blow_pen(x, y, Aspect::Flank);
        let cas = rng.poisson(power * mult * pen * self.dt / 60.0);
        let terror = ux.terror * 1.3;
        let (ey_depth, ey_width) = (ey.depth, ey.width);
        // curl the wings forward for visuals / geometry
        if !lw {
            let ex = &mut self.els[x];
            let segw = ex.width / NSEG as f32;
            let curl = -(wrap_len.min(ey_depth + 15.0));
            for k in 0..NSEG {
                let s0 = -ex.width * 0.5 + k as f32 * segw;
                let s1 = s0 + segw;
                if (left > 0.0 && s1 < u - half_y) || (right > 0.0 && s0 > u + half_y) {
                    // Reopening a wing does not instantly advance it by the
                    // entire depth reached during a previous encounter.
                    let step = ux.walk * self.dt;
                    ex.seg[k] = ex.seg[k].min(curl.max(ex.seg[k] - step));
                }
            }
        }
        let x_order = fighting_order(self.els[x].cohesion);
        let ey = &mut self.els[y];
        ey.threat_flank = ey.threat_flank.max(1);
        ey.wrap_men += men * x_order;
        ey.wrap_by.push((x as u32, men * x_order));
        // the rear is threatened only once the curling wings have actually reached round the whole
        // depth of the body; a deep column (Leuctra, 50 ranks) is not taken in rear by an overlap
        let _ = ey_width;
        if wrap_len >= ey_depth {
            ey.threat_flank = 2;
        }
        self.cas_band = 3;
        self.casualties(y, cas, Cause::Melee, terror);
        self.cas_band = 0;
    }

    /// (casualty-producing power, push pressure) for attacker x vs defender y.
    pub(crate) fn melee_power(&self, x: usize, y: usize, w: f32, asp_x: Aspect, asp_y: Aspect, hit_x: u8) -> (f32, f32) {
        let ex = &self.els[x];
        let ey = &self.els[y];
        let ux = &self.reg.unit_types[ex.ut];
        let uy = &self.reg.unit_types[ey.ut];
        let fx = &self.reg.formations[ex.form];
        let engaged = self.engaged_men(x, w, asp_x);
        let morale = Self::morale_factor(ex.state);
        // the men who fight are the front band: their fatigue, not the body's mean
        let fatigue = 1.0 - 0.6 * ex.fatigue_front();
        let fatigue = if self.tun.blow_fatigue_k > 0.0 { self.blow_fatigue(x) } else { fatigue };
        let coh = fighting_order(ex.cohesion);
        let q = (0.5 + 0.7 * ex.quality + 0.2 * ex.experience) * self.leadership(x);
        // crowding: pressed from several sides -> men can't use weapons
        let sides = hit_x.count_ones() as f32;
        // (press_k) the share of its fighting men with room between the ranks to strike, 1 - packed
        // (Tuning::press_k), instead of a constant per extra face: being taken on two faces crowds
        // men only as far as it closes up their ranks
        let crowd = if self.tun.press_k > 0.0 {
            if ex.kind == Kind::Infantry { 1.0 - ex.packed.clamp(0.0, 1.0) } else { 1.0 }
        } else {
            1.0 / (1.0 + 0.6 * (sides - 1.0).max(0.0))
        };
        // reach: long pikes keep shorter weapons at bay while the block is intact
        // The hedge protects in proportion to how intact the block is (Polybius 18.29-32); once its
        // order breaks up and swordsmen get inside the points, the long weapon becomes a liability.
        let mut reach = 1.0;
        if uy.reach - ux.reach > self.tun.reach_gap_m && asp_y == Aspect::Front && ey.breach_left <= 0.0 {
            let intact = files_intact(ey.cohesion);
            reach = 1.0 - (1.0 - self.tun.reach_penalty) * intact;
        }
        // (standoff_k) the shorter weapon held at the points stands at spear's length: the hedge
        // reaches it as little as it reaches the hedge (Livy 44.42.8; Plut. Aem. 20)
        // (rush_k) ... once it stands there: a body that came onto the points at the charge and has
        // not given ground before them since is inside their reach, and the hedge runs it through (Plut.
        // Aem. 20.2-3: the Paelignians thrust at the sarissae with their swords and were pierced
        // through shield and corslet; Livy 44.40.8: their first ranks cut down)
        let rushed = self.tun.rush_k > 0.0 && ey.rushed == Some(x as u32);
        let reach_pre = reach;
        if self.tun.standoff_k > 0.0 && ux.reach - uy.reach > self.tun.reach_gap_m && asp_x == Aspect::Front && asp_y == Aspect::Front && ex.breach_left <= 0.0 {
            let intact = files_intact(ex.cohesion);
            reach *= 1.0 - (1.0 - self.tun.reach_penalty) * intact;
        }
        // (rush_k) rushed in among the points: no standoff
        if rushed {
            reach = reach_pre;
        }
        if ux.reach - uy.reach > self.tun.reach_gap_m && (ex.cohesion < 0.5 || ex.breach_left > 0.0 || asp_x != Aspect::Front) {
            reach *= 0.45 + 0.55 * files_intact(ex.cohesion) * if ex.breach_left > 0.0 { 0.6 } else { 1.0 };
        }
        // slope: fighting uphill is hard
        let (slope, slope_p) = self.melee_slope(x, y);
        let bonus = self.tag_bonus(ex.ut, ey.ut, ey.state);
        let charge = 1.0 + ex.charge_bonus;
        // (steel_k) foot with firearms against foot: steel seldom crosses (du Picq; Muir)
        let steel = if self.tun.steel_k < 1.0 && ex.kind == Kind::Infantry && ey.kind == Kind::Infantry && self.has_firearm(x) { self.tun.steel_k } else { 1.0 };
        let mounted = |k: Kind| matches!(k, Kind::Cavalry | Kind::Chariot);
        // (cav_cav_k) horse against horse swirls rather than standing locked
        let steel = if mounted(ex.kind) && mounted(ey.kind) { steel * self.tun.cav_cav_k } else { steel };
        let blow = ux.melee;
        let power = steel * engaged * blow * q * coh * fatigue * morale * fx.melee_mult * bonus * charge * reach * slope * crowd * self.tun.melee_mult;
        let pen = self.blow_pen(x, y, asp_y);
        // pressure: depth matters for push formations; mass for horses/elephants
        let mass = match ex.kind {
            Kind::Cavalry => 1.6,
            Kind::Elephant => 6.0,
            Kind::Chariot => 2.5,
            _ => 1.0,
        };
        // depth helps the push with diminishing returns (rear ranks steady and shove the front), but
        // only through closed files: once the order breaks up the rear ranks' weight no longer
        // reaches the front (Polybius 18.31: a broken-up phalanx loses its whole effect)
        // (rear ranks faced about to meet a threat behind no longer lean on the front: Polybius 18.30)
        // Depth law (depth_k, depth_n0): the ranks that cannot strike "by the sheer pressure of their
        // bodily weight add to the force" (Polybius 18.30.4), with diminishing returns as the shove
        // is absorbed along the file (Ringelmann's group-pulling losses; Krentz and van Wees on how
        // little a single file can transmit). But the returns cannot saturate by 12 ranks: generals
        // who wanted to break a wing went to 25 (Delium, Thuc. 4.93.4), "very deep" (Nemea, Xen.
        // Hell. 4.2.18) and 50 (Leuctra, Xen. Hell. 6.4.12), against 8-12 opposite, and won their
        // sector each time -- at Leuctra against the best troops in Greece, "pushed back by the
        // mass" (6.4.14; Diod. 15.55.4). Whether the weight was a literal shove (Hanson, Luginbill)
        // or the staying power that kept the front from giving way (Krentz, van Wees, Goldsworthy;
        // Matthew, A Storm of Spears ch. 10, a compacted shove at the climax) the effect on who gives
        // ground is the same, so the saturation depth is set at the 16-rank standard of the tacticians
        // (Asclepiodotus 2; Polybius 18.30) instead of 4.
        // (lat_lean_k, lattice_k 3) the friend on its back found by the cells, not the box probe:
        // one whose cells stand closed up on this body's rear cells (lattice.rs lat_lean_ranks)
        let sup_ranks = if self.tun.lat_lean_k > 0.0 && fx.push_depth && asp_x == Aspect::Front && ex.kind == Kind::Infantry && self.lat_body(x) { self.lat_lean_ranks(x, y) } else { 0.0 };
        let depth_f = if fx.push_depth { 1.0 + self.tun.depth_k * (1.0 + (ex.ranks + sup_ranks).min(50.0) / self.tun.depth_n0).dln() * files_intact(ex.cohesion) * (1.0 - 0.5 * ex.turned_rear) } else { 1.0 };
        // (depth_phys_k) the shove as the files' summed leaning force: each man leans on the back of
        // the man before him and the pushes add down the file ("the domino effect of people leaning
        // against each other"), ~457 N a man (Fruin 1993: three men leaning and pushing 1,370 N),
        // until the front man carries what a chest bears, ~4,000 N (Fruin: 3,600-4,000 N at the bottom
        // of a pile; bent railings > 4,500 N; Kroll et al. 2017: 4,050 N for six broken ribs): beyond
        // n_sat = 4,000 / 457 = 8.8 ranks a deeper file adds nothing to the shove at the front. Relative
        // to the two fighting ranks' own push (push_men), through closed files only, as above.
        let depth_f = if self.tun.depth_phys_k > 0.0 && fx.push_depth {
            const LEAN_N: f32 = 1370.0 / 3.0;
            const CHEST_N: f32 = 4000.0;
            let n = (ex.ranks + sup_ranks).min(CHEST_N / LEAN_N);
            1.0 + (n / 2.0 - 1.0).max(0.0) * files_intact(ex.cohesion) * (1.0 - 0.5 * ex.turned_rear)
        } else {
            depth_f
        };
        let terr = self.ground_melee_def(ex.pos);
        // big shields and body armour are what let a front rank lean into the enemy and hold
        // (hoplite aspis vs wicker spara; Hanson, Krentz): protection weighs in the shoving match
        let armour = 0.6 + ux.protection.melee + 0.5 * ux.protection.shield;
        // (pack_push_k) packing takes the men's arm room (their blows, `power`), not their weight:
        // a front pressed from behind leans on the enemy all the harder (compression_crush.md 4: the
        // packed defender's kill-back falls; Fruin: the forces add down the file)
        let crowd_p = if self.tun.pack_push_k > 0.0 { 1.0 } else { crowd };
        // (push_files_k) in the shove the ranks behind the two in contact count once, by the depth
        // law: a pike phalanx's 3rd-5th ranks strike with their projecting points (Polybius
        // 18.29.2-30.1), so they are in `engaged` for the blows, but in the push they are part of
        // the weight of the files behind the front ("the rest ... press forward with the weight of
        // their bodies", 18.30.4), which depth_f already counts. Engaged men for the push are the
        // files in contact x 2 fighting ranks (melee_dynamics.md 9), as for every other formation.
        let push_men = if self.tun.push_files_k > 0.0 && fx.push_depth && asp_x == Aspect::Front && !fx.all_round {
            let fr = fx.melee_ranks.min(ex.ranks.max(1.0));
            engaged * (2.0 / fr.max(1e-3)).min(1.0)
        } else {
            engaged
        };
        // (press_once_k) the body's order counts once on each part of the weight it puts on the
        // front: the front band's own shove by its fighting order (fighting_order, as its blows),
        // the rear ranks' weight by how far the files are still closed to carry it (files_intact,
        // already in depth_f; Polybius 18.30.4, 18.31). The old product took the rear ranks'
        // weight through both, so the push fell with the square of a cramped body's disorder.
        // (nobay_k) no weight on the points: men without bayonets press a bayoneted front only where
        // its files are broken
        let nobay = 1.0 - self.nobay_held(x, y, asp_y);
        let pressure = nobay * if self.tun.press_once_k > 0.0 {
            push_men * q * (coh + (depth_f - 1.0)) * fatigue * morale * mass * armour * charge * crowd_p * slope_p * terr * fx.melee_mult.sqrt()
        } else {
            push_men * q * coh * fatigue * morale * mass * depth_f * armour * charge * crowd_p * slope_p * terr * fx.melee_mult.sqrt()
        };
        (power * pen, pressure)
    }

    /// The leader-risk rule's armour factor for a leader of command `ci` standing with body `ti` when
    /// it takes a loss of `cause`: defeat_prob(pen, his protection) / defeat_prob(pen, the body's)
    /// (<= 1), pen the penetration of the blow (`hit_pen`, set by apply_hit; with lead_harness_k the
    /// hardest-hitting formed enemy in contact for hand-to-hand losses). 1 when no pen is known.
    pub fn leader_armour(&self, ci: usize, ti: usize, cause: Cause) -> f32 {
        let hit_pen = if self.hit_pen < 0.0 && self.tun.lead_harness_k > 0.0 && matches!(cause, Cause::Melee | Cause::Impact) {
            self.els[ti].contacts.iter().map(|c| &self.els[c.0 as usize]).filter(|o| !o.state.fleeing()).map(|o| self.reg.unit_types[o.ut].melee_pen).fold(-1.0f32, f32::max)
        } else {
            self.hit_pen
        };
        if hit_pen >= 0.0 && matches!(cause, Cause::Melee | Cause::Impact | Cause::Fire) {
            let melee = cause != Cause::Fire;
            let pr = |p: &crate::data::Protection| if melee { (p.melee + 0.5 * p.shield).min(0.97) } else { (p.missile + p.shield).min(0.97) };
            let mine = if self.tun.lead_harness_k >= 2.0 {
                // (lead_harness_k 2) the best harness of his army, not only of his own command
                let sd = self.cmds[ci].side;
                self.els.iter().filter(|e| e.side == sd).map(|e| pr(&self.reg.unit_types[e.ut].protection)).fold(0.0f32, f32::max)
            } else {
                self.cmds[ci].all_elements.iter().map(|&e| pr(&self.reg.unit_types[self.els[e].ut].protection)).fold(0.0f32, f32::max)
            };
            let theirs = pr(&self.reg.unit_types[self.els[ti].ut].protection);
            let dt = defeat_prob(hit_pen, theirs);
            if dt > 1e-4 && mine > theirs { (defeat_prob(hit_pen, mine) / dt).min(1.0) } else { 1.0 }
        } else {
            1.0
        }
    }

    /// The ground's slope in the melee of striker x on y: (factor on x's blows, factor on x's shove).
    /// Old (slope_phys_k 0): both 1 + 2 dz/dist between the two bodies' centres, clamped 0.7-1.3 (no
    /// source; constants_audit X-14, rates_audit X16).
    /// (slope_phys_k) 1 = the shove of a file of men on a grade is its leaning push plus or minus the
    /// share of their weight along the ground: each man leans ~457 N into the man before him (Fruin
    /// 1993: three men leaning and pushing 1,370 N; the depth_phys_k figure) and carries his body
    /// (physio MAN_KG 65 kg) and his load (the type's load_kg) of which m g sin(theta) acts down the
    /// slope, so pushing uphill takes that much off each man's push and downhill adds it: shove x
    /// max(0, 1 + (MAN_KG + load) g sin(theta) / 457 N), theta the grade between the two bodies'
    /// centres. A file's push and its weight both add rank by rank, so the factor holds for any depth.
    /// No figure gives a horse's push on a grade: horse, beasts and cars are taken to push with the same
    /// share of their weight as the man (the factor reads the man's 65 kg + load, i.e. 1.4-2 x sin theta
    /// for 15-40 kg), as the old law also treated every kind alike. The blows are not scaled:
    /// the sources say only that the higher side has the advantage (Vegetius 3.13), and give no size;
    /// the run-in down a slope goes through the charge. constants_audit.md X-14.
    pub fn melee_slope(&self, x: usize, y: usize) -> (f32, f32) {
        let (ex, ey) = (&self.els[x], &self.els[y]);
        let dz = self.terrain.elev_at(ex.pos) - self.terrain.elev_at(ey.pos);
        if self.tun.slope_phys_k <= 0.0 {
            let dist = ex.pos.dist(ey.pos).max(5.0);
            let s = (1.0 + 2.0 * (dz / dist)).clamp(0.7, 1.3);
            return (s, s);
        }
        const LEAN_N: f32 = 1370.0 / 3.0;
        const G: f32 = 9.81;
        let run = ex.pos.dist(ey.pos);
        let sin_t = dz / (run * run + dz * dz).sqrt().max(1e-3);
        let kg = crate::physio::MAN_KG + self.reg.unit_types[ex.ut].load_kg;
        (1.0, (1.0 + kg * G * sin_t / LEAN_N).max(0.0))
    }

    /// (BSIM_DEBUG_MTERMS) The factors of `melee_power`'s blow term for striker x on y, in order:
    /// engaged, blow, q, coh, fatigue, morale, form melee_mult, bonus, charge, reach, slope, crowd,
    /// steel, tuning melee_mult, pen. Their product is `melee_power(..).0`.
    pub(crate) fn melee_terms(&self, x: usize, y: usize, w: f32, asp_x: Aspect, asp_y: Aspect, hit_x: u8) -> [f32; 15] {
        let ex = &self.els[x];
        let ey = &self.els[y];
        let ux = &self.reg.unit_types[ex.ut];
        let uy = &self.reg.unit_types[ey.ut];
        let fx = &self.reg.formations[ex.form];
        let engaged = self.engaged_men(x, w, asp_x);
        let morale = Self::morale_factor(ex.state);
        let fatigue = 1.0 - 0.6 * ex.fatigue_front();
        let fatigue = if self.tun.blow_fatigue_k > 0.0 { self.blow_fatigue(x) } else { fatigue };
        let coh = fighting_order(ex.cohesion);
        let q = (0.5 + 0.7 * ex.quality + 0.2 * ex.experience) * self.leadership(x);
        let sides = hit_x.count_ones() as f32;
        let crowd = if self.tun.press_k > 0.0 {
            if ex.kind == Kind::Infantry { 1.0 - ex.packed.clamp(0.0, 1.0) } else { 1.0 }
        } else {
            1.0 / (1.0 + 0.6 * (sides - 1.0).max(0.0))
        };
        let mut reach = 1.0;
        if uy.reach - ux.reach > self.tun.reach_gap_m && asp_y == Aspect::Front && ey.breach_left <= 0.0 {
            reach = 1.0 - (1.0 - self.tun.reach_penalty) * files_intact(ey.cohesion);
        }
        // (rush_k) ... once it stands there: a body that came onto the points at the charge and has
        // not given ground before them since is inside their reach, and the hedge runs it through (Plut.
        // Aem. 20.2-3: the Paelignians thrust at the sarissae with their swords and were pierced
        // through shield and corslet; Livy 44.40.8: their first ranks cut down)
        let rushed = self.tun.rush_k > 0.0 && ey.rushed == Some(x as u32);
        let reach_pre = reach;
        if self.tun.standoff_k > 0.0 && ux.reach - uy.reach > self.tun.reach_gap_m && asp_x == Aspect::Front && asp_y == Aspect::Front && ex.breach_left <= 0.0 {
            reach *= 1.0 - (1.0 - self.tun.reach_penalty) * files_intact(ex.cohesion);
        }
        // (rush_k) rushed in among the points: no standoff
        if rushed {
            reach = reach_pre;
        }
        if ux.reach - uy.reach > self.tun.reach_gap_m && (ex.cohesion < 0.5 || ex.breach_left > 0.0 || asp_x != Aspect::Front) {
            reach *= 0.45 + 0.55 * files_intact(ex.cohesion) * if ex.breach_left > 0.0 { 0.6 } else { 1.0 };
        }
        let slope = self.melee_slope(x, y).0;
        let bonus = self.tag_bonus(ex.ut, ey.ut, ey.state);
        let charge = 1.0 + ex.charge_bonus;
        let steel = if self.tun.steel_k < 1.0 && ex.kind == Kind::Infantry && ey.kind == Kind::Infantry && self.has_firearm(x) { self.tun.steel_k } else { 1.0 };
        let mounted = |k: Kind| matches!(k, Kind::Cavalry | Kind::Chariot);
        let steel = if mounted(ex.kind) && mounted(ey.kind) { steel * self.tun.cav_cav_k } else { steel };
        let blow = ux.melee;
        let pen = self.blow_pen(x, y, asp_y);
        [engaged, blow, q, coh, fatigue, morale, fx.melee_mult, bonus, charge, reach, slope, crowd, steel, self.tun.melee_mult, pen]
    }

    /// (safety_k) Share of the contact time in which blows reach body `y` (foot against foot), struck
    /// by `o` on face `asp_y`: see Tuning::safety_k. A body that can keep the safety distance --
    /// struck on its front only, files closed, ranks not packed, not breached and with room to step
    /// back -- is reached only in the flurries (share `safety_duty`); the share of it that cannot
    /// (files broken up, packed, held on two faces, flank or rear, breached, no room behind) is
    /// struck the whole time.
    pub(crate) fn standoff_duty(&self, y: usize, o: usize, asp_y: Aspect, hit_y: u8) -> f32 {
        let (ey, eo) = (&self.els[y], &self.els[o]);
        if ey.kind != Kind::Infantry || eo.kind != Kind::Infantry || ey.state.fleeing() {
            return 1.0;
        }
        let f = self.tun.safety_duty.clamp(0.0, 1.0);
        let face = asp_y == Aspect::Front && hit_y.count_ones() <= 1 && ey.breach_left <= 0.0 && ey.flank_hit_left <= 0.0;
        let room = face && self.room_behind(y, o);
        let safe = if room { files_intact(ey.cohesion) * (1.0 - ey.packed.clamp(0.0, 1.0)) } else { 0.0 };
        if !room {
            return 1.0;
        }
        f + (1.0 - f) * (1.0 - safe)
    }

    fn casualty_mult(&self, y: usize, asp_y: Aspect, hit_y: u8) -> f32 {
        let ey = &self.els[y];
        let fy = &self.reg.formations[ey.form];
        let terr = self.ground_melee_def(ey.pos);
        let mut m = 1.0 / (fy.melee_def.max(0.2) * terr);
        if !fy.all_round {
            m *= match asp_y {
                Aspect::Front => 1.0,
                Aspect::Flank => 1.0 + (self.tun.flank_mult - 1.0) * fy.flank_exposure,
                Aspect::Rear => 1.0 + (self.tun.rear_mult - 1.0) * fy.rear_exposure,
            };
            // shield on the left: the right flank is the naked side
            if asp_y == Aspect::Flank && fy.shield_side < 0.0 {
                m *= 1.15;
            }
        }
        // surrounded men cannot defend themselves (Cannae)
        let sides = hit_y.count_ones() as f32;
        m *= 1.0 + 0.5 * (sides - 1.0).max(0.0);
        if ey.form_left > 0.0 {
            m *= 1.4;
        }
        m
    }

    /// The blow that falls on a foot body at the moment it breaks in hand contact (collapse_file_k).
    pub fn collapse_hit(&mut self, i: usize) {
        if self.tun.collapse_file_k > 0.0 {
            self.collapse_files(i);
        }
    }

    /// (collapse_file_k) The men cut down where a foot body breaks in hand contact: per file in
    /// contact with a formed enemy, at most its fighting ranks. See Tuning::collapse_file_k.
    fn collapse_files(&mut self, i: usize) {
        let e = &self.els[i];
        if !e.active() || e.kind != Kind::Infantry || e.men <= 0.0 {
            return;
        }
        let me = e.obb();
        let (side, width) = (e.side, e.width.max(1.0));
        let fi = &self.reg.formations[e.form];
        let (file_w, fr) = (fi.file_w.max(0.3), fi.melee_ranks.min(e.ranks).max(1.0));
        let mut close: Vec<usize> = Vec::new();
        self.grid.query(e.pos, me.radius() + 60.0, |j| close.push(j as usize));
        let gun_i = self.has_firearm(i);
        let mut cover = 0.0f32;
        let mut steel = 1.0f32;
        for j in close {
            let o = &self.els[j];
            if o.side == side || !o.fighting() || o.kind == Kind::Artillery {
                continue;
            }
            let ob = self.obb_of(j);
            if me.gap(&ob) > MELEE_BREAK_GAP_M {
                continue;
            }
            // held at the points of an intact longer-weapon hedge, the loser stands beyond the
            // reach of its own blows and of the hedge's killing: it turns and is out of reach in a
            // stride (Pydna: "not more than 100" Romans fell, Livy 44.42.8)
            let held = self.held_off(j, i, crate::geom::aspect_obb(&ob, &me));
            cover += o.width * (1.0 - held);
            // bayonets on both sides: steel seldom crossed (steel_k), the line that broke ran
            // before the bayonets met
            if gun_i && self.has_firearm(j) {
                steel = steel.min(self.tun.steel_k);
            }
        }
        if cover <= 0.0 {
            return;
        }
        let files = (cover.min(width) / file_w).min(e.men / fr.max(1.0));
        let kill = 0.45;
        let cas = (self.tun.collapse_file_k * self.tun.collapse_file_dead / kill * files * steel).min(files * fr).min(e.men);
        let mut rng = self.rng(i as u64, 0xC011F);
        let c = rng.poisson(cas).min(self.els[i].men);
        if crate::dbg_env("BSIM_DEBUG_COLLAPSE").is_some() {
            eprintln!("collapse_files t={:.0} {} men={:.0} files={:.0} steel={:.2} cas={}", self.t, self.els[i].name, self.els[i].men, files, steel, c);
        }
        if c > 0.0 {
            self.kill_over = kill;
            self.cas_band = 1;
            self.casualties(i, c, Cause::Melee, 1.0);
            self.cas_band = 0;
            self.kill_over = -1.0;
        }
    }

    fn pursuit_hit(&mut self, p: usize, r: usize, hit_r: u8) {
        let cas = self.pursuit_cas(p, r, hit_r);
        self.pursuit_kill(p, r, cas);
    }

    /// Expected fugitives of body `r` cut down by pursuer `p` in one tick (see pursuit_hit).
    pub(crate) fn pursuit_cas(&self, p: usize, r: usize, hit_r: u8) -> f32 {
        let pe = &self.els[p];
        let pu = &self.reg.unit_types[pe.ut];
        let pf = &self.reg.formations[pe.form];
        let files = (pe.width.min(self.els[r].width) / pf.file_w).max(1.0);
        let engaged = (files * pf.melee_ranks.min(pe.ranks)).min(pe.men);
        let surrounded = 1.0 + 0.7 * (hit_r.count_ones() as f32 - 1.0).max(0.0);
        let blown = 1.0 - 0.4 * pe.blown;
        engaged * pu.pursuit * self.tun.pursuit_mult * surrounded * blown * self.tag_bonus(pe.ut, self.els[r].ut, self.els[r].state) * self.dt / 60.0 * self.tun.pursuit_rate
    }

    /// Cut down a Poisson draw of `cas` expected fugitives of body `r` by pursuer `p`.
    pub(crate) fn pursuit_kill(&mut self, p: usize, r: usize, cas: f32) {
        let mut rng = self.rng(p as u64 * 31 + r as u64, 0x9A85);
        let c = rng.poisson(cas);
        if c > 0.0 && std::env::var("BSIM_DEBUG_PURSUIT").is_ok() {
            eprintln!("pursuit t={:.0} side={} {} -> {} [{:?} men {:.0}] cas={}", self.t, self.els[p].side, self.els[p].name, self.els[r].name, self.els[r].state, self.els[r].men, c);
        }
        // (surrender is decided in morale::surrender_phase, from the fugitives' situation)
        // (press_k) fugitives packed in where they stand, unable to run (packed), are cut down in
        // place: killed in the press, not in a pursuit (Polyb. 3.116, "killed where they stood")
        let p_in = if self.tun.press_k > 0.0 && self.els[r].kind == Kind::Infantry { self.els[r].packed.clamp(0.0, 1.0) } else { 0.0 };
        if p_in > 0.0 && c > 0.0 {
            // Classify the losses already drawn. A second Poisson draw clipped to
            // the first misses most packed losses when the mean per tick is small.
            // Cap before splitting so the first cause cannot take priority on overkill.
            let total = c.min(self.els[r].men);
            let mut packed = if p_in == 1.0 {
                total
            } else {
                (0..total as u32).filter(|_| rng.chance(p_in)).count() as f32
            };
            // Strength can be fractional after straggling. Give the remaining
            // fraction the same chance of being in the press as a whole man.
            if p_in < 1.0 && total.fract() > 0.0 && rng.chance(p_in) {
                packed += total.fract();
            }
            let free = total - packed;
            // casualties disperses any remnant below one. Book a fractional
            // second group first so it cannot disappear between the two calls.
            if free > 0.0 && free < 1.0 {
                self.casualties(r, free, Cause::Pursuit, 1.0);
            }
            if packed > 0.0 {
                self.cas_band = 3;
                self.casualties(r, packed, Cause::Melee, 1.0);
                self.cas_band = 0;
            }
            if free >= 1.0 {
                self.casualties(r, free, Cause::Pursuit, 1.0);
            }
        } else {
            self.casualties(r, c, Cause::Pursuit, 1.0);
        }
    }

    /// Share of the fugitives in contact that pursuer `p` can overtake:
    /// 1 - (fugitives' actual speed) / (pursuer's top speed). Top speed as in movement.rs: run, a
    /// mounted body at a walk once blown, foot pursuing at the fugitives' pace (foot_pursuit_k, 0.85
    /// run), slowed by fatigue. Fugitives pinned against an obstacle or enemy have speed ~0: all caught.
    pub(crate) fn pursuit_catch(&self, p: usize, r: usize) -> f32 {
        let pe = &self.els[p];
        let ut = &self.reg.unit_types[pe.ut];
        let mounted = matches!(pe.kind, Kind::Cavalry | Kind::Chariot | Kind::Elephant);
        let mut vmax = ut.run * (1.0 - 0.5 * pe.fatigue);
        if !mounted && self.tun.foot_pursuit_k > 0.0 {
            vmax = ut.run * 0.85 * (1.0 - 0.5 * pe.fatigue);
        }
        if mounted && pe.blown > 0.8 {
            vmax = vmax.min(ut.walk * 1.6);
        }
        let vr = self.els[r].vel.len();
        (1.0 - vr / vmax.max(0.3)).clamp(0.0, 1.0)
    }

    /// Whether body `i`'s men carry a firearm (steel_k).
    fn has_firearm(&self, i: usize) -> bool {
        self.reg.unit_weapons[self.els[i].ut].iter().any(|&(wi, _)| self.reg.weapons[wi].class == DamageClass::Ballistic)
    }

    /// Rampaging elephants trample whatever they touch, friend or foe.
    pub fn rampage_phase(&mut self) {
        let n = self.els.len();
        let mut touched = vec![false; if self.tun.eleph_amok_k > 0.0 { n } else { 0 }];
        for i in 0..n {
            if self.els[i].act != Act::Rampage || !self.els[i].active() {
                continue;
            }
            let obb = self.els[i].obb();
            let mut victims = vec![];
            self.grid.query(self.els[i].pos, obb.radius() + 10.0, |j| {
                victims.push(j as usize);
            });
            let beasts = self.weapon_count(i, 1.0);
            for j in victims {
                if j == i || !self.els[j].active() {
                    continue;
                }
                if obb.gap(&self.obb_of(j)) < 1.0 {
                    let cas = beasts * 1.5 * self.dt / 60.0;
                    let mut rng = self.rng(i as u64, j as u64 + 0xE1E);
                    let c = rng.poisson(cas);
                    self.casualties(j, c, Cause::Trample, 3.0);
                    // (reserve_foe_k) trampled by its own side's beast: no engagement with the enemy
                    if self.tun.reserve_foe_k > 0.0 && self.els[j].side == self.els[i].side {
                        self.els[j].cas_friend_tick += c;
                    }
                    if self.tun.eleph_amok_k > 0.0 {
                        let lost = self.amok_disorder(i, j, beasts);
                        touched[j] = true;
                        let v = &mut self.els[j];
                        v.trampled += lost;
                        v.coh_acc[7] += v.cohesion * lost.min(1.0);
                        v.cohesion = (v.cohesion * (1.0 - lost)).max(0.0);
                    } else {
                        let v = &mut self.els[j];
                        v.coh_acc[7] += v.cohesion.min(0.03 * self.dt);
                        v.cohesion = (v.cohesion - 0.03 * self.dt).max(0.0);
                    }
                }
            }
            // mahouts kill their maddened beasts (Livy's chisel)
            let mut rng = self.rng(i as u64, 0xC415E1);
            if rng.chance(0.12 * self.dt / 60.0) {
                let men = self.els[i].men;
                let crew = self.reg.unit_types[self.els[i].ut].crew.max(1.0);
                self.casualties(i, crew.min(men), Cause::Fire, 0.0);
            }
        }
        // (eleph_amok_k) out of the beasts' reach the trampled lanes close up as fast as the body
        // re-dresses its files (morale.rs: 0.06 x regen x (0.5 + drill/2) a minute); until then a
        // beast blundering back into the same lane finds it already broken
        let dtm = self.dt / 60.0;
        for (j, t) in touched.into_iter().enumerate() {
            let e = &self.els[j];
            if !t && e.trampled > 0.0 {
                let close = 0.06 * self.reg.formations[e.form].regen * (0.5 + e.drill * 0.5) * dtm;
                self.els[j].trampled = (e.trampled - close).max(0.0);
            }
        }
    }

    /// (eleph_amok_k) The share of body `j`'s order lost this tick to rampaging elephant body `i`
    /// (`beasts` animals). A maddened beast disorders the files it runs through, not the whole body:
    /// its lane is its own breadth (the 3 m element of `elephant_line`, phys.rs occ), and the beasts,
    /// a plethron apart (Arrian 5.15.5), meet `j` in the share of their line that `j`'s front spans,
    /// so the files they cross are f = beasts x elem_w / the wider of the two fronts (0.1 for a
    /// line at Arrian's interval). The lane is disordered as the beast runs through `j`'s depth at
    /// its run (rampage is pace 2, movement.rs): f x run / depth a second, and a lane once trampled
    /// is not trampled again (`trampled` stops at f; it closes up at the re-dressing rate once the
    /// beasts are out of it). Men who get out of the beast's way lose no order to it: a body in open
    /// order lets it through its intervals (Polybius 15.12.4, the beasts passed down the lanes at
    /// Zama; Livy 30.33.13-16, the velites ran back into them), and drilled close order (drill above
    /// the ordinary 1: files opened on the word, as for the chariots at Gaugamela, Arrian 3.13.6)
    /// that sees it come (on its front), is not locked in a fight and has ground to give steps out of
    /// its path (Arrian 5.17.6 [V]: "the Macedonians retired whenever they were assailed, for they
    /// rushed at the beasts in a more open space", and followed and shot at them as they turned).
    /// Bodies that cannot -- untrained, taken in flank or rear, "cooped up in a narrow space" with
    /// the beasts (Arrian 5.17.6-7), or locked in a fight -- have the lane trampled. Casualties stay
    /// with the trample term above.
    /// (eleph_crew_k) Share of the missiles striking elephant body `t` (beast and riders) that fall
    /// on its riders, by presented area as seen from `from`: the crew (`crew` per beast: driver on
    /// the neck, fighters in the tower) each show a seated man's upper body, 0.45 m x 0.9 m
    /// (firegeo::MAN width, half his height), against the beast's box (firegeo::ELEPHANT).
    pub(crate) fn crew_share(&self, t: usize, from: V2) -> f32 {
        let e = &self.els[t];
        let crew = self.reg.unit_types[e.ut].crew.max(1.0);
        let shot = (e.pos - from).norm();
        let fwd = V2::from_bearing(e.facing);
        let c = shot.dot(fwd).abs();
        let sn = (1.0 - c * c).max(0.0).sqrt();
        let b = crate::firegeo::ELEPHANT;
        let beast = (b.a_front * c + b.a_side * sn) * b.h;
        let riders = crew * crate::firegeo::MAN.a_front * 0.5 * crate::firegeo::MAN.h;
        (riders / beast.max(1.0)).clamp(0.0, 1.0)
    }

    fn amok_disorder(&self, i: usize, j: usize, beasts: f32) -> f32 {
        let (ei, ej) = (&self.els[i], &self.els[j]);
        let fi = &self.reg.formations[ei.form];
        let fj = &self.reg.formations[ej.form];
        let lane = if fi.elem_w > 0.0 { fi.elem_w } else { fi.file_w };
        let f = (beasts * lane / ei.width.max(ej.width).max(1.0)).clamp(0.0, 1.0);
        let left = (f - ej.trampled).max(0.0);
        if left <= 0.0 || !fj.formed_order() {
            return 0.0;
        }
        let away = (ej.pos - ei.pos).norm();
        let opens = self.els[j].drill > 1.0 && !ej.melee_any && self.line_aspect(j, i) == Aspect::Front && self.room_step(j, away, lane) >= 0.5 * lane;
        if opens {
            return 0.0;
        }
        let run = self.reg.unit_types[ei.ut].run;
        (f * run * self.dt / ej.depth.max(1.0)).min(left) * self.tun.eleph_amok_k.min(1.0)
    }
}

fn aspect_from(x: u8) -> Aspect {
    match x {
        1 => Aspect::Flank,
        2 => Aspect::Rear,
        _ => Aspect::Front,
    }
}

#[inline]
fn cas_dummy() {}

/// How far a body's files are still closed and dressed (0..1) at cohesion c: the pike hedge holds,
/// rear ranks' weight reaches the front. A sarissa phalanx on broken ground falls to ~0.3 cohesion,
/// where Polybius (18.31) calls it useless; ordinary good order is ~0.8 and above.
pub fn files_intact(c: f32) -> f32 {
    smoothstep(0.3, 0.8, c)
}

/// How much of a body's fighting power its order leaves it (cohesion^0.7): a crowd without order
/// cannot bring its weapons to bear together. Also weighs how dangerous a threatening body is.
pub fn fighting_order(c: f32) -> f32 {
    c.max(0.05).dpowf(0.7)
}

#[cfg(test)]
mod packed_pursuit {
    use super::*;

    fn fugitives(packed: f32) -> World {
        let mut w = World::from_json(include_str!("../../../scenarios/tests/flee_off_map.json")).unwrap();
        w.cmds[w.els[0].cmd].leader = None;
        w.els[0].state = MState::Routing;
        w.els[0].packed = packed;
        w
    }

    fn counts(w: &World) -> (f32, f32) {
        let report = &w.cas_cause[w.els[0].side as usize];
        (report[Cause::Melee as usize], report[Cause::Pursuit as usize])
    }

    #[test]
    fn endpoints_and_disabled_press_keep_the_same_seeded_total() {
        let mut free = fugitives(0.0);
        let mut packed = fugitives(1.0);
        let mut disabled = fugitives(1.0);
        disabled.tun.press_k = 0.0;
        for tick in 1..=512 {
            for w in [&mut free, &mut packed, &mut disabled] {
                w.tick = tick;
                w.pursuit_kill(1, 0, 0.125);
            }
            let total = 400.0 - free.els[0].men;
            assert_eq!(counts(&free), (0.0, total));
            assert_eq!(counts(&packed), (total, 0.0));
            assert_eq!(counts(&disabled), (0.0, total));
            assert_eq!(packed.els[0].killed, total);
            assert_eq!(packed.els[0].captured, 0.0);
        }
        assert!(free.els[0].captured > 0.0);
    }

    #[test]
    fn split_conserves_fractional_strength_even_on_overkill() {
        let mut w = fugitives(0.5);
        w.els[0].men = 1.25;
        let start = w.els[0].clone();
        let mut seen = [false; 4];
        for tick in 1..=128 {
            w.tick = tick;
            w.els[0] = start.clone();
            w.cas_cause[start.side as usize].fill(0.0);
            w.pursuit_kill(1, 0, 100.0);
            let (packed, free) = counts(&w);
            assert_eq!(packed + free, 1.25);
            assert_eq!(w.els[0].dispersed, 0.0);
            assert!((w.els[0].casualties() - 1.25).abs() < 1e-5);
            let i = [0.0, 0.25, 1.0, 1.25].iter().position(|&x| x == packed).unwrap();
            seen[i] = true;
        }
        assert!(seen.into_iter().all(|x| x));
    }

    #[test]
    fn packed_share_is_reproducible_across_runs_and_unbiased_at_short_ticks() {
        // Equal expected totals, split over many short or fewer long ticks.
        fn sample(dt: f32) -> (f32, f32) {
            let mut w = fugitives(0.4);
            w.els[0].men = 20_000.0;
            w.els[0].band = false;
            w.dt = dt;
            for tick in 1..=(65_536.0 / dt) as u64 {
                w.tick = tick;
                w.pursuit_kill(1, 0, 0.125 * dt);
            }
            let (packed, free) = counts(&w);
            let n = packed + free;
            assert_eq!(n, 20_000.0 - w.els[0].men);
            assert!((n - 8192.0).abs() < 550.0, "dt={dt}, total={n}");
            assert!((packed / n - 0.4).abs() < 0.03, "dt={dt}, packed={packed}, total={n}");
            (packed, free)
        }
        assert_eq!(sample(1.0), sample(1.0));
        sample(16.0);
    }
}
