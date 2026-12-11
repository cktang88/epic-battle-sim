//! Data-driven definitions: weapons, formations, unit types, terrain types.
//! Everything era-specific lives in JSON libraries (crates/sim/data/*.json),
//! so the same engine runs Thermopylae and Omaha Beach.
//!
//! Parameter provenance is documented in docs/research/*.md and docs/PARAMETERS.md.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Damage class determines which protection value applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageClass {
    /// Arrows, sling stones, javelins
    Missile,
    /// Musket/rifle/MG bullets, canister balls
    Ballistic,
    /// Shell fragments / blast
    Blast,
    /// Solid shot (smashes through files)
    Roundshot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FireMode {
    /// Aimed/volley direct fire at a formation (bows, muskets, rifles, MGs).
    Direct,
    /// Solid shot: casualties scale with files in the line of fire (depth) and ricochet.
    Roundshot,
    /// Shotgun-like cone (canister / grape). Hits per shot = pellets * p(range).
    Canister,
    /// Explosive shell: casualties = density * lethal area.
    Shell,
    /// Anti-armour: hits vs vehicles resolved against armour thickness.
    AntiTank,
}

fn one() -> f32 {
    1.0
}
fn zero() -> f32 {
    0.0
}
fn t() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub mode: FireMode,
    pub class: DamageClass,
    /// Max range (m)
    pub range: f32,
    #[serde(default)]
    pub min_range: f32,
    /// Sustained *battle* rate of fire, shots per weapon per minute (not drill-ground).
    pub rof: f32,
    /// Piecewise-linear P(hit | shot) vs a standing close-order target, by range (m).
    /// These are battlefield values (already degraded for stress, per Rowland/Hughes).
    pub p_hit: Vec<[f32; 2]>,
    /// P(casualty | hit) against an unprotected man.
    #[serde(default = "one")]
    pub lethality: f32,
    /// Penetration in 0..1 "protection units" (see sim::combat::defeat_prob).
    #[serde(default = "one")]
    pub pen: f32,
    /// (arrow_energy_k) Kinetic energy of the missile at release, J, as a [low, high] range (uniform).
    /// None = the `pen` against `protection` rule.
    #[serde(default)]
    pub arrow_j: Option<[f32; 2]>,
    /// (arrow_energy_k) Range over which the missile's energy falls by 1/e, m (drag). 0 = no loss.
    #[serde(default)]
    pub arrow_decay_m: f32,
    /// Armour penetration (mm RHA) by range, for AntiTank / vehicle guns.
    #[serde(default)]
    pub pen_mm: Vec<[f32; 2]>,
    /// Pellets per shot (canister) or effective lethal radius (m) for shells.
    #[serde(default)]
    pub pellets: f32,
    #[serde(default)]
    pub blast_radius: f32,
    /// Men per weapon (gun crew). 1 for personal weapons.
    #[serde(default = "one")]
    pub crew: f32,
    /// Rounds carried per weapon. 0 = unlimited.
    #[serde(default)]
    pub ammo: f32,
    /// Fires indirectly (no LOS needed if observer has LOS).
    #[serde(default)]
    pub indirect: bool,
    /// Can fire while moving (skirmishers, horse archers, MG on the move = false)
    #[serde(default)]
    pub fire_on_move: bool,
    /// Black-powder smoke produced per shot (arbitrary units; musket = 1).
    #[serde(default)]
    pub smoke: f32,
    /// Fraction of shots lost to misfire in heavy rain (flintlock ~0.5).
    #[serde(default)]
    pub rain_misfire: f32,
    /// The bow is drawn set on the ground (the Indian bow, as tall as the archer: Arrian, Indica
    /// 16.6): on slippery ground it can hardly be set, and the rate of shooting falls with the
    /// ground's wetness (Tuning::ground_rest_k).
    #[serde(default)]
    pub ground_rest: bool,
    /// Base dry misfire (flintlock ~0.15).
    #[serde(default)]
    pub misfire: f32,
    /// Suppression contributed per shot received (modern weapons are loud).
    #[serde(default = "one")]
    pub suppression: f32,
    /// Morale shock per casualty inflicted (artillery and cavalry are frightening).
    #[serde(default = "one")]
    pub fear: f32,
    /// Seconds to unlimber / set up before firing after moving.
    #[serde(default)]
    pub setup_s: f32,
    /// Multiplier on first shot after a pause (loaded, aimed, clear air). Muskets ~2, unsourced.
    /// Used only with Tuning first_care_k 0: the aim under command and the clear air are modelled
    /// elsewhere (controlled-volley accuracy, smoke), so the adopted engine no longer applies it.
    #[serde(default = "one")]
    pub first_volley: f32,
    /// Rifled barrel (rifle, rifle-musket, breech-loader): the tighter dispersion of
    /// firegeo::sigma_of. Was a match on "rifle"/"breech" in the weapon id.
    #[serde(default)]
    pub rifled: bool,
    /// The arm of trained marksmen (the riflemen's rifle, not the line's rifle-musket): their aimed
    /// fire picks out officers ("aim for the epaulettes"). Was a match on "rifle" and not "musket"
    /// in the weapon id.
    #[serde(default)]
    pub marksman: bool,
    /// Muzzle velocity (m/s), for the arc of the shot over friends (Tuning traj_k). 0 = flat.
    #[serde(default)]
    pub mv: f32,
    /// Can be shot at a high arc over friendly bodies in front (bows, slings): with Tuning
    /// mask_missile such fire still goes, at reduced effect; a flat-trajectory missile (crossbow,
    /// javelin, pilum, thrown axe, bolt engine) is blocked by friends on its line instead.
    #[serde(default)]
    pub lob: bool,
    /// Range (m) at which troops so armed open aimed fire (World::half_hit_range); 0 = derive (where p_hit halves).
    #[serde(default)]
    pub eff_range: f32,
    /// Roundshot: weight of the ball, kg (Tuning graze_k: its flight with drag gives the descent
    /// angle by range, sim::graze). 0 = unknown (the flat wet-ground ricochet factor instead).
    #[serde(default)]
    pub shot_kg: f32,
    /// Derived at resolve() from mv and shot_kg: (range m, tan of the descent at the first graze).
    #[serde(skip)]
    pub descent: Vec<[f32; 2]>,
}

impl WeaponDef {
    pub fn p_at(&self, r: f32) -> f32 {
        interp(&self.p_hit, r)
    }
    pub fn pen_mm_at(&self, r: f32) -> f32 {
        interp(&self.pen_mm, r)
    }
}

pub fn interp(table: &[[f32; 2]], x: f32) -> f32 {
    if table.is_empty() {
        return 0.0;
    }
    if x <= table[0][0] {
        return table[0][1];
    }
    for w in table.windows(2) {
        let (a, b) = (w[0], w[1]);
        if x <= b[0] {
            let t = (x - a[0]) / (b[0] - a[0]).max(1e-6);
            return a[1] + (b[1] - a[1]) * t;
        }
    }
    0.0
}

/// `interp` that holds the table's last value past its end (a time series: the weather goes on as
/// it was last given), where `interp` returns 0 there (a range table: nothing hits past its last
/// range). Austerlitz's fog table ends at 3.0 h with 3,000 m (cleared by 09:30, scenario fog_note);
/// read with `interp`, the valley fell back to the 30 m floor for the rest of the day, so every body
/// below 255 m saw nothing beyond 30 m (detached_rally_report.md: 195 of 218 rallies at seed 1 saw
/// no enemy at all, 3e Ligne 1/3 re-formed 54 m from the Russian columns at 10:07)
pub fn interp_hold(table: &[[f32; 2]], x: f32) -> f32 {
    match table.last() {
        Some(l) if x > l[0] => l[1],
        _ => interp(table, x),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FormationDef {
    pub id: String,
    /// Lateral metres per file.
    pub file_w: f32,
    /// Metres per rank in depth.
    pub rank_d: f32,
    /// Default number of ranks. Depth = ranks * rank_d. 0 = derive square (all-round).
    pub ranks: f32,
    /// Ranks able to fire.
    pub fire_ranks: f32,
    /// Ranks able to fight hand to hand (sarissa phalanx 5, hoplite 2, line 1-2).
    pub melee_ranks: f32,
    /// Melee multiplier (cohesion of the block / push).
    #[serde(default = "one")]
    pub melee_mult: f32,
    /// Whether depth adds pressure in a push (phalanx, column, pike).
    #[serde(default)]
    pub push_depth: bool,
    /// Square/orb/hedgehog: no flank or rear; fires from all faces.
    #[serde(default)]
    pub all_round: bool,
    /// 0..1: how far a body in this formation can turn PART of itself to meet a flank threat while
    /// the rest keeps its front (a "second front"): the legion faced about in two divisions (Caesar
    /// BG 1.25); the phalanx could not face about (Polybius 18.26.4, 18.30.4). 0 = cannot (default).
    /// Scales the rate at which end segments turn (docs/research/params/second_front.md).
    #[serde(default)]
    pub second_front: f32,
    /// 0..1: how strongly a STEADY unit in this formation makes horses refuse.
    pub cav_resist: f32,
    /// Movement speed multiplier.
    #[serde(default = "one")]
    pub speed: f32,
    /// Seconds to form *into* this formation for an average-drill unit.
    pub change_s: f32,
    /// Sensitivity to rough terrain disorder (phalanx 2.0, skirmish 0.2).
    #[serde(default = "one")]
    pub rough_sens: f32,
    /// Target-size multiplier for incoming direct fire (skirmish 0.3, prone 0.25).
    #[serde(default = "one")]
    pub target_mult: f32,
    /// Can charge from this formation.
    #[serde(default = "t")]
    pub can_charge: bool,
    /// Mounted formation.
    #[serde(default)]
    pub mounted: bool,
    /// Open order: formed, but loosened files that fight as individuals, not as a close-order band
    /// (open_order 1.5 m). Loose order (skirmish, cav_loose) is file_w >= 2. Close order is neither.
    #[serde(default)]
    pub open: bool,
    /// The ground one element of an open-order body stands on, m along the front by m in depth
    /// (a beast and its crew, a chariot and its team, a man or a horse in loose order), one element
    /// to each file_w x rank_d cell; the rest of the cell is interval that friends pass through
    /// (phys.rs `occ`; docs/research/params/open_order_footprint.md). 0: the whole footprint is
    /// occupied (close order).
    #[serde(default)]
    pub elem_w: f32,
    #[serde(default)]
    pub elem_d: f32,
    /// (sq_gap_k) A column of sub-units (a regiment in close column of squadrons): `sub_ranks` ranks
    /// to each sub-unit and `sub_gap` m of open ground between one sub-unit's rear rank and the next
    /// one's front, so depth = ranks x rank_d + (sub-units - 1) x sub_gap. 0 = one solid block.
    #[serde(default)]
    pub sub_ranks: f32,
    #[serde(default)]
    pub sub_gap: f32,
    /// Artillery limbered (cannot fire).
    #[serde(default)]
    pub limbered: bool,
    /// Concealment bonus (prone/dispersed).
    #[serde(default)]
    pub conceal: f32,
    /// Fixed number of files (march column = 4). 0 = derive from ranks.
    #[serde(default)]
    pub files: f32,
    /// Melee defence multiplier: incoming melee casualties are divided by this.
    #[serde(default = "one")]
    pub melee_def: f32,
    /// Missile defence multiplier vs arrows/javelins (testudo / shield wall high).
    #[serde(default = "one")]
    pub missile_def: f32,
    /// Flank / rear defence (1 = fully vulnerable to the global flank/rear multipliers,
    /// lower = less exposed; all_round formations ignore).
    #[serde(default = "one")]
    pub flank_exposure: f32,
    #[serde(default = "one")]
    pub rear_exposure: f32,
    /// Side the shield is carried on: -1 left (hoplite: right flank exposed -> rightward drift), 0 none.
    #[serde(default)]
    pub shield_side: f32,
    /// Turning / wheeling rate multiplier.
    #[serde(default = "one")]
    pub turn: f32,
    /// Fatigue accumulation multiplier (dense formations tire faster to maneuver).
    #[serde(default = "one")]
    pub fatigue: f32,
    /// Cohesion recovery multiplier while halted.
    #[serde(default = "one")]
    pub regen: f32,
    /// Morale bonus from shoulder-to-shoulder density (close order steadies men).
    #[serde(default)]
    pub morale_bonus: f32,
}

impl FormationDef {
    /// A formed body in ordered ranks (close order, or the Roman open file of 1.8 m): not loose
    /// order (skirmish, cav_loose: file_w >= 2) and not open order (`open`). The bodies the
    /// displacement rules, the physical audit and the depth bands treat as formed.
    pub fn formed_order(&self) -> bool {
        self.file_w < 2.0 && !self.open
    }
    /// (sq_gap_k) the open ground between the sub-units of a body `ranks` deep (FormationDef::sub_gap)
    pub fn sub_gaps(&self, ranks: f32) -> f32 {
        if self.sub_ranks > 0.0 && self.sub_gap > 0.0 {
            ((ranks / self.sub_ranks).ceil() - 1.0).max(0.0) * self.sub_gap
        } else {
            0.0
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Infantry,
    Cavalry,
    Artillery,
    Vehicle,
    Chariot,
    Elephant,
    /// Stationary/slow engines: scorpions, ballistae, onagers.
    Engine,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponSlot {
    pub weapon: String,
    /// Fraction of men carrying it (archers 1.0, an MG per 12 men = 0.083), or per-crew for guns.
    #[serde(default = "one")]
    pub per_man: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Protection {
    #[serde(default)]
    pub missile: f32,
    #[serde(default)]
    pub melee: f32,
    #[serde(default)]
    pub ballistic: f32,
    /// Frontal-only extra protection from a large shield (aspis, scutum, pavise).
    #[serde(default)]
    pub shield: f32,
    /// (fire_cover) Shield width and height (m) and shape ("round"/"oval": fill pi/4, "kite":
    /// semicircle on a triangle, "rect": 1). 0 = no shield that can be raised overhead. Values in the
    /// unit files: aspis 0.9 m round (0.8-1.0 m, melee_mechanics_ancient.md, Wikipedia "Hoplite");
    /// scutum 0.64 x 1.2 m oval (Polybius 6.23.2: convex face 2.5 x 4 ft; Kasr el-Harit/Fayum find
    /// 0.635 x 1.28 m), also for the Libyans re-armed with Roman arms (Polybius 3.87.3, 3.114.1);
    /// parma 0.89 m (Polybius 6.22.2: 3 ft); phalangite 0.6 m (Asclepiodotus 5.1: 8 palms; hung
    /// from the neck, both hands on the pike, so never raised); Saxon round shield 0.88 m (Gokstad
    /// 0.90-0.94 m, Trelleborg ~0.85 m, Nationalmuseet DK); kite 0.55 x 1.09 m (Arnold of Brienz
    /// c. 1200, 109 cm, Wikipedia "Kite shield"; width ~half the height as drawn on the Bayeux
    /// Tapestry, D). Units left at 0 have no sourced size (Persian gerrha, Gallic and Iberian shields).
    #[serde(default)]
    pub shield_w: f32,
    #[serde(default)]
    pub shield_h: f32,
    #[serde(default)]
    pub shield_shape: String,
}

impl Protection {
    /// Share of the shield's bounding box its face fills (plane geometry of the shape).
    pub fn shield_fill(&self) -> f32 {
        let (w, h) = (self.shield_w.max(1e-3), self.shield_h.max(1e-3));
        match self.shield_shape.as_str() {
            "rect" => 1.0,
            // half disc of diameter w on top of a triangle of height h - w/2
            "kite" => ((std::f32::consts::PI * w * w / 8.0 + 0.5 * w * (h - 0.5 * w).max(0.0)) / (w * h)).min(1.0),
            _ => std::f32::consts::FRAC_PI_4,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct VehicleDef {
    pub armor_front: f32,
    pub armor_side: f32,
    pub crew: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UnitTypeDef {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub kind: Kind,
    #[serde(default)]
    pub weapons: Vec<WeaponSlot>,
    /// Melee casualties inflicted per engaged man per minute vs unprotected, steady opponent.
    pub melee: f32,
    /// Melee penetration vs protection.
    #[serde(default = "half")]
    pub melee_pen: f32,
    /// (plate_blow_k) Energy of this man's hand blows, J, as a [low, high] range (uniform).
    /// None = a normal sword or axe blow, 60-130 J (Williams, The Knight and the Blast Furnace
    /// 9.4, via Devereaux 2019 "Punching Through Some Armor Myths").
    #[serde(default)]
    pub blow_j: Option<[f32; 2]>,
    /// (plate_blow_k) Thickness of the plate harness, mm, as a [low, high] range (uniform).
    /// None = no plate (the `protection` table applies).
    #[serde(default)]
    pub plate_mm: Option<[f32; 2]>,
    /// (arrow_energy_k) Metal body armour against missiles: thickness, mm, as a [low, high] range
    /// (uniform). None = the `protection` table applies to missiles.
    #[serde(default)]
    pub armour_mm: Option<[f32; 2]>,
    /// (arrow_energy_k) Energy to defeat the armour metal as a share of Williams' mild steel (bronze 0.67).
    #[serde(default = "one")]
    pub armour_k: f32,
    /// (arrow_energy_k) Share of a man's body, seen from front or rear, that the armour covers.
    #[serde(default)]
    pub armour_cover: f32,
    /// (arrow_energy_k) Share of a man's body, seen from the front, that his shield covers.
    #[serde(default)]
    pub shield_share: f32,
    /// (arrow_energy_k) Energy a missile needs to pierce the shield, J, [low, high] (uniform).
    #[serde(default)]
    pub shield_j: Option<[f32; 2]>,
    /// (mail_k) Riveted mail over padding against missiles: the energy that defeats it, J, [low,
    /// high] (uniform), struck square on. Williams 2003 (via Devereaux 2019 [S]): the rings split at
    /// 80 J, at 100 J enough to reach through the padding, and at 120 J the mail failed utterly.
    #[serde(default)]
    pub mail_j: Option<[f32; 2]>,
    /// (mail_k) The armour share of the parts of the man his shield leaves exposed from the front
    /// (in a shield wall the head, shins and feet), where it differs from `armour_cover`. None =
    /// the same as `armour_cover`.
    #[serde(default)]
    pub cover_out: Option<f32>,
    /// Weapon reach in metres (sarissa 5.5, hoplite spear 2.4, sword 1, lance 3).
    #[serde(default = "one")]
    pub reach: f32,
    /// (strike_room_k) Lateral metres one man needs to use his weapon in the press: the room his
    /// fighting style takes, whatever the file he is drawn up at. A body drawn closer than this
    /// strikes with only file_w / strike_w of its files (the men between stand). Sword and long
    /// shield, cutting and thrusting: 3 ft for the man and his arms plus 3 ft to the next man, 1.8 m
    /// (Polybius 18.30.6-8 [V]); the Spanish sword cuts and thrusts as the Roman (3.114.2-3 [V]); the
    /// Gallic sword only slashes, 'requiring a long sweep to do so' (3.114.3 [V]; 2.33.5: raising the
    /// arm to cut is its only stroke), so at least the Roman's room. Thrusting spear and pike in close
    /// order need only the man's own 3 ft (Polybius 18.29.2; Vegetius 3.14-15 'ut ... spatium sit
    /// arma tractandi'), which every close-order file already gives. None = the file width.
    /// docs/research/params/formations_spacing.md 'Room to strike'.
    #[serde(default)]
    pub strike_w: Option<f32>,
    #[serde(default)]
    pub protection: Protection,
    /// Kg carried (armour + kit). Drives fatigue.
    #[serde(default = "default_load")]
    pub load_kg: f32,
    /// Kg of that load borne on the limbs (greaves, vambraces, leg harness, mail sleeves/chausses).
    #[serde(default)]
    pub limb_load_kg: f32,
    /// Clothing + armour insulation (clo). None = estimated from the load.
    #[serde(default)]
    pub clo: Option<f32>,
    /// Walk / march speed m/s, and run / charge speed m/s.
    pub walk: f32,
    pub run: f32,
    pub formations: Vec<String>,
    pub default_formation: String,
    /// Shock value of a charge by this type (cuirassier 2.0, knights 2.5, inf 0.6).
    #[serde(default)]
    pub shock: f32,
    /// How frightening this unit is to face (elephants, heavy cav).
    #[serde(default = "one")]
    pub terror: f32,
    /// Carries field stakes and plants them before its front when it halts (English archers:
    /// stakes "before the archers", Gesta Henrici Quinti; pulled up and replanted after the
    /// advance, Keegan pp. 90-91).
    #[serde(default)]
    pub stakes: bool,
    /// Default training/quality 0..1 and discipline 0..1 (obedience, restraint from pursuit).
    #[serde(default = "half")]
    pub quality: f32,
    #[serde(default = "half")]
    pub discipline: f32,
    /// Drill speed multiplier for formation changes and reloading.
    #[serde(default = "one")]
    pub drill: f32,
    /// Pursuit lethality: fraction of routers in contact cut down per minute.
    #[serde(default = "default_pursuit")]
    pub pursuit: f32,
    #[serde(default)]
    pub vehicle: Option<VehicleDef>,
    /// Eye height (m) for LOS.
    #[serde(default = "default_eye")]
    pub eye: f32,
    /// Can evade / skirmish (light troops fall back before heavy contact).
    #[serde(default)]
    pub skirmisher: bool,
    /// (relief_k) The army's last reserve under a line-relief doctrine: it relieves a front body only
    /// when no other line behind that body can take the fight over -- the triarii, "inde rem ad
    /// triarios redisse, cum laboratur" (Livy 8.8.11). docs/research/params/line_relief.md.
    #[serde(default)]
    pub last_reserve: bool,
    /// Men per gun for artillery.
    #[serde(default)]
    pub crew_per_gun: f32,
    /// Matchup tags (e.g. "pike", "heavy_cav", "lancer", "archer", "elephant").
    #[serde(default)]
    pub tags: Vec<String>,
    /// Melee damage multiplier vs targets carrying a tag: the unit-vs-unit lookup table.
    /// e.g. pikes {"cavalry": 1.8}, lancers {"infantry_broken": 2.0}, camels {"cavalry": 1.4}.
    #[serde(default)]
    pub bonus_vs: HashMap<String, f32>,
    /// Men per beast for elephants/chariots (crew), like crew_per_gun.
    #[serde(default)]
    pub crew: f32,
}

fn half() -> f32 {
    0.5
}
fn default_load() -> f32 {
    25.0
}
fn default_pursuit() -> f32 {
    0.02
}
fn default_eye() -> f32 {
    1.7
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TerrainDef {
    pub id: String,
    /// Movement cost multipliers (speed = base / cost). >= 99 means impassable.
    pub foot: f32,
    pub horse: f32,
    pub wheeled: f32,
    pub tracked: f32,
    /// Probability-of-hit multiplier for direct fire at a target in this terrain.
    pub cover_fire: f32,
    /// Multiplier vs artillery/shell.
    pub cover_art: f32,
    /// Obstruction height (m) for LOS (forest 15, town 8, hedge 2).
    pub block_h: f32,
    /// LOS attenuation per 10 m traversed (forest ~0.25, smoke handled separately).
    pub los_atten: f32,
    /// Cohesion lost per minute while moving through (order breaks up).
    pub disorder: f32,
    /// Defensive melee multiplier (walls, buildings, stakes).
    #[serde(default = "one")]
    pub melee_def: f32,
    /// Horses refuse to enter (stakes, hedgehogs, steep scarp).
    #[serde(default)]
    pub blocks_cav: bool,
    /// Ground softness: how much wetness turns it to mud (ploughed field 1.0, road 0.2).
    #[serde(default = "half_f")]
    pub mud_sens: f32,
    #[serde(default)]
    pub water: bool,
    /// Pandolf terrain factor for the energy cost of walking (road 1.0, dirt 1.1, light brush 1.2,
    /// heavy brush 1.5, bog 1.8, loose sand 2.1; Soule & Goldman 1972, Pandolf 1977).
    #[serde(default = "one")]
    pub eta: f32,
    /// Extra cost per metre on yielding ground (J/kg/m; loose sand 1.30, Zamparo 1992).
    #[serde(default)]
    pub sink: f32,
    /// A linear obstacle planted before a line (stakes, palisade): with `barrier_k` on, a holding
    /// body standing just behind it cannot be shoved back through it and is harder to strike.
    #[serde(default)]
    pub barrier: bool,
    /// (loophole_k) A wall pierced with loopholes or fitted with firing platforms: men lining it
    /// fire through it, and an enemy firing back sees only the loopholes, so the men behind it have
    /// the wall's cover (Hougoumont's garden walls, Siborne 1848 p. 344).
    #[serde(default)]
    pub loopholed: bool,
    /// Render colour (hex string) for viewers.
    #[serde(default)]
    pub color: String,
}
fn half_f() -> f32 {
    0.5
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Library {
    #[serde(default)]
    pub weapons: Vec<WeaponDef>,
    #[serde(default)]
    pub formations: Vec<FormationDef>,
    #[serde(default)]
    pub unit_types: Vec<UnitTypeDef>,
    #[serde(default)]
    pub terrain: Vec<TerrainDef>,
    /// Named doctrine presets (civilisation/era tactics), each with a source note.
    #[serde(default)]
    pub doctrines: Vec<DoctrineDef>,
    /// Roundshot ball weight by weapon id, kg (sets WeaponDef::shot_kg; Tuning graze_k).
    #[serde(default)]
    pub shot_kg: std::collections::BTreeMap<String, f32>,
}

/// A reusable, documented doctrine: what a given army of a given era was drilled to do.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DoctrineDef {
    pub id: String,
    /// Sources / reasoning for the preset.
    #[serde(default)]
    pub note: String,
    #[serde(flatten)]
    pub doctrine: crate::scenario::Doctrine,
}

/// Resolved, index-based registry used at runtime.
#[derive(Clone, Debug, Default)]
pub struct Registry {
    pub weapons: Vec<WeaponDef>,
    pub formations: Vec<FormationDef>,
    pub unit_types: Vec<UnitTypeDef>,
    pub terrain: Vec<TerrainDef>,
    pub weapon_ix: HashMap<String, usize>,
    pub formation_ix: HashMap<String, usize>,
    pub unit_ix: HashMap<String, usize>,
    pub terrain_ix: HashMap<String, usize>,
    pub doctrines: HashMap<String, crate::scenario::Doctrine>,
    /// Per unit type: resolved (weapon index, per_man).
    pub unit_weapons: Vec<Vec<(usize, f32)>>,
    pub unit_formations: Vec<Vec<usize>>,
}

pub const BUILTIN: &[(&str, &str)] = &[
    ("common", include_str!("../data/common.json")),
    ("ancient", include_str!("../data/ancient.json")),
    ("medieval", include_str!("../data/medieval.json")),
    ("napoleonic", include_str!("../data/napoleonic.json")),
    ("acw", include_str!("../data/acw.json")),
    // pike and shot c. 1600-1660 and linear warfare c. 1700-1790 (docs/research/params/gunpowder_eras.md)
    ("early_modern", include_str!("../data/early_modern.json")),
    ("linear", include_str!("../data/linear.json")),
];

impl Registry {
    pub fn add(&mut self, lib: Library) {
        for w in lib.weapons {
            upsert(&mut self.weapons, &mut self.weapon_ix, w.id.clone(), w);
        }
        for (id, kg) in &lib.shot_kg {
            if let Some(&i) = self.weapon_ix.get(id) {
                self.weapons[i].shot_kg = *kg;
            }
        }
        for f in lib.formations {
            upsert(&mut self.formations, &mut self.formation_ix, f.id.clone(), f);
        }
        for u in lib.unit_types {
            upsert(&mut self.unit_types, &mut self.unit_ix, u.id.clone(), u);
        }
        for t in lib.terrain {
            upsert(&mut self.terrain, &mut self.terrain_ix, t.id.clone(), t);
        }
        for d in lib.doctrines {
            self.doctrines.insert(d.id, d.doctrine);
        }
    }
    /// Expand a doctrine's preset chain (preset fields first, then the doctrine's own).
    pub fn expand_doctrine(&self, d: &crate::scenario::Doctrine) -> Result<crate::scenario::Doctrine, String> {
        let mut out = crate::scenario::Doctrine::default();
        let mut chain = vec![d.clone()];
        let mut cur = d.preset.clone();
        while let Some(id) = cur {
            if chain.len() > 8 {
                return Err(format!("doctrine preset loop at '{id}'"));
            }
            let p = self.doctrines.get(&id).ok_or_else(|| format!("unknown doctrine preset '{id}'"))?;
            cur = p.preset.clone();
            chain.push(p.clone());
        }
        for c in chain.iter().rev() {
            crate::scenario::merge_doctrine(&mut out, c);
        }
        out.preset = None;
        Ok(out)
    }
    pub fn add_builtin(&mut self, name: &str) -> Result<(), String> {
        let src = BUILTIN
            .iter()
            .find(|(n, _)| *n == name)
            .ok_or_else(|| format!("unknown library '{name}'"))?
            .1;
        let lib: Library = serde_json::from_str(src).map_err(|e| format!("library {name}: {e}"))?;
        self.add(lib);
        Ok(())
    }
    pub fn resolve(&mut self) -> Result<(), String> {
        for w in &mut self.weapons {
            if w.mode == FireMode::Roundshot && w.mv > 0.0 && w.shot_kg > 0.0 && w.descent.is_empty() {
                w.descent = crate::graze::descent_table(w.mv, w.shot_kg);
            }
        }
        self.unit_weapons.clear();
        self.unit_formations.clear();
        for u in &self.unit_types {
            let mut ws = Vec::new();
            for s in &u.weapons {
                let wi = *self
                    .weapon_ix
                    .get(&s.weapon)
                    .ok_or_else(|| format!("unit {}: unknown weapon {}", u.id, s.weapon))?;
                ws.push((wi, s.per_man));
            }
            self.unit_weapons.push(ws);
            let mut fs = Vec::new();
            for f in &u.formations {
                fs.push(
                    *self
                        .formation_ix
                        .get(f)
                        .ok_or_else(|| format!("unit {}: unknown formation {}", u.id, f))?,
                );
            }
            if !self.formation_ix.contains_key(&u.default_formation) {
                return Err(format!("unit {}: unknown default formation {}", u.id, u.default_formation));
            }
            self.unit_formations.push(fs);
        }
        Ok(())
    }
    pub fn formation(&self, id: &str) -> Option<usize> {
        self.formation_ix.get(id).copied()
    }
    /// (strike_room_k 2) A sword body is drawn up at the room its weapon needs: each formed
    /// close-order formation (file_w < 2, not a square, not mounted, no fixed files) that a unit type
    /// with a `strike_w` may take, with a file closer than that room, is replaced in the type's list
    /// by a copy whose file is the room (same id, not in `formation_ix`; one copy per formation and
    /// room). Polybius 18.30.8 [V]: each man 'must be at a distance of at least three feet from the
    /// man next him ... if they are to be of proper use'; a body drawn closer than its room only
    /// stands the men between (strike_room_k 1). The body's ranks stay as ordered, so it takes the
    /// wider front its files need, and World::fit_spawn_frontage deepens it where its neighbours
    /// stand closer than that. formations_spacing.md 'Room to strike'.
    /// `one_rank` (strike_room_k 3): the copy also strikes with its front rank only, and a type
    /// whose formation already gives the room gets such a copy too: Polybius 18.30.10 [V], of the
    /// Roman swordsman, 'the rear ranks can be of no help to the front rank either in thus forcing
    /// the pikes away or in the use of the sword'.
    pub fn pack_strike_room(&mut self, one_rank: bool) {
        let mut made: Vec<(usize, u32, usize)> = Vec::new();
        for ut in 0..self.unit_types.len() {
            let Some(sw) = self.unit_types[ut].strike_w else { continue };
            for k in 0..self.unit_formations[ut].len() {
                let f = self.unit_formations[ut][k];
                let fd = &self.formations[f];
                if (fd.file_w >= sw && !(one_rank && fd.melee_ranks > 1.0)) || !fd.formed_order() || fd.all_round || fd.mounted || fd.files > 0.0 || fd.limbered {
                    continue;
                }
                let g = match made.iter().find(|m| m.0 == f && m.1 == sw.to_bits()) {
                    Some(m) => m.2,
                    None => {
                        let mut c = fd.clone();
                        c.file_w = fd.file_w.max(sw);
                        if one_rank {
                            c.melee_ranks = c.melee_ranks.min(1.0);
                        }
                        self.formations.push(c);
                        made.push((f, sw.to_bits(), self.formations.len() - 1));
                        self.formations.len() - 1
                    }
                };
                self.unit_formations[ut][k] = g;
            }
        }
    }
    /// (strike_room_k 2) The formation unit type `ut` takes for formation `f` (looked up by name):
    /// its own copy drawn at its weapon's room where Registry::pack_strike_room made one, else `f`.
    pub fn type_form(&self, ut: usize, f: usize) -> usize {
        if self.unit_formations[ut].contains(&f) {
            return f;
        }
        let id = &self.formations[f].id;
        self.unit_formations[ut].iter().copied().find(|&g| &self.formations[g].id == id).unwrap_or(f)
    }
    pub fn terrain_id(&self, id: &str) -> Option<usize> {
        self.terrain_ix.get(id).copied()
    }
}

fn upsert<T>(v: &mut Vec<T>, ix: &mut HashMap<String, usize>, k: String, item: T) {
    if let Some(&i) = ix.get(&k) {
        v[i] = item;
    } else {
        ix.insert(k, v.len());
        v.push(item);
    }
}
