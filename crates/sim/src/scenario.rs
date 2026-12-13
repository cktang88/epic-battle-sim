//! Scenario file format (JSON). A scenario = map + weather + sides + order of
//! battle (command tree with named historical leaders) + historical script of
//! orders (with delays, conditions) + objectives + validation checkpoints.

use crate::data::Library;
use crate::terrain::{MapSpec, Shape};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scenario {
    pub name: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub description: String,
    /// Built-in libraries to load ("common" is always loaded).
    #[serde(default)]
    pub libraries: Vec<String>,
    /// Scenario-local additions/overrides of weapons, unit types, formations.
    #[serde(default)]
    pub library: Option<Library>,
    /// Clock time of sim t=0, "HH:MM".
    #[serde(default = "default_start")]
    pub start: String,
    /// Battle duration in hours.
    pub duration_h: f32,
    #[serde(default = "default_dt")]
    pub dt: f32,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub era: Era,
    pub map: MapSpec,
    #[serde(default)]
    pub weather: Weather,
    pub sides: Vec<SideSpec>,
    pub oob: Vec<CommandSpec>,
    #[serde(default)]
    pub script: Vec<ScriptEntry>,
    #[serde(default)]
    pub zones: Vec<ZoneSpec>,
    #[serde(default)]
    pub checkpoints: Vec<Checkpoint>,
    #[serde(default)]
    pub grading: Grading,
    /// Optional override of global tuning constants for calibration experiments.
    #[serde(default)]
    pub tuning: Option<serde_json::Value>,
}
impl Scenario {
    /// Parse a scenario, refusing checkpoint fields the format does not know: serde drops unknown
    /// fields of a flattened enum silently, so a typo ("fron" for "from") used to remove a window
    /// from a check and score it without one.
    pub fn parse(src: &str) -> Result<Scenario, String> {
        let raw: serde_json::Value = serde_json::from_str(src).map_err(|e| format!("scenario parse: {e}"))?;
        let sc: Scenario = serde_json::from_value(raw.clone()).map_err(|e| format!("scenario parse: {e}"))?;
        if let Some(cps) = raw.get("checkpoints").and_then(|v| v.as_array()) {
            for (rc, cp) in cps.iter().zip(&sc.checkpoints) {
                let known = serde_json::to_value(cp).map_err(|e| e.to_string())?;
                if let (Some(r), Some(k)) = (rc.as_object(), known.as_object()) {
                    for key in r.keys() {
                        if !k.contains_key(key) {
                            return Err(format!("checkpoint {}: unknown field '{key}'", cp.id));
                        }
                    }
                }
            }
        }
        Ok(sc)
    }
}
impl Scenario {
    /// Read and parse a scenario file, and the elevation file its map names (`map.dem`), which
    /// lies relative to the scenario's directory.
    pub fn load(path: &str) -> Result<Scenario, String> {
        let src = std::fs::read_to_string(path).map_err(|e| format!("read {path}: {e}"))?;
        let mut sc = Scenario::parse(&src)?;
        let dir = std::path::Path::new(path).parent().unwrap_or(std::path::Path::new("."));
        sc.map.load_dem(dir)?;
        Ok(sc)
    }
}
fn default_start() -> String {
    "06:00".into()
}
fn default_dt() -> f32 {
    2.0
}

/// Era sets command/communication defaults (see docs/research/command_control.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Era {
    Ancient,
    Medieval,
    EarlyModern,
    #[default]
    Napoleonic,
    Acw,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Weather {
    /// Rain intensity 0..1 over time: [[hours_from_start, value], ...]
    #[serde(default)]
    pub rain: Vec<[f32; 2]>,
    /// Ground wetness 0..1 (0.8 = Waterloo after the night's storm; 1.0 = Agincourt ploughland).
    #[serde(default)]
    pub ground_wet: f32,
    /// Wind direction (bearing degrees the wind blows TOWARD) and speed m/s.
    #[serde(default)]
    pub wind_bearing: f32,
    #[serde(default = "default_wind")]
    pub wind_speed: f32,
    /// Wind speed (m/s) over time: [[hours_from_start, m/s], ...], for a wind that rises or falls
    /// during the day (Appian, Hann. 20 and 22: the Volturnus rose as the battle was joined); empty =
    /// `wind_speed` all day.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wind_t: Vec<[f32; 2]>,
    /// Fog visibility (m) over time: [[hours, vis_m], ...]; empty = clear.
    #[serde(default)]
    pub fog: Vec<[f32; 2]>,
    /// Fog only in terrain below this elevation (Austerlitz valley fog). None = everywhere.
    #[serde(default)]
    pub fog_below: Option<f32>,
    #[serde(default = "default_sunrise")]
    pub sunrise: String,
    #[serde(default = "default_sunset")]
    pub sunset: String,
    /// Temperature C (heat exhaustion above ~28).
    #[serde(default = "default_temp")]
    pub temp_c: f32,
    /// Relative humidity 0..1.
    #[serde(default = "default_rh")]
    pub humidity: f32,
    /// Cloud cover 0..1 (rain counts as overcast).
    #[serde(default = "default_cloud")]
    pub cloud: f32,
    /// Sine of the sun's noon elevation (latitude and season); ~0.95 midsummer Mediterranean.
    #[serde(default = "default_sun_peak")]
    pub sun_peak: f32,
    /// Lying snow depth (cm).
    #[serde(default)]
    pub snow_cm: f32,
}
fn default_rh() -> f32 {
    0.5
}
fn default_cloud() -> f32 {
    0.3
}
fn default_sun_peak() -> f32 {
    0.8
}
fn default_wind() -> f32 {
    2.0
}
fn default_sunrise() -> String {
    "05:00".into()
}
fn default_sunset() -> String {
    "20:00".into()
}
fn default_temp() -> f32 {
    18.0
}
impl Default for Weather {
    fn default() -> Self {
        Weather {
            rain: vec![],
            ground_wet: 0.0,
            wind_bearing: 90.0,
            wind_speed: 2.0,
            wind_t: vec![],
            fog: vec![],
            fog_below: None,
            sunrise: default_sunrise(),
            sunset: default_sunset(),
            temp_c: 18.0,
            humidity: 0.5,
            cloud: 0.3,
            sun_peak: 0.8,
            snow_cm: 0.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SideSpec {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub color: String,
    /// Bearing (degrees) toward this side's rear / line of retreat.
    pub retreat_bearing: f32,
    /// A place this side's fugitives make for (camp, town, ships). With one, routed men run to it
    /// instead of along the retreat bearing, and do not rally on open ground before they reach it;
    /// with `embark`, men who reach it get away by sea after boarding (Hdt 6.113-115: the Persians
    /// fled to the ships, the Athenians fought at the ships and took seven).
    #[serde(default)]
    pub refuge: Option<RefugeSpec>,
    /// Army breaks when this fraction of its men are routed/broken/lost (plus events).
    #[serde(default = "default_army_break")]
    pub army_break: f32,
    /// Side-wide doctrine defaults.
    #[serde(default)]
    pub doctrine: Doctrine,
    /// Base courier speed m/s (overrides era default).
    #[serde(default)]
    pub courier_speed: Option<f32>,
    /// Nationality/reputation: morale effect on enemies facing this side's units.
    #[serde(default)]
    pub reputation: f32,
    /// (army_rule) A force that has resolved not to retreat: no general retreat is ordered for it
    /// (its bodies still rout one by one under their own morale). Thermopylae day 3: Leonidas sent
    /// the allies away and stayed, "Sparta or its king must fall" (Hdt 7.220-222), the men "knowing
    /// that death was coming upon them" (7.223). Must cite its source in the scenario.
    #[serde(default)]
    pub no_retreat: bool,
    /// (army_rule) Men of this army standing off the map as its intact reserve (the battle on the map
    /// is the part of a larger army that fought): counted in the army rule's reserve R. Must cite its
    /// source in the scenario.
    #[serde(default)]
    pub reserve_men: f32,
    /// The command whose leader is this army's commander-in-chief (whose fall reaches the whole
    /// army and sets its resolve; Tuning::chief_k). Must name a command of this side with a leader
    /// (a misspelt id is a load error) and cite its source in `chief_note`. None = the shallowest
    /// command with a leader, which depends on the order commands are listed in.
    #[serde(default)]
    pub chief: Option<String>,
    /// Commands personally directed by the chief, including their subcommands.
    /// Names descendants of `chief` and overrides the leaderless-branch inference
    /// for the army break rule only. Cite the assignment in `chief_division_note`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chief_division: Option<Vec<String>>,
}
pub fn default_army_break() -> f32 {
    0.45
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttackStyle {
    /// Close to contact without stopping (columns, phalanx, cavalry, Highland charge).
    #[default]
    Shock,
    /// Halt at effective range and fire until enemy breaks or ordered on.
    Fire,
    /// Halt at close range, deliver volleys, then charge (British "volley and bayonet").
    FireThenCharge,
    /// Skirmish at range, evade contact.
    Skirmish,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Doctrine {
    /// Named doctrine preset from the era libraries (e.g. "macedonian_phalanx"); the
    /// fields given here override it. Lets scenarios recombine documented, sourced
    /// civilisation/era tactics instead of restating them inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    #[serde(default)]
    pub attack_style: Option<AttackStyle>,
    /// Infantry automatically forms square when cavalry threatens (Napoleonic drill).
    #[serde(default)]
    pub auto_square: Option<bool>,
    /// Range (m) at which fire-style attackers halt to fire.
    #[serde(default)]
    pub fire_range: Option<f32>,
    /// Volleys before the charge (FireThenCharge).
    #[serde(default)]
    pub volleys_before_charge: Option<u32>,
    /// Controlled (word-of-command) volleys before fire degenerates into fire at will.
    /// Default by era: 2 for linear-era muskets, 1 for ACW, 0 for missile troops.
    #[serde(default)]
    pub controlled_volleys: Option<u32>,
    /// Infantry lie down / shelter behind crest when under artillery fire and not engaged.
    #[serde(default)]
    pub reverse_slope: Option<bool>,
    /// (Tuning art_husband_k) The guns are ordered "not to engage with artillery, but to fire only
    /// when bodies of troops came under their fire", and to economise ammunition (Wellington at
    /// Waterloo: Duncan, History of the Royal Regiment of Artillery II, App. A pp. 452-453, 461).
    #[serde(default)]
    pub guns_on_troops: Option<bool>,
    /// Pursuit policy ordered by this commander: never (keep ranks), limited (short, then re-form), free (ride them down).
    #[serde(default)]
    pub pursuit: Option<PursuitPolicy>,
    /// Relief of lines (`Tuning::relief_k`): the bodies of a command fight in successive lines, the
    /// rear lines held back as supports and a fresh line taking over the fight from a front line
    /// that cannot win, passing through the intervals during a lull. Roman manipular and cohortal
    /// order (Livy 8.8.9-13; Polybius 14.8.5, 15.9.7; Caesar BC 3.94; Sabin JRS 2000 p. 15-16);
    /// Greek contingents fighting "in turn" in a confined front (Herodotus 7.212). Sources and the
    /// form of the trigger: docs/research/params/line_relief.md.
    #[serde(default)]
    pub relief: Option<bool>,
    /// (Tuning::deploy_k) Formation the foot of this doctrine deploys into to give fire: the
    /// battalion line (French Reglement 1791, Russian and Austrian drill: 3 ranks; British 1815: 2).
    /// Columns were for moving and for the assault; a body that meant to win a firefight deployed
    /// (Sigler 2011 on Austerlitz: the 10e Legere "deployed in line"; Thiebault's battalions traded
    /// volleys with the Austrians; Nosworthy 1995, Muir 1998 on the column halting to fire).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fire_formation: Option<String>,
    /// (Tuning::deploy_k) Formation of the bayonet assault (the French colonne d'attaque, the
    /// Russian attack column). Unset: the ordered formation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assault_formation: Option<String>,
    /// (Tuning::driven_k) The men are driven forward by officers with whips (Hdt. 7.223.3): the
    /// lash, not their own will, takes them in to close.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driven: Option<bool>,
    /// (Tuning::last_stand_k) The men have resolved to die where they stand (Hdt. 7.220-225).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_stand: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RefugeSpec {
    pub at: [f32; 2],
    #[serde(default = "refuge_radius")]
    pub radius: f32,
    #[serde(default)]
    pub embark: bool,
    #[serde(default)]
    pub note: String,
}
fn refuge_radius() -> f32 {
    250.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PursuitPolicy {
    Never,
    Limited,
    Free,
}

/// A historical commander. Personality is a first-class sim input.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LeaderSpec {
    pub name: String,
    /// Tactical skill / staff competence 0..1: deployment speed, judgement, order clarity.
    #[serde(default = "half")]
    pub skill: f32,
    /// Aggression 0..1: tendency to attack, charge without orders, pursue (Ney, Tarleton).
    #[serde(default = "half")]
    pub aggression: f32,
    /// Initiative 0..1: acts on own judgement when orders are stale/absent (Sickles = high).
    #[serde(default = "half")]
    pub initiative: f32,
    /// Caution 0..1: delays, reads discretionary orders conservatively (Ewell, Grouchy).
    #[serde(default = "half")]
    pub caution: f32,
    /// Charisma 0..1: morale aura on units in command radius.
    #[serde(default = "half")]
    pub charisma: f32,
    /// Obedience 0..1: follows orders literally vs deviates.
    #[serde(default = "half")]
    pub obedience: f32,
    /// Physical courage 0..1: low = flees when personally threatened (Darius).
    #[serde(default = "default_courage")]
    pub courage: f32,
    /// Fights in/near the front rank (Alexander, Leonidas, Harold, Ney). Morale bonus, death risk.
    #[serde(default)]
    pub leads_from_front: bool,
    /// Command radius (m) for voice/visual control; default by era.
    #[serde(default)]
    pub radius: Option<f32>,
    /// Successor name if killed (otherwise next senior subordinate, with delay).
    #[serde(default)]
    pub successor: Option<String>,
    /// A front-leading general's post under the battle plan: the sub-command (id) he fights with
    /// (Philip V led the right wing in person, Polybius 18.24). None = whichever of his own
    /// command's bodies is nearest the enemy.
    #[serde(default)]
    pub with: Option<String>,
    /// (chief_post_k) He fights on horseback: leading from the front, he is posted with the
    /// mounted bodies of his post where it has any (William among his knights, WP II.17-18; the
    /// Bayeux Tapestry), and rides clear when the body he is with routs (leader_ride_k).
    #[serde(default)]
    pub mounted: bool,
}
fn half() -> f32 {
    0.5
}
fn default_courage() -> f32 {
    0.8
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CommandSpec {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub side: Option<String>,
    #[serde(default)]
    pub leader: Option<LeaderSpec>,
    /// Echelon label (army, wing, corps, division, brigade, regiment, battalion...).
    #[serde(default)]
    pub echelon: String,
    #[serde(default)]
    pub children: Vec<CommandSpec>,
    #[serde(default)]
    pub units: Vec<UnitGroupSpec>,
    /// Initial standing order (e.g. hold position). Applied at t=0 without delay.
    #[serde(default)]
    pub initial: Option<OrderSpec>,
    /// Arrives on map at this clock time (reinforcement) at `entry` point.
    #[serde(default)]
    pub arrive: Option<String>,
    /// Arrives on map once this condition holds (and not before `arrive`, when both are given): for a
    /// body the sources bring on by an event, not an hour (Arrian 5.18.1: Craterus crossed when he
    /// saw Alexander winning). Absent = by `arrive` alone, as before.
    #[serde(default)]
    pub arrive_when: Option<Condition>,
    #[serde(default)]
    pub entry: Option<[f32; 2]>,
    /// Doctrine overrides for this command.
    #[serde(default)]
    pub doctrine: Option<Doctrine>,
    /// Where this command's own fugitives make for, in place of the side's `refuge`, when a source
    /// says this body fled somewhere else (Caesar BC 3.93: Pompey's horse "made for the highest
    /// hills" while the foot fled to the camp, 3.95). Same rules as the side's refuge.
    #[serde(default)]
    pub refuge: Option<RefugeSpec>,
    /// Defaults applied to all unit groups below (unless a group overrides).
    #[serde(default)]
    pub experience: Option<f32>,
    #[serde(default)]
    pub motivation: Option<f32>,
    #[serde(default)]
    pub rest: Option<f32>,
}

/// A group of identical elements laid out along a line (or at a point).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UnitGroupSpec {
    #[serde(rename = "type")]
    pub unit_type: String,
    /// The men carry stakes to plant before their front when halted (a pre-battle order: Henry V had
    /// every archer cut and carry a stake, Gesta Henrici Quinti ch. 11). Not a property of the type.
    #[serde(default)]
    pub stakes: bool,
    #[serde(default = "one_u")]
    pub count: u32,
    /// Men per element.
    pub men: f32,
    #[serde(default)]
    pub name: Option<String>,
    /// Either a line [[x0,y0],[x1,y1]] the elements are spaced along, or a single point.
    #[serde(default)]
    pub line: Option<[[f32; 2]; 2]>,
    #[serde(default)]
    pub at: Option<[f32; 2]>,
    /// Facing bearing in degrees.
    pub facing: f32,
    #[serde(default)]
    pub formation: Option<String>,
    #[serde(default)]
    pub ranks: Option<f32>,
    #[serde(default)]
    pub quality: Option<f32>,
    #[serde(default)]
    pub discipline: Option<f32>,
    #[serde(default)]
    pub morale: Option<f32>,
    /// Starting fatigue (forced march: Cowpens British, Davout's III Corps).
    #[serde(default)]
    pub fatigue: Option<f32>,
    /// Ammo multiplier (KGL at La Haye Sainte had limited rifle ammunition).
    #[serde(default)]
    pub ammo: Option<f32>,
    /// (resupply) Where this group's missile men draw fresh loads when their quivers are empty
    /// (the baggage, the arms cart, the camel train) and how many loads per body it holds.
    #[serde(default)]
    pub supply: Option<SupplySpec>,
    /// Combat experience 0..1 (raw recruits 0, veterans of many campaigns 1). Separate from drill.
    #[serde(default)]
    pub experience: Option<f32>,
    /// Motivation -1..1: defending home soil / sacred cause (+), pressed levies / unpaid mercs (-).
    #[serde(default)]
    pub motivation: Option<f32>,
    /// Rest 0..1: 1 = good night's sleep & fed; 0 = marched all night, hungry (Cowpens British, Agincourt English were hungry).
    #[serde(default)]
    pub rest: Option<f32>,
    /// If arranged in multiple lines: elements per line; extra lines go behind at `line_gap`.
    #[serde(default)]
    pub per_line: Option<u32>,
    #[serde(default)]
    pub line_gap: Option<f32>,
    /// (Tuning::sourced_k) the values the group's research note gives, where the scenario's own
    /// values are hand-set without a source (docs/research/audit/compensation_inventory.md). Read
    /// only with sourced_k on; must carry its citation in `note`.
    #[serde(default)]
    pub sourced: Option<SourcedVals>,
    /// The unit type's "elite"/"guard" tag (doubled rout contagion, the "La Garde recule" army
    /// shock when it runs) does not apply to this group: a
    /// type shared by an army's élite and by ordinary troops (Zama's second line of Libyans and
    /// Carthaginian citizens is `libyan_heavy`, as Hannibal's veterans; Polybius 15.13.3 calls them
    /// cowards and 15.16.4 keeps 'the most efficient and steadiest' for the veterans). Must carry its citation in the group's `note`.
    #[serde(default)]
    pub not_elite: bool,
}
/// (Tuning::sourced_k) sourced replacements for a unit group's hand-set values.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SourcedVals {
    #[serde(default)]
    pub quality: Option<f32>,
    #[serde(default)]
    pub discipline: Option<f32>,
    #[serde(default)]
    pub experience: Option<f32>,
    #[serde(default)]
    pub motivation: Option<f32>,
    #[serde(default)]
    pub rest: Option<f32>,
    #[serde(default)]
    pub ammo: Option<f32>,
    #[serde(default)]
    pub fatigue: Option<f32>,
    #[serde(default)]
    pub note: String,
}
impl UnitGroupSpec {
    /// The group with its `sourced` values in place of the hand-set ones (Tuning::sourced_k).
    pub fn with_sourced(&self) -> UnitGroupSpec {
        let mut g = self.clone();
        if let Some(s) = &self.sourced {
            g.quality = s.quality.or(g.quality);
            g.discipline = s.discipline.or(g.discipline);
            g.experience = s.experience.or(g.experience);
            g.motivation = s.motivation.or(g.motivation);
            g.rest = s.rest.or(g.rest);
            g.ammo = s.ammo.or(g.ammo);
            g.fatigue = s.fatigue.or(g.fatigue);
        }
        g
    }
}
fn one_u() -> u32 {
    1
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Target {
    Pos([f32; 2]),
    Named(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderKind {
    /// Move to position, then hold.
    Move,
    /// Advance on target and engage until it breaks; then hold (or pursue if allowed).
    #[default]
    Attack,
    /// Hold position (defend). Engage what comes in range.
    Hold,
    /// Withdraw in order to position (not a rout).
    Withdraw,
    /// Artillery/missile troops fire on target from current or given position.
    Bombard,
    /// Feigned flight: run away (looking routed) for `distance`, then turn and counter-attack.
    Feint,
    /// Skirmish forward: harass with missiles, evade contact.
    Skirmish,
    /// Relieve front line: swap front/back lines when front is tired (Thermopylae, Roman lines).
    RotateLines,
    /// Rally and re-form at position.
    Rally,
    /// Leave the field (Leonidas dismisses allies; Grouchy-style no-shows).
    LeaveField,
    /// Surrender (scripted — e.g. Thebans at Thermopylae).
    Surrender,
    /// Shadow a named enemy command without attacking it: keep station `distance` m from it (default
    /// the enemy horse's charge distance, Tuning::cav_charge_dist), on this command's side of it,
    /// facing it, and follow it as it moves (re-aimed every 90 s like an attack on a named command).
    /// Hydaspes: Coenus' horse kept pace with the Indian horse along the field (Arrian 5.16.3-4,
    /// 5.17.1) until it turned.
    Shadow,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeployKind {
    /// Children side by side.
    #[default]
    Line,
    /// Children one behind another.
    Column,
    /// Children split into N lines (supports/reserves).
    Lines,
    /// Keep current relative arrangement; translate/rotate as a body.
    Keep,
    /// Wedge / echelon (oblique).
    Echelon,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OrderSpec {
    #[serde(default)]
    pub kind: OrderKind,
    #[serde(default)]
    pub target: Option<Target>,
    /// Intermediate waypoints (march routes, Ephialtes' path).
    #[serde(default)]
    pub via: Vec<[f32; 2]>,
    /// Facing at destination, degrees. Default: toward enemy / movement direction.
    #[serde(default)]
    pub facing: Option<f32>,
    #[serde(default)]
    pub formation: Option<String>,
    #[serde(default)]
    pub deploy: Option<DeployKind>,
    /// Number of lines for DeployKind::Lines.
    #[serde(default)]
    pub lines: Option<u32>,
    #[serde(default)]
    pub gap: Option<f32>,
    #[serde(default)]
    pub line_gap: Option<f32>,
    /// Total frontage (m) to cover; children are spread/compressed to fit.
    #[serde(default)]
    pub frontage: Option<f32>,
    /// Pace: "walk" | "quick" | "run".
    #[serde(default)]
    pub pace: Option<String>,
    /// Attack into the intervals of a broken-up enemy line and fall on the exposed flanks of its
    /// bodies instead of meeting them front to front (Paullus at Pydna, Plutarch Aem. 20.4;
    /// Polybius 18.31-32 on why maniples beat a phalanx that has lost its even front).
    #[serde(default)]
    pub seek_flanks: bool,
    /// (aim_k) set on an order a command passes down to a sub-command: the parent already placed it
    #[serde(skip)]
    pub from_parent: bool,
    /// A general retreat specifies a direction for detached pursuers.
    /// Absolute refuges and scripted destinations leave this unset.
    #[serde(skip)]
    pub retreat_offset: Option<[f32; 2]>,
    /// Discretionary ("if practicable") — leader personality decides.
    #[serde(default)]
    pub discretionary: bool,
    /// Allow pursuit after the target breaks.
    #[serde(default)]
    pub pursue: Option<bool>,
    /// (standard_k) The commander has thrown the unit's standard into the enemy's ranks: the men
    /// press forward to recover it (Frontinus, Strat. 2.8.1-5: Servius Tullius, Furius Agrippa,
    /// Quinctius Capitolinus, Camillus, Salvius the Paelignian). Their charge does not falter.
    #[serde(default)]
    pub standard_thrown: Option<bool>,
    /// Fire N volleys then withdraw to `retire_to` (Cowpens militia).
    #[serde(default)]
    pub volleys_then_retire: Option<u32>,
    #[serde(default)]
    pub retire_to: Option<[f32; 2]>,
    /// (art_objective_k) For a bombard order: the place the attack it prepares is to take; the guns
    /// fire on the troops there (Tuning::art_objective_k).
    #[serde(default)]
    pub fire_on: Option<[f32; 2]>,
    /// Feint distance (m); for a shadow order, the distance kept from the shadowed command.
    #[serde(default)]
    pub distance: Option<f32>,
    /// Attack style override.
    #[serde(default)]
    pub style: Option<AttackStyle>,
    /// Force the order to arrive instantly (pre-battle standing orders).
    #[serde(default)]
    pub immediate: bool,
    /// leave_field only: the army's commander-in-chief rides off with this command (his escort):
    /// he is gone from the field for the army (Pompey at Pharsalus, Caesar BC 3.94). Needs Tuning
    /// chief_leaves > 0.
    #[serde(default)]
    pub with_chief: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScriptEntry {
    /// Clock time "HH:MM" the order is *issued* (historically). Default: start.
    #[serde(default)]
    pub at: Option<String>,
    /// Additional condition; order is issued at the first time both hold.
    #[serde(default)]
    pub when: Option<Condition>,
    /// Recipient command id.
    pub to: String,
    /// Issuing command id (default: recipient's parent); courier travels from issuer HQ.
    #[serde(default)]
    pub from: Option<String>,
    pub order: OrderSpec,
    #[serde(default)]
    pub note: String,
    /// (Tuning::sourced_k) the condition re-derived from what the sources say caused the order,
    /// replacing `when` where that was hand-tuned or cannot fire (compensation_inventory.md 5).
    /// Written for `routed` as the men in flight (Tuning::routed_k).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sourced_when: Option<Condition>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sourced_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// Last side to control the zone. The map flag persists when the zone empties.
    ZoneHeld { zone: String, side: String },
    /// The named force has secured the position. Its side must control
    /// it now and the given share of its original men must be standing in it.
    ZoneSecured { zone: String, command: String, #[serde(default = "half")] frac: f32 },
    /// Command's strength (fraction of initial men present & not routed) below value.
    StrengthBelow { command: String, frac: f32 },
    /// Command has (mostly) routed/broken: fraction of its men routing >= frac.
    Routed { command: String, #[serde(default = "half")] frac: f32 },
    /// Any enemy within distance of command centroid (old measure), or, with Tuning::near_gap, any
    /// fighting enemy body within `gap` (else `dist`) of one of the command's fighting bodies,
    /// rectangle to rectangle. `gap` is the threshold re-derived for that measure from the source
    /// distance (triggers_report.md); the centroid `dist` keeps the old behaviour at near_gap 0.
    EnemyNear {
        command: String,
        dist: f32,
        /// If specified, only this opponent and its subordinate commands can
        /// supply the cue. The arm filter still applies within that command.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        enemy: Option<String>,
        /// Restrict the friendly side of the proximity test to bodies counted
        /// by `reached` for the current move or withdrawal. A detached company
        /// still retiring cannot report the enemy at the reformed line.
        #[serde(default)]
        reached_only: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gap: Option<f32>,
        /// Only enemy bodies of this arm count: "foot", "horse", "chariot", "elephant" or
        /// "artillery" (an engine is counted as artillery). For a source whose condition names the
        /// arm, as Polybius 3.115.8-9 does at Cannae: the Libyans wheel when the Roman *legions*,
        /// following the Celts into the centre, have them on both flanks, not when the allied horse
        /// fighting the Numidians beside them comes near. Omitted: any fighting enemy body (old).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<String>,
    },
    /// (Tuning::near_level_k) `enemy_near` with a bearing: an enemy body of arm `kind` (as in
    /// `enemy_near`) within `gap` of one of the command's fighting bodies AND level with or past that
    /// body's front, measured along the command's front axis (the mean facing of its fighting bodies):
    /// some part of the enemy's rectangle at or behind the line of that body's front.
    /// For a source whose condition is that the enemy has come up beside the command, not merely
    /// near it: Polybius 3.115.8 [V] the Romans 'had the Libyans on both flanks', Livy 22.47.7 [V]
    /// 'ad subsidia Afrorum peruenerunt'. At near_level_k 0 it reads exactly as
    /// `enemy_near { command, dist: gap, gap, kind }` under near_gap (the bearing is ignored).
    EnemyLevel {
        command: String,
        gap: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<String>,
    },
    /// The observer sees a force leave its original line toward a named
    /// opponent. Count only the selected arm, against its initial strength.
    /// Used for local follow orders issued before the departure.
    DepartedToward {
        command: String,
        enemy: String,
        observer: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<String>,
        #[serde(default = "half")]
        frac: f32,
    },
    /// Command's leader killed.
    LeaderLost { command: String },
    /// Command's elements are engaged in melee (any).
    Engaged { command: String },
    /// Command's elements have been in melee at some time so far: the fight has been joined, an
    /// event that stays true when the bodies later draw apart (skirmishers evading, a body routed).
    /// For a source whose condition is that a fight began, not that it is going on now (Plutarch
    /// Aem. 18.1-2: the pursuit of the loose horse "brought on a battle", reinforcements were sent
    /// to either side and the engagement became general).
    Fought { command: String },
    /// A body of this command has made melee contact with a body of the named enemy,
    /// including subordinate commands on both sides. `on` selects the enemy's face.
    /// Like `fought`, the event stays true when the two commands separate.
    FoughtWith {
        command: String,
        enemy: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<String>,
    },
    /// Fatigue of command's front elements above value: the highest body-mean fatigue of its fighting
    /// bodies, or with Tuning::fat_front_k the highest front-band fatigue (`fatigue_front`, the
    /// ranks that fight; fatigue_report.md).
    FatigueAbove { command: String, value: f32 },
    /// (Tuning::routed_k scale) share of the command's men giving ground: in flight (feigned
    /// included) or retiring under an order to withdraw or feint (`withdraw`, `volleys_then_retire`).
    /// For a body that retires by plan, which `routed` does not count (Cowpens militia, Morgan's
    /// order to fire and fall back; triggers_report.md).
    Withdrawing { command: String, #[serde(default = "half")] frac: f32 },
    /// (Tuning::reached_k) share of the command's men whose bodies have reached the destination of
    /// the command's current move or withdraw order: the point or slot the order gave them. "Has
    /// retired to the point" (Cowpens, Howard's line; command2_report.md 2). With reached_k 0 it
    /// reads as `withdrawing`.
    Reached { command: String, #[serde(default = "half")] frac: f32 },
    /// Missile troops of the command are (nearly) shot out: the mean remaining ammunition of its
    /// fighting elements that carry missiles is below `frac` of a full load.
    AmmoBelow { command: String, frac: f32 },
    /// Clock time reached.
    After { time: String },
    /// A current, distributed order. Replaced orders and orders still
    /// being processed do not authorize a response.
    OnOrder { command: String, kind: OrderKind },
    All(Vec<Condition>),
    Any(Vec<Condition>),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ZoneSpec {
    pub id: String,
    #[serde(flatten)]
    pub shape: Shape,
    /// Strongpoint: defenders get building/wall terrain bonuses already via terrain;
    /// this flags it for reporting & AI interest.
    #[serde(default)]
    pub key: bool,
}

/// Measurable assertion about the outcome, used by `battlesim eval`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: String,
    #[serde(default)]
    pub desc: String,
    /// Grades A, B and C contribute 3, 2 and 1 evidence points respectively.
    #[serde(default = "grade_b")]
    pub grade: String,
    /// What the check measures for per-battle weighting. Inferred from the
    /// test and its count when absent (see `Checkpoint::aspect`).
    #[serde(default)]
    pub aspect: Option<String>,
    #[serde(flatten)]
    pub test: CheckTest,
}
impl Checkpoint {
    /// The commands this checkpoint is about (for the per-command breakdown).
    pub fn commands(&self) -> Vec<String> {
        match &self.test {
            CheckTest::Losses { command: Some(c), .. } => vec![c.clone()],
            CheckTest::Routs { command, .. }
            | CheckTest::Contact { command, .. }
            | CheckTest::LeaderKilled { command, .. }
            | CheckTest::NoBreakInFormation { command, .. }
            | CheckTest::Position { command, .. }
            | CheckTest::RearShed { command, .. }
            | CheckTest::OnField { command, .. }
            | CheckTest::Disposition { command, .. } => vec![command.clone()],
            CheckTest::Engagement { a, b, .. } => a.ids().into_iter().chain(b.ids()).map(|s| s.to_string()).collect(),
            _ => vec![],
        }
    }
    pub fn aspect(&self) -> String {
        if let Some(a) = &self.aspect {
            return a.clone();
        }
        match self.test {
            CheckTest::Winner { .. } | CheckTest::ZoneHeld { .. } | CheckTest::ArmyBreaks { .. }
            | CheckTest::SimultaneousContacts { .. } => "objective",
            CheckTest::Position { .. } => "position",
            CheckTest::Disposition { .. } => "disposition",
            CheckTest::Engagement { .. } => "contact",
            CheckTest::Losses { count: Some(ref c), .. } | CheckTest::LossRatio { count: Some(ref c), .. } if c == "surrendered" => "surrender",
            CheckTest::Losses { .. } | CheckTest::LossRatio { .. } => "losses",
            CheckTest::LeaderKilled { .. } => "leaders",
            _ => "event",
        }
        .into()
    }
}
/// How much each aspect of a battle counts toward its fidelity, set per battle from what the sides
/// were fighting for (Thermopylae: the pass, not Persian casualties). Disposition and contact default
/// to 3, physical checks to 2, setup to 0 and the other aspects to 1.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grading {
    #[serde(default = "one")]
    pub objective: f32,
    #[serde(default = "one")]
    pub position: f32,
    #[serde(default = "one")]
    pub event: f32,
    #[serde(default = "one")]
    pub losses: f32,
    /// Bodies that gave themselves up. Scored separately from deaths
    /// and prisoner totals only where a surrender check is authored.
    #[serde(default = "one")]
    pub surrender: f32,
    #[serde(default = "one")]
    pub leaders: f32,
    /// where each command stood, faced, and how wide and deep it was at the documented moments
    /// (disposition keyframes): by default three times any other aspect -- a battle whose armies are
    /// in the wrong places is not that battle, whatever its casualty figures
    #[serde(default = "three")]
    pub disposition: f32,
    /// who fought whom, and when (engagement keyframes): three times the minor aspects, like
    /// dispositions -- a battle where the wrong blocks meet, or meet at the wrong hour, is another battle
    #[serde(default = "three")]
    pub contact: f32,
    /// physical plausibility of the run (no bodies through each other, no teleports, bodies facing
    /// the enemy, melee only in contact): computed from the run itself, see `World::physical_checks`
    #[serde(default = "two")]
    pub physical: f32,
    /// keyframes that test only the scenario file or the script, not the simulation: deployment
    /// keyframes (at the start) and pre-contact keyframes at a scripted destination. Reported, not
    /// scored (weight 0 by default); see README, Fidelity
    #[serde(default)]
    pub setup: f32,
    /// Loss checkpoints that define the historical outcome. Each caps the
    /// run's fidelity at its own percentage of credit.
    #[serde(default)]
    pub outcome_checks: Vec<String>,
    /// why these weights (the sides' aims, what the sources are confident about)
    #[serde(default)]
    pub note: String,
}
fn one() -> f32 {
    1.0
}
fn three() -> f32 {
    3.0
}
fn two() -> f32 {
    2.0
}
impl Default for Grading {
    fn default() -> Self {
        Grading { objective: 1.0, position: 1.0, event: 1.0, losses: 1.0, surrender: 1.0, leaders: 1.0, disposition: 3.0, contact: 3.0, physical: 2.0, setup: 0.0, outcome_checks: vec![], note: String::new() }
    }
}
/// Grade points of evidence at which an aspect earns its full weight: two grade-A checks, or three
/// grade-B. An aspect resting on less is one or two observations of what it grades, and a single
/// yes/no check (a leader's fate) would otherwise carry the whole aspect weight and dominate the
/// battle's seed noise.
pub const NOMINAL_EVIDENCE: f32 = 6.0;
/// The weight of a checkpoint by grade: A (must) 3, B (should) 2, C (nice) 1.
pub fn grade_weight(grade: &str) -> f32 {
    match grade {
        "A" => 3.0,
        "B" => 2.0,
        _ => 1.0,
    }
}
impl Grading {
    pub const ASPECTS: [&'static str; 10] = [
        "objective", "position", "event", "losses", "surrender", "leaders", "disposition", "contact", "physical", "setup",
    ];
    /// The aspect's weight in the battle's fidelity, scaled by its evidence: weight x min(1, grade
    /// points of its checks / NOMINAL_EVIDENCE).
    pub fn effective_weight(&self, aspect: &str, evidence: f32) -> f32 {
        self.weight(aspect) * (evidence / NOMINAL_EVIDENCE).min(1.0)
    }
    pub fn weight(&self, aspect: &str) -> f32 {
        match aspect {
            "objective" => self.objective,
            "position" => self.position,
            "event" => self.event,
            "losses" => self.losses,
            "surrender" => self.surrender,
            "leaders" => self.leaders,
            "disposition" => self.disposition,
            "contact" => self.contact,
            "physical" => self.physical,
            "setup" => self.setup,
            _ => 1.0,
        }
    }
}
fn pos_tol() -> f32 {
    200.0
}
fn grade_b() -> String {
    "B".into()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CheckTest {
    /// Legacy declaration. Validated on input, then excluded from all scores.
    Winner { side: String },
    /// A side controls the zone when it has over 75% of the fighting men
    /// whose formation centres are inside it. Check at one time, at the end,
    /// or in at least 95% of samples in the window. A prohibition allows none.
    /// Interval credit is proportional to required coverage.
    ZoneHeld { zone: String, side: String, #[serde(default)] at: Option<String>, #[serde(default)] from: Option<String>, #[serde(default)] to: Option<String>, #[serde(default)] never: bool },
    /// Side or command losses at a time (default end), as a fraction of starting strength unless
    /// `absolute`. The default `count` is "casualties" (killed + wounded + captured). Other choices
    /// are "killed", "captured", "surrendered" (the subset of prisoners
    /// taken by capitulation) and "killed_captured" (killed + captured).
    Losses { #[serde(default)] side: Option<String>, #[serde(default)] command: Option<String>, #[serde(default)] min: Option<f32>, #[serde(default)] max: Option<f32>, #[serde(default)] at: Option<String>, #[serde(default)] absolute: bool,
        #[serde(default)] count: Option<String> },
    /// Ratio losses(a)/losses(b) for sides or commands. Both use the same `count` as `losses`.
    LossRatio { a: String, b: String, #[serde(default)] min: Option<f32>, #[serde(default)] max: Option<f32>, #[serde(default)] at: Option<String>, #[serde(default)] count: Option<String> },
    /// Command routs (>= frac of men routing/broken) within [from, to] (or never).
    Routs { command: String, #[serde(default)] from: Option<String>, #[serde(default)] to: Option<String>, #[serde(default = "half")] frac: f32, #[serde(default)] never: bool },
    /// Command makes melee contact within [from, to].
    Contact { command: String, #[serde(default)] from: Option<String>, #[serde(default)] to: Option<String>, #[serde(default)] never: bool },
    /// Army of side breaks within [from, to] (or never).
    ArmyBreaks { side: String, #[serde(default)] from: Option<String>, #[serde(default)] to: Option<String>, #[serde(default)] never: bool },
    /// Leader killed within window (or never).
    LeaderKilled { command: String, #[serde(default)] from: Option<String>, #[serde(default)] to: Option<String>, #[serde(default)] never: bool },
    /// No element of `command` in given formation gets broken by cavalry melee (squares hold).
    NoBreakInFormation { command: String, formation: String },
    /// Where a command stood: its men-weighted centre (fighting, unrouted bodies) at `at` lies
    /// within `tol` metres of `pos`. Error = metres beyond tol / tol.
    /// `leader`: test the command's leader's position instead of its men's centroid (a general's post).
    Position {
        command: String,
        at: String,
        pos: [f32; 2],
        #[serde(default = "pos_tol")]
        tol: f32,
        #[serde(default)]
        leader: bool,
        /// Replaces the point in scoring. Keep pos for diagnostic plots.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        relation: Option<crate::relation::Relation>,
    },
    /// Rear-first dissolution: by the time the command first routs (>= `frac` of its men; or at the
    /// end if it never does) at least `min` of its rear-band men have slipped away.
    RearShed { command: String, min: f32, #[serde(default = "half")] frac: f32 },
    /// Formed friendly bodies standing on each other's ground: the most pairs of formed (close
    /// order, unrouted) bodies of one side whose footprints, shrunk to 0.9 as in
    /// scripts/analysis/realism_audit.py, intersect, over the per-minute samples of the run, is at
    /// most `max` (default 0). Optionally only `side`. Error = the excess pairs.
    FriendlyOverlap { #[serde(default)] side: Option<String>, #[serde(default)] max: f32 },
    /// Fraction of the command's men still on the field (in any state; not gone off the map, embarked
    /// or destroyed) at time (default end) at most `max`.
    OnField { command: String, #[serde(default)] at: Option<String>, max: f32 },
    /// Disposition keyframe: how a command stood at `at` according to the sources -- where
    /// (`pos`), facing which way (`facing`, degrees, 0 = -y/north, 90 = east, as in snapshots),
    /// over what frontage and depth (`front`, `depth`, metres, outer edges), and how far its
    /// bodies agreed on one front (circular spread of facings, compared with 0 at `spread_sd`).
    /// Each given component has a one-sigma source uncertainty (`*_sd`; defaults: pos 150 m,
    /// facing 20 deg, front max(25%, 30 m), depth max(50%, 20 m)). Depth runs from the front edge
    /// of the foremost body to the rear edge of the rearmost, supports included. The check is the
    /// greater of the normalized centre error (when supplied) and the root mean square
    /// of all normalized component errors. Closeness is exp(-z^2 / 2). Passes at z <= 1.
    /// Measured over the command's fighting, unrouted bodies (see `Disposition`).
    Disposition {
        command: String,
        at: String,
        #[serde(default)]
        pos: Option<[f32; 2]>,
        /// Replaces only the centre term. Other shape checks remain independent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        relation: Option<crate::relation::Relation>,
        #[serde(default = "pos_sd")]
        pos_sd: f32,
        #[serde(default)]
        facing: Option<f32>,
        #[serde(default = "facing_sd")]
        facing_sd: f32,
        #[serde(default)]
        front: Option<f32>,
        #[serde(default)]
        front_sd: Option<f32>,
        #[serde(default)]
        depth: Option<f32>,
        #[serde(default)]
        depth_sd: Option<f32>,
        #[serde(default)]
        spread_sd: Option<f32>,
    },
    /// Require the given engagement IDs' groups, modes and faces to match on
    /// one tick before this army breaks. Individual timing estimates and
    /// grace periods belong to their own checks and do not extend contacts.
    SimultaneousContacts { contacts: Vec<String>, before_break: String },
    /// Engagement keyframe: who fought whom, and when, according to the sources. `a` and `b` are a
    /// command or a list of commands on each side (subordinate commands included). `state`:
    /// - `engaged`: in contact through [from, to] (`to` defaults to the end). The run is scored on
    ///   the share m of the window's minutes in which the pair is engaged; the miss is read as the
    ///   equivalent timing shift (1-m)*L of a window of length L (when m = 0, L plus the distance to
    ///   the nearest contact outside the window; never in contact: z = 4);
    /// - `not_engaged`: no contact in [from, to]; the miss is the minutes in contact inside it;
    /// - `contact_in_window`: at least one matching tick in [from, to]. Outside
    ///   the window the miss is the distance to the nearest contact (none: z = 4).
    /// - `first_contact`: the first contact at or after `from` comes at `at`; the miss is the
    ///   difference (never in contact: the time left to the end, at least 3 sd).
    /// z = miss / sd (`sd` in minutes, default 15) and closeness exp(-z^2/2), as for dispositions.
    /// `mode`: "melee" (default: bodies touching, the engine's contact list, including fugitives
    /// being cut down), "non_fleeing_melee" (neither member of the touching pair was fleeing
    /// at tick start), "missile" (either side's shot or arrows hitting the other) or "any".
    /// `on`: count only contact that strikes `b` on its "flank", "rear" or "flank_or_rear".
    /// Only `engaged` extends a contact by up to 3 minutes. Melee came
    /// in bouts with lulls between them (Sabin, JRS 90, 2000; docs/research/params/melee_bouts_lulls.md),
    /// and a lull is still the same fight.
    Engagement {
        a: Cmds,
        b: Cmds,
        state: EngState,
        #[serde(default)]
        from: Option<String>,
        #[serde(default)]
        to: Option<String>,
        #[serde(default)]
        at: Option<String>,
        #[serde(default = "eng_sd")]
        sd: f32,
        #[serde(default)]
        mode: Option<String>,
        #[serde(default)]
        on: Option<String>,
    },
}
fn pos_sd() -> f32 {
    150.0
}
fn eng_sd() -> f32 {
    15.0
}

/// One command id or a list of them (engagement keyframes).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Cmds {
    One(String),
    Many(Vec<String>),
}
impl Cmds {
    pub fn ids(&self) -> Vec<&str> {
        match self {
            Cmds::One(s) => vec![s.as_str()],
            Cmds::Many(v) => v.iter().map(|s| s.as_str()).collect(),
        }
    }
}

/// What an engagement keyframe asserts about a pair of command groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngState {
    /// in contact through the window [from, to]
    Engaged,
    /// not in contact at any time in the window [from, to]
    NotEngaged,
    /// participation at some point in the window, regardless of earlier contact
    ContactInWindow,
    /// first contact (at or after `from`, default the start) at `at`
    FirstContact,
}
fn facing_sd() -> f32 {
    20.0
}

/// Overlay `o` onto `d`: every field `o` sets wins (including explicit `false`).
pub fn merge_doctrine(d: &mut Doctrine, o: &Doctrine) {
    if o.attack_style.is_some() {
        d.attack_style = o.attack_style;
    }
    if o.auto_square.is_some() {
        d.auto_square = o.auto_square;
    }
    if o.fire_range.is_some() {
        d.fire_range = o.fire_range;
    }
    if o.volleys_before_charge.is_some() {
        d.volleys_before_charge = o.volleys_before_charge;
    }
    if o.controlled_volleys.is_some() {
        d.controlled_volleys = o.controlled_volleys;
    }
    if o.reverse_slope.is_some() {
        d.reverse_slope = o.reverse_slope;
    }
    if o.guns_on_troops.is_some() {
        d.guns_on_troops = o.guns_on_troops;
    }
    if o.pursuit.is_some() {
        d.pursuit = o.pursuit;
    }
    if o.relief.is_some() {
        d.relief = o.relief;
    }
    if o.fire_formation.is_some() {
        d.fire_formation = o.fire_formation.clone();
    }
    if o.assault_formation.is_some() {
        d.assault_formation = o.assault_formation.clone();
    }
    if o.driven.is_some() {
        d.driven = o.driven;
    }
    if o.last_stand.is_some() {
        d.last_stand = o.last_stand;
    }
}

/// (resupply) A missile body's supply point: `at` map position, `loads` further loads per body
/// (1 load = the unit's quiver as `ammo` counts it), `handle_s` seconds to take one up.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SupplySpec {
    pub at: [f32; 2],
    pub loads: f32,
    /// One load (quiver) as a share of the weapon's `ammo`; with resupply on it also replaces the
    /// group's starting `ammo` (what a man carries on him). Default 1.
    #[serde(default)]
    pub quiver: Option<f32>,
    #[serde(default)]
    pub handle_s: Option<f32>,
    #[serde(default)]
    pub note: Option<String>,
}
