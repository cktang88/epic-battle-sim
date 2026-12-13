//! Global tuning constants. Every number here is a calibration knob, with a
//! default from docs/research and overridable per scenario (`"tuning": {...}`)
//! for sensitivity analysis.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Tuning {
    // ---- fire
    /// Global multiplier on direct-fire hit probability (Rowland battle degradation already in tables).
    pub fire_mult: f32,
    pub art_mult: f32,
    /// Shooter quality effect: p *= q_lo + q_span*quality
    pub fire_q_lo: f32,
    pub fire_q_span: f32,
    /// Fire cone half-angle tangent (files can engage targets within this lateral spread).
    pub fire_cone: f32,
    /// Fire arc half-angle (degrees) relative to facing.
    pub fire_arc_deg: f32,
    /// Smoke visibility: vis = 1/(1 + smoke*k)
    pub smoke_k: f32,
    pub smoke_half_life_s: f32,
    /// Ricochet multiplier for roundshot on wet ground (1 - wet*k).
    pub ricochet_wet_k: f32,
    /// Max files a single roundshot can strike.
    pub roundshot_max_files: f32,

    // ---- melee
    /// Global melee casualty scale. 1.95 is a unit conversion, not a fit (melee_rate_report.md):
    /// ~5% victor dead over ~150 min of fighting (Krentz GRBS 1985 p. 18; Sabin JRS 2000 p. 4) per
    /// engaged man (2 of 8 ranks fight, x4) as casualties (kill share 0.11, Caesar BC 1.46) gives
    /// 0.0121 casualties per engaged man-minute; the fresh hoplite-on-hoplite rate at 1 is ~0.0062.
    /// The old 0.1 read that band per man of the army as casualties (both conversions left out).
    pub melee_mult: f32,
    /// Casualty multiplier taken when attacked in flank / rear.
    pub flank_mult: f32,
    pub rear_mult: f32,
    /// Reach advantage: shorter weapon's effect when reach gap > reach_gap_m and long side intact.
    pub reach_gap_m: f32,
    pub reach_penalty: f32,
    /// Pursuit lethality multiplier.
    pub pursuit_mult: f32,
    /// Fraction of routers in contact with pursuers who are captured rather than cut down.
    pub capture_frac: f32,
    /// Lull threshold: both sides above this fatigue break contact (Sabin pulse).
    pub lull_fatigue: f32,
    /// Bout-end rate per min per unit of push magnitude (Sabin: flurries 'brief'). PROVISIONAL.
    pub bout_end_k: f32,
    /// Step back to the 'safety distance' of a few yards (Sabin p. 14), m.
    pub bout_step_m: f32,
    /// Pause after a bout before contact can resume, s (Goldsworthy/Appian BC 3.68: draw breath). PROVISIONAL.
    pub bout_lull_s: f32,
    /// 1 = pursuing foot runs at the fugitives' pace (0.85 run), 0 = full run (before).
    /// Default 1 (C6, 2026-12-09): du Picq; Thuc. 5.73.4, 4.96.8. 15 x 2 78.8 -> 79.1, inv 0
    /// (switch_debug_fire_dead_report.md).
    pub foot_pursuit_k: f32,
    /// (last_wounded_k) 1 = the wounded of a body of a `last_stand` command that is gone at the end
    /// (destroyed, not fighting) on a field the enemy holds are counted dead: no one carried them off
    /// and they had refused to yield (Hdt 7.225.3, 7.229-232 [V]: none at the pass lived). Takes effect
    /// only with last_stand_k. 0 = off. Default 0; the flip with last_stand_k is a gate candidate
    /// (circ_thermopylae_report.md 14).
    pub last_wounded_k: f32,
    /// (own_melee_k) 1 = archers do not arc their arrows over their own men locked hand to hand with
    /// the target when, by the engine's scatter (World::own_melee_risk), more of them would fall among
    /// their own than strike the enemy. The sources show the bow before the lines close and against a
    /// held position, the same men fighting hand to hand once they close (Hdt 9.61-62 [S]; 7.223-225
    /// [V]); Arrian's rear ranks throw overhead only at a few paces (Ektaxis [S]). 0 = off.
    /// Default 1 (adopted: local 15 x 24 seeds +0.3, neutral; Thermopylae +2.6; inv 0 on 15 x 1-4;
    /// audit seeds 1-2 no worse; circ_thermopylae_report.md 12).
    pub own_melee_k: f32,
    /// (chief_leaves) 1 = a `leave_field` order marked `with_chief` takes the side's commander-in-chief
    /// off the field with that command: he counts as fled (the army's resolve to stand is no longer
    /// his, and his flight shakes it as a coward general's does). Pompey, seeing his horse routed,
    /// rode to his camp and left the battle to itself (Caesar BC 3.94; Plut. Caes. 45.7, Pomp. 72.1;
    /// Appian BC 2.81). The engine cannot otherwise order the army commander's own token. 0 = off.
    pub chief_leaves: f32,
    /// 1 = a supporting friend must stand behind our frontage (second line), 0 = anywhere 30 m back.
    pub support_lateral: f32,
    /// 1 = leader initiative waits while the script holds an order for the command (bug hunt 1 #5).
    /// 2 = also while the script holds an order for any command under it: a wing commander whose
    /// divisions still have their planned orders to come does not throw the wing in on his own
    /// initiative (Waterloo: Ney's 12:04 attack on La Haye Sainte took the left wing in before
    /// Napoleon's 13:00 attack; docs/research/review/waterloo_review.md). Default 2 (A/B +3.1 at 4
    /// seeds, engine_realism_report.md).
    pub plan_waits: f32,
    /// (bug hunt morale) 1 = plan_waits also counts a scripted order already sent and still with
    /// the courier (fired, not yet received); 0 = old (only orders not yet fired).
    /// Adopted (default 1): adoption_sweep_report.md 1.
    pub plan_transit: f32,
    /// (bug hunt morale) 1 = an immediate order (spec.immediate: the general retreat, a scripted
    /// voice order) reaches sub-commands at once when the parent distributes it, instead of being
    /// re-issued to them with the processing delay and the leaderless succession delay. 0 = old.
    /// 2 = only for a broken army (the general retreat), not for scripted immediate orders.
    /// Adopted (default 2): adoption_sweep_report.md 1.
    pub retreat_imm: f32,
    /// (bug hunt morale) 1 = a parent's distributed order does not overwrite a sub-command's own
    /// order that was issued after it (the newer, more specific order stands). 0 = old.
    /// Adopted (default 1): adoption_sweep_report.md 1.
    pub cascade_k: f32,
    /// (command fix) 1 = a leader killed, or fled, is succeeded: after the succession delay the
    /// next in the chain takes the command with his own quality (aura, leadership, initiative and,
    /// for the chief, the army's resolve). The scripted `successor` if he is on the field (delay
    /// 0-5 min, taken as 5), else the senior subordinate (the leader of the largest sub-command at
    /// the shallowest level), else the command's own senior officer with the engine's leaderless
    /// skill (0.3) and the scenario format's default qualities; a subordinate who moves up hands his
    /// own command to his next in turn at once. command_control.md 3 (scripted successor 0-5 min,
    /// unscripted 30-120 min) and 5 ("the successor is the scripted name or the senior surviving
    /// subordinate, activated after the succession delay"). 0 = old (the command stays leaderless).
    /// Adopted (default 1): adoption_sweep_report.md 1.
    pub succ_k: f32,
    /// (command fix) 1 = the `enemy_near` script condition measures the nearest gap between the
    /// command's bodies and the enemy's (rectangle to rectangle), as a man in the line would see
    /// it; 0 = old (command centroid to enemy body centres: `enemy_near 70` of a 1 km line could
    /// never fire).
    /// Under near_gap a condition's own `gap` threshold (re-derived from the source distance for
    /// the gap measure, triggers_report.md) is used where the scenario gives one, else `dist`.
    /// Adopted (default 1) with every enemy_near threshold re-derived for the gap measure
    /// (triggers_report.md item 2); the centroid `dist` is kept for near_gap 0.
    pub near_gap: f32,
    /// (fat_front_k) 1 = the `fatigue_above` script condition reads the front band of each fighting
    /// body (`Element::fatigue_front`, the ranks that exchange blows), which is what tires in melee;
    /// 0 = old (the body mean, which the standing rear ranks hold below 0.5: Cannae car_centre and
    /// the Pharsalus first lines never reached their thresholds; fatigue_report.md, "Scenario
    /// triggers"). Scenario thresholds read on this scale: triggers_report.md item 1. Adopted (default 1).
    pub fat_front_k: f32,
    /// (command fix) 1 = a body that rallies re-forms and holds: its rally fails back into flight
    /// if its morale falls below the rout threshold while it re-forms; once re-formed its state is
    /// read from its morale (not set to Shaken whatever it is); and foot do not go straight back
    /// in on the attack order they broke under: they hold where they re-formed until steady again
    /// (or a fresh order comes), then go back under the standing order, as William rallied his
    /// men and led them back (horse keep rally_recharge: a fresh order only). Holding until a
    /// fresh order alone left rallied foot standing idle for the rest of the day (Hastings: the
    /// Norman foot from 10:45 to dark) and stacked on the spot where they rallied (audit overlap
    /// +3.2 and holes +2.7 per snapshot over the suite). Du Picq: the fugitives flee "until
    /// sufficient distance ... or supporting troops, permits of a rally" (dupicq_battle_studies.md,
    /// lines 5991-5993); Monstrelet I.147 (the French wings did not come back of themselves; the
    /// rearguard's last charge was a new order); Waterloo, d'Erlon's rallied corps re-formed and was
    /// sent in again by a new order (script_audit.md, waterloo 23). 0 = old.
    /// 2 also re-forms a line of foot on its previous attack's assigned stations when an
    /// automatic follow-up reaches it during a rally. At Pharsalus s1 the rally position
    /// put a slot 566 m off-map (detached_rally_report.md). Xenophon, Anabasis 1.10.10,
    /// describes re-forming for another advance. The exact offsets come from the old order.
    /// Adopted (default 1): adoption_sweep_report.md 1.
    pub rally_k: f32,
    /// 1 = on a Keep withdrawal, count formed foot still returning from a rally
    /// beyond the new line at their active Hold station for layout only. In
    /// Cowpens seed 3 one returnee pulled the centre back 107 m and sent four
    /// companies forward. Howard describes retiring the line to Morgan's point
    /// (conduct/cowpens.md §4.6). 0 uses all current centres.
    pub withdraw_slot_k: f32,
    /// (command fix) 1 = panic contagion (the survey of fleeing friends and the shock of a new
    /// rout) measures the gap from the witness to the nearest part of the other body, as
    /// perception does, not centre to centre: a 400 m cavalry line routing beside a battalion is
    /// seen by it. 0 = old.
    /// Adopted (default 1): adoption_sweep_report.md 1.
    pub contag_gap: f32,
    /// (command fix) 1 = the commander-in-chief is the leader of the command the scenario names in
    /// its side's `chief` (sourced per battle), where it does; 0 = old (the first command with a
    /// leader breadth-first, which depends on the order the commands are listed in: at Hastings it
    /// made Earl Gyrth the English chief, and his death broke the army at 10:51).
    /// Adopted (default 1): adoption_sweep_report.md 1.
    pub chief_k: f32,
    /// 1 = a leader whose whole command is in flight goes with its largest body (bug hunt 1 #3).
    pub leader_follows: f32,
    /// 1 = a flank threat needs an enemy closing on the flank (moving toward us, charging, or within
    /// 10 m); 0 = any enemy facing the flank within 150 m (before).
    pub flank_closing: f32,
    /// 1 = a flank is covered by a friend on that side whose gap to us is under max(30 m, our width).
    pub flank_interval: f32,
    /// 1 = mounted skirmishers with missiles ride back out when foot comes within half their range.
    pub ha_standoff: f32,
    /// Bit flags: a flank threat needs an enemy FREE to attack the flank (du Picq: the flank attack is
    /// made by a body not itself engaged; Sabin, The Face of Roman Battle: lines locked in combat
    /// cannot manoeuvre). 1 = an enemy in contact with another of our bodies is fixed, no threat;
    /// 2 = an enemy with one of our formed bodies within 30 m off its own flank or rear (standing in
    /// an interval of our line, between two fronts) is no threat; 4 = a threat not closing on us
    /// weighs less the farther off it stands (1 at 20 m, 0.2 at 150 m); 8 = an enemy facing us
    /// head-on (within 45 deg of opposite to our front) is a frontal foe, not a flank threat;
    /// 16 = a waiting enemy (no contact, not shooting) with its own line before it, between it and
    /// us, is a reserve, no threat. Recommended 27 (1+2+8+16); 0 = off (before).
    pub flank_free: f32,
    /// 1 = horse archers (mounted, loose order, bow that shoots on the move) ride clear of any formed
    /// foot within its charge reach or charging them, every tick and in any mode, choosing the line of
    /// retreat that keeps them furthest from all the foot and inside the field (not straight back into
    /// a corner); 0 = off (the ha_standoff check only against the attack target, at decision time).
    pub ha_evade: f32,
    /// 1 = horse archers shoot as a swarm: to any side (the 'Parthian shot' over the croup, Plutarch,
    /// Crassus 24.6), from their whole bowshot band (beyond the foot's reach) and with the riders
    /// rotating through the firing line (about half the men loosing at any moment, not only the
    /// first two ranks of the box); 0 = off.
    pub ha_shot: f32,
    /// 1 = horse archers riding round formed foot (not charging it) are a missile threat to it, not a
    /// flank attack -- as light foot skirmishers already are; 0 = off.
    pub ha_flank: f32,
    /// 1 = an enemy beyond 60 m with no terrain line of sight (crest, wood, village) is not perceived.
    pub los_perceive: f32,
    /// Max frontage (m) of an open-order body (file_w >= 2); beyond it the body deepens. 0 = off.
    /// PROVISIONAL 250 m.
    pub loose_max_w: f32,
    /// With los_perceive: an enemy last seen within this many seconds and since moved < 150 m is
    /// still perceived (PROVISIONAL 600 s).
    pub los_memory_s: f32,
    /// 1 = a loose-order body (file_w >= 2: skirmishers, loose horse) does not swing its footprint
    /// into an enemy body it is clear of when it turns: the men face about individually inside the
    /// ground they hold (a swarm has no pivot flank), so a 500-horse swarm 600 m across that turns to
    /// ride off does not sweep its far end through the enemy line. 0 = the footprint rotates as a
    /// rigid bar about its centre and can create contact by turning alone (before).
    pub loose_turn_clear: f32,
    /// 1 = (with ha_evade) horse archers also ride clear of close-order enemy horse that is charging
    /// them or within its charge reach, at the gallop (not the canter they use against foot): the
    /// Parthians "turned and fled" before Publius' horse and shot as they went (Plutarch, Crassus
    /// 25.3-4; Dio 40.21-22), steppe horse archers gave way before heavier horse rather than stand
    /// (Maurice, Strategikon 11.2 on the Scythians). 0 = they evade foot only (before).
    pub ha_evade_cav: f32,
    /// Metres: a commander who does not lead from the front keeps his post at least this far from
    /// any enemy body, stepping back along his line of retreat from the median of his command until
    /// it is clear. The median of an army that surrounds its enemy lies on the enemy (Carrhae-type
    /// envelopments, a ring round a square or laager); the general watched from outside the ring
    /// (Onasander 33: the general should not fight hand to hand; Plutarch, Crassus 26-27 has Surena
    /// directing, never in bowshot). 0 = post at the median + fixed offset (before).
    pub leader_post_clear: f32,
    /// Metres: the greatest frontage of a loose-order mounted skirmisher body (horse archers,
    /// javelin horse); a wider body keeps its ground area (file_w x rank_d per rider) but is drawn
    /// deeper. A swarm shooting on the move rides in a circulating ring or files, not a two-deep line
    /// (Arrian, Tactica 40, the 'Cantabrian' ride; Plutarch, Crassus 24: the Parthians rode round the
    /// square in bands), so 500 riders do not form a rigid bar 600 m long whose ends brush the enemy
    /// whenever its centre keeps its distance. 0 = frontage from the formation's ranks (before).
    pub swarm_front_m: f32,
    /// 1 = horse archers (with arrows left) who end a feigned flight turn on their pursuers with the
    /// bow, not the sword: they wheel and shoot them down while the heavy horse charges (Plutarch,
    /// Crassus 25.4-5: the Parthians before Publius turned, rode round his men and shot them in the
    /// dust while the mailed horse came on; Herodotus 4.128 and Maurice, Strategikon 11.2 on the
    /// steppe tactic). 0 = every feint ends in a shock charge (before).
    pub feint_shoot: f32,
    /// 1 = (with ha_evade) horse archers in hand contact with foot alone ride off out of it: foot
    /// cannot hold horse that will not stay (Xenophon, Hipparchicus 8.5-7 and Cyropaedia 1.4; the
    /// Parthians never let Crassus' foot come to grips, Plutarch, Crassus 24.4-6, Dio 40.22). They take
    /// the blows of that moment and lose some order. 0 = once touched they fight it out (before).
    pub ha_disengage: f32,
    /// (skirm_retire_k) Loose-order missile foot falls back before formed close-order foot, behind
    /// its own line. Light troops shoot, then retire through the intervals of their own line or
    /// round its flanks before the formed foot reaches them, and rally behind it: at Cannae the
    /// light troops skirmished and withdrew (Polybius 3.113.6-3.114.1 [V]); the velites at Zama
    /// fell back through the lanes and to the rear (Polybius 15.9.9, 15.12.3-4; Livy 30.33.3,
    /// 30.33.15 [V]); the psiloi "retire through the intervals" (Asclepiodotus 6.1, Arrian
    /// Tactica 2.10 [V]). The body withdraws when a formed foot enemy coming on is inside
    /// `inf_charge_dist + v_run * 60 / rof`: the distance from which formed foot launches its
    /// charge, plus what the charge covers at the enemy's run while the skirmisher finishes its
    /// cast (one shot interval of its own weapon, the `rof` of the weapon data). It disengages
    /// from a skirmish melee to do so. Cavalry still catches it (the cavalry evasion is
    /// unchanged). 0 = only the 70 m centre-of-mass evasion, which a body in melee never runs.
    pub skirm_retire_k: f32,
    /// Experimental at 1 under lattice_k 3. Loose missile foot follows its
    /// occupied cells, rounds a closed friendly line on the way out and
    /// checks the ground it needs to re-form when evading. Ordered retreats
    /// and relief passages retain their own rules.
    /// Livy 30.33.3 and Polybius 15.9.9 describe light foot using intervals.
    /// Without the fit, slingers behind a friendly line can shoot from a frame
    /// 224 m ahead of their men. Keep 0 while evasion can stall among
    /// friendly reserves (skirmisher_advance_report.md).
    /// 2 also fits loose javelin cavalry to its cells. With a friendly
    /// line blocking all riders, the unfitted frame can register casualties
    /// while their nearest cells are still 295 m away (same report).
    pub skirm_advance_k: f32,
    /// 1 = ha_standoff (stand-off at bowshot, no gallop disorder for the loose swarm, foot it can
    /// outride is no flank threat) applies to horse archers only -- a bow that outranges the foot's
    /// charge -- as the other horse-archer switches already do. Javelin horse must ride inside the
    /// foot's charge reach to throw at all (javelin 35 m against a 70 m charge): held off at 84-100 m
    /// they never throw; the Numidians at Cannae closed with the allied horse, "attacking now on one
    /// side, now on another" (Polybius 3.116.5-6), and fought hand to hand at need (Livy 22.48,
    /// 22.47 on the horse fighting dismounted); Xenophon's javelin-man rides in to throw
    /// (Hipparchicus 8.10). 0 = every loose mounted skirmisher with missiles takes the horse
    /// archer's stand-off rules (before).
    pub ha_bow_only: f32,
    /// (jav_horse) Javelin light horse (loose order, mounted skirmishers whose missiles are thrown,
    /// not shot: Numidians) skirmish with formed bodies instead of standing to them. "The Numidians
    /// ... neither inflicted nor suffered much because of their peculiar way of fighting, but kept
    /// the enemy's horse out of action by attacking them from all sides" (Polybius 3.116.5-6); the
    /// same at the Bagradas and the Trebia (Polybius 1.34, 3.73). 1 = (a) such a body touched by
    /// formed foot or close-order horse rides off at once (it is faster, and in loose order has no
    /// ranks to break); (b) it flees formed horse or foot only when they come on at it within twice
    /// its throwing range, instead of from 200 m (generic skirmisher evasion), so it can ride in to
    /// throw; (c) with its javelins gone it hovers at 60-120 m, a threat, without riding in; (d) like
    /// the horse archer's swarm it has no ranks to lose at the gallop (loose_k); (e) charged by horse
    /// it outruns, it rides off instead of breaking before the charge; (f) free of contact it is not
    /// outflanked by bodies it outrides. Numidian strength at 08:00 at Cannae (seeds 1-4, of 3,500):
    /// off 2,864/1,174/2,419/1,747, on 3,476/3,472/3,010/3,056. 0 = off.
    pub jav_horse: f32,
    /// 1 = (with ha_evade) horse archers fight horse and chariots from bowshot as they fight foot:
    /// they stand off inside their bowshot (not at the javelin horseman's or foot archer's 'effective
    /// range') and shoot; they ride clear of close-order horse or chariots that come on at them
    /// (charging, or closing on them) within twice their charge reach, and of standing horse only
    /// inside the foot's charge reach. A horse archer outruns heavier horse that has to start from a
    /// stand, so standing horse 100 m off is a target, not a threat: Dahae and Scythian horse
    /// archers shot the Indian chariots and the Indian left wing (Arrian, Anabasis 5.14.3, 5.16.4),
    /// the Parthians shot Publius' Gauls and fled from their charges shooting (Plutarch, Crassus 25),
    /// and the Scythians yield to a charge and turn when it stops (Maurice, Strategikon 11.2).
    /// Before (0), any horse or chariot within 200 m of a skirmisher put it to flight (and with
    /// ha_evade_cav standing horse within 170 m), farther than the bow carries (150 m): the swarm
    /// rode to and fro and never shot at horse.
    pub ha_band: f32,
    /// 1 = (with loose_turn_clear) a loose body's turn resolves instead of freezing: a turn of more
    /// than a right angle is made as an about-face -- each rider or skirmisher turns where he stands,
    /// so the body keeps the very ground it holds and nothing sweeps (the swarm has no pivot flank;
    /// close-order foot already face about this way) -- and only the remainder is a rotation; if
    /// that remainder would swing the footprint into an enemy it is clear of, the body wheels about
    /// its end nearest that enemy (the near riders hold, the far end comes round) when that is
    /// clear, and otherwise keeps its facing for the moment. 0 = a blocked turn leaves the body
    /// facing the old way, and a swarm in flight or riding off with the enemy close behind it can
    /// stay faced toward him the whole way (before).
    pub ltc_pivot: f32,
    /// How much each contact's pressure is discounted by the share of the body's front it engages
    /// in the summed-per-front push contest: 1 = as since aa47ccb; 0 = not at all. `melee_power`
    /// already scales pressure by the contact width, so 1 discounts frontage twice (Marathon
    /// root-cause analysis: wide hoplite bodies lose the shove to narrow deep blocks).
    /// Only read when push_bal_k is 0 (push_bal_k = 1 by default supersedes it).
    pub push_share_k: f32,
    /// 1 = the push contest is decided by the total pressure on each body's front (aa47ccb); 0 = pair
    /// by pair, as before aa47ccb.
    pub push_sum_k: f32,
    /// 1 = the push contest compares each body's total pressure received with its total pressure
    /// given (balance of its whole front), without the share discount; 0 = as before (push_sum_k /
    /// push_share_k decide). See combat.rs melee_pair.
    pub push_bal_k: f32,
    /// Gap (m) inside which foot with stand-off missiles (bows, slings, crossbows: range > 60 m)
    /// cannot shoot at a formed enemy facing them: they are within a lunge of his spears and need
    /// their hands for shield and spear (Hdt 9.62: at Plataea the Persians "dropped their bows" once
    /// the Spartans closed). 0 = off (they shoot at any range, as before).
    pub close_fire_m: f32,
    /// 1 = trajectory-true line of fire past friends (docs/research/params/gunpowder_eras.md 3):
    /// each weapon is masked by friendly bodies on its own path, not the unit's flattest one.
    /// Howitzer shell (and any `indirect` weapon) is fired at 5-15 deg elevation and drops over
    /// friends: never masked (Hughes, Open Fire 1983, ch. 1; Duffy, Army of Frederick 1974, on the
    /// Prussian howitzer's high-angle fire). Roundshot follows its arc: height above the
    /// muzzle-target chord 4 H t (1-t), H = g R^2 / (8 v^2) (v = weapon `mv`), so at long range a
    /// gun fires over a body close before it, at short range (flat, point-blank) it cannot; the
    /// shot must clear heads by 1 m + 2 mrad of the distance (vertical dispersion; Mueller 1811 /
    /// v. Decker 1823 graze scatter, artillery.md). Canister is a flat cone: chord only. Guns'
    /// muzzle height 1.1 m (trunnion height of a field carriage). 0 = old: one unit-wide straight
    /// line from eye height for every weapon.
    pub traj_k: f32,
    /// 1 = a friend masks a line of fire wherever the ray crosses its box (exact segment-box
    /// clipping). 0 = old: the ray is sampled every 6 m, so a two- or three-deep line (2-3 m deep)
    /// is missed by most rays and guns and muskets fire through their own line (found with
    /// scenarios/tests/guns_over_crest.json: a battery fired through a line 100 m before it).
    pub mask_exact: f32,
    /// > 0 (with traj_k): missiles (bows, crossbows, slings, javelins) are masked by friendly
    /// bodies on their line of fire too, as bullets and roundshot are. Flat-trajectory missiles
    /// (crossbow, javelin, pilum, axe, bolt engine) are blocked where a friend stands in the way;
    /// bows and slings (weapon `lob`) shoot the masked share at a high arc over the friends at
    /// mask_missile times the aimed effect. Maurice, Strategikon II.6 (Dennis p. 27): archers
    /// behind four ranks "are forced to shoot up high because of all the men in front of them,
    /// and the result is that their arrows are ineffectual"; Arrian, Ektaxis 13-18: foot archers
    /// in the ninth rank shoot over eight ranks of legionaries; the English archers at
    /// Bannockburn, behind their own horse, were stopped from shooting for fear of hitting
    /// them (Black 2005 via fire_masking.md). The size of the loss is not in the sources
    /// (fire_masking.md "overhead vs flat: not found"): 0.3 [E] for "ineffectual" fire --
    /// unsighted, range-estimated, plunging on a block rather than aimed at a man.
    /// Rays run from each of the shooter's files to the part of the target straight before it,
    /// and only a friend nearer the target than the shooter masks (tactics::fire_clear_rays).
    /// Debug: BSIM_DEBUG_FIRE=MASK prints every masked missile shot.
    /// 0 = old: missiles shoot through their own lines.
    pub mask_missile: f32,
    /// (art_husband_k) A battery husbands its ammunition to last the day. On a target beyond its
    /// effective range (where the table's hit chance is half the point-blank one: 6-pdr ~720 m, 9-pdr
    /// ~800 m; artillery.md S1 gives 550-825 and 725-825 m) that is not coming on toward the guns,
    /// roundshot and shell are fired no faster than (rounds left per gun) / (minutes of daylight left,
    /// floor 30); on a body approaching (closing > 0.3 m/s) or within effective range, at the full
    /// battle rate. Sources: Wellington's order at
    /// Waterloo, "not to engage with artillery, but to fire only when bodies of troops came under their
    /// fire", carried to every battery and "literally obeyed" (Duncan, History of the Royal Regiment
    /// of Artillery II, 1873, App. A pp. 452-453); Frazer's injunction to Mercer "to economise our
    /// ammunition" (ibid. p. 461; Mercer, Journal, 1870); Mercer's "slow, deliberate fire" at long
    /// range (Journal I p. 301). Stock: a 9-pdr brigade carried 116 rounds a gun, 84 more in each of
    /// two reserve waggons (Duncan II ch. XX pp. 343-344, Cairnes's brigade 1813); 50 rounds a gun in the limbers (Mercer
    /// I p. 265). Check: the British artillery expended 10,400 rounds at Waterloo, Sandham's brigade
    /// 1,100, Whinyates's troop 612 (Duncan II p. 438) -- about the stock carried, over the whole day.
    /// Adopted (art_fire_report.md: Waterloo 24 seeds 77.5 -> 76.7, others identical; inv 0; audit
    /// within noise). 0 = old (full rate at any range, batteries duel batteries).
    pub art_husband_k: f32,
    /// (art_resupply_k) A battery with a `supply` (the army's reserve of gun ammunition: `at` the
    /// park, `loads` further full stocks a gun, `handle_s` the exchange at the guns) that has shot its
    /// stock out does not limber up and go back as missile foot do: the reserve waggons come up to it
    /// at the battery's own draught pace (the unit's `walk`) and are exchanged at the guns, and it
    /// fires again. Sources: Sandham's brigade fired 1,100 rounds at Waterloo (Duncan, History of the
    /// RA II p. 438), more than its six guns carried with them (116 a 9-pdr plus two reserve waggons of
    /// 84: Duncan II pp. 343-344); Mercer: "supplies of ammunition had been sent to us during the
    /// action" (Journal I, the morning after), and the waggons were to be "supplied by my sending for it"
    /// to the depot on the Brussels road (I p. 265); Bull's troop "short of ammunition" in the evening
    /// (Duncan II p. 435); after the battle Wood still had "over 20,000 rounds" for 123 pieces (Duncan
    /// II p. 436): the reserve held at least a further full stock a gun. Guns never walk back to a
    /// supply point (resupply_due). Adopted (art_fire_report.md 6). 0 = old (a shot-out battery stays
    /// silent).
    pub art_resupply_k: f32,
    /// (art_objective_k) Guns under a bombard order that names the place the attack it prepares is to
    /// take (`fire_on`) choose, among the bodies in range and in sight, the one that lies most nearly
    /// between them and that place (the least sum of the distance from the guns and the distance from
    /// the place), not the nearest: they fire on the troops holding the objective. Source: Napoleon's
    /// order of 11:00 on 18 June 1815, "the attack will commence by seizing the village of
    /// Mont-Saint-Jean ... These twenty-four guns will fire on the troops at Mont-Saint-Jean, and Count
    /// d'Erlon will commence the attack" (Houssaye, 1815 Waterloo, tr. 1900, p. 185 [V]); the battery's
    /// fire on Picton's and Bylandt's brigades "severely felt" (Siborne 1848 pp. 392-393 [V]). A cavalry
    /// body closing within 300 m is still met first. Only orders with `fire_on` are affected.
    /// 0 = old (nearest body).
    pub art_objective_k: f32,
    /// (sq_gap_k) A formation with `sub_ranks`/`sub_gap` (FormationDef) is drawn with the open ground
    /// between its sub-units: a regiment in close column of squadrons is as deep as its squadrons
    /// (2 ranks each) plus the distance between them. Source for the Napoleonic cav_column: the French
    /// cavalry ordonnance of 6 December 1829 (Evolutions de regiment, art. 811-818: in close column
    /// each squadron halts "a 12 pas (12 metres) de l'escadron qui precede"; squadrons of 48 files in
    /// two ranks, the rear rank one pace from the front), the regulation that replaced the provisional
    /// ordonnance of 1804 (its text not found). The British 1799 Instructions and Regulations for the
    /// Cavalry put one horse's length between squadrons in close column (S. 54, Close Column). 0 = old (a solid block).
    pub sq_gap_k: f32,
    /// (hollow_sq_k) Roundshot through a hollow square counts the men of the two faces the ball
    /// crosses, 2 x ranks x lane / file_w, not the square's men spread evenly over its whole area
    /// (path x men / area), which counts the hollow as full and, for the 4-deep square, about doubles
    /// the men in the ball's path. The square is drawn hollow already (world.rs recompute_dims: n ranks
    /// round a side L, L = men x file_w / 4n + n x rank_d). Derived from that geometry, no constant.
    /// Siborne (1848 p. 445 [V]) describes the 4-deep British squares: 'front ranks kneeling, and the
    /// second at the charge ... over which the rear ranks were ready to fire'. 0 = old (solid block).
    pub hollow_sq_k: f32,
    /// (graze_k) Roundshot meets the real ground (sim::graze): the descent angle by range from the
    /// ball's flight with drag (weapon shot_kg, mv), the first grazes scattered about the target
    /// (sigma 0.075 r, von Decker 1823), the incidence = descent + slope of the ground along the line
    /// of fire at the target and short of it, and on the soft share of the ground (wetness x
    /// mud_sens) a ball steeper than the critical ricochet angle (18 deg / sqrt(rho ratio), 9.4 deg
    /// on saturated soil) buries: the hits that came by a bound from a short graze (11 of 16 at a
    /// man's height on firm ground, von Decker Table 12) are lost and a ball grazing inside the body
    /// strikes only the files within h / tan(incidence) before it. Where the ground at the target
    /// falls away faster than the ball comes down (a reverse slope; the descent counts the gun's
    /// height above the target, dz / r) the bounds from short grazes go over the men and the ball is
    /// under head height for only h / tan(-incidence) of the body (graze.rs 5; the old rev_slope_k,
    /// merged here: Hughes, Open Fire; Muir 1998 pp. 30-32). Replaces the flat
    /// 1 - wet x mud_sens x ricochet_wet_k for weapons with shot_kg. 0 = old (default: gated 15 x 24 -1.5
    /// not WORSE, inv 0, but the realism audit worse: idle_off, holes, face3; graze_report.md).
    /// Default 1 (C6, 2026-12-09; reverse slope merged in): Austerlitz/Cowpens/Waterloo 15 x 2 76.1 -> 76.9, the
    /// rest fire no roundshot; inv 0 (switch_debug_fire_dead_report.md 3).
    pub graze_k: f32,
    /// > 0: foot under a `reverse_slope` doctrine lie down while only enemy guns (no foot or horse
    /// within 250 m) bear on them and they are not moving: incoming roundshot and musketry hit
    /// 1/(1+3k) as often (a prone man is ~1/4 of a standing target; the ball passes over him except
    /// where it grazes), canister (low, ricocheting balls) 1/(1+k). Wellington's battalions lay down behind the crest at Waterloo
    /// ("Up Guards...", Siborne 1844; Muir 1998 p. 31; Haythornthwaite, Wellington's Infantry).
    /// The doctrine flag existed but nothing used it. 0 = off (old).
    /// Default 1 (C6, 2026-12-09): 1/(1+3k) = 1/4, a prone man ~1/4 of a standing target. Waterloo 15 x 2 77.9 ->
    /// 80.5; inv 0.
    pub prone_k: f32,
    /// Share of morale recovery (officers, leader aura, support, formation) withheld while a body is
    /// face to face with a formed enemy (contact, bout lull, or within 2 x bout_step_m). 0 = off;
    /// 0..1 = that share withheld; 2 = all withheld, but only from a body driven back in the last
    /// 3 x bout_lull_s; 3 = recovery offsets only the fear terms (flank, contagion, unanswered
    /// fire, army, fatigue), never the blow terms (losses, being pushed).
    pub contact_rec_k: f32,
    /// 1 = at close quarters a formed foot body in a line closes straight ahead on what is before its
    /// frontage instead of sliding sideways onto the enemy body's centre; 0 = as before.
    pub close_dress_k: f32,
    /// 1 = a holding body does not wheel toward an enemy already before its own frontage or while it
    /// is in contact / a bout lull (it wheels to meet one off its frontage); 0 = as before.
    pub hold_wheel_k: f32,
    /// Disorder from giving ground with room behind, as a fraction of the cramped rate (0 = none, as
    /// since aa47ccb). Thucydides 4.96: ranks broken by an enemy who "continually won ground"; du
    /// Picq: "if the withdrawal has a certain duration, terror comes". PROVISIONAL size.
    pub give_ground_disorder: f32,
    /// Push velocity scale m/s
    pub push_speed: f32,
    /// Depth law of the shove (combat.rs melee_power): depth_f = 1 + depth_k ln(1 + ranks/depth_n0).
    /// Defaults 0.5 / 4 are the old law (saturates by ~12 ranks: 50 vs 12 deep only x1.36).
    /// 1.5 / 16 keeps shallow lines as they were (6 ranks 1.48 vs 1.46, 8 ranks 1.61 vs 1.55) but lets
    /// weight keep growing to 25-50 ranks (25: 2.42, 50: 3.11; 50 vs 12 x1.69). See combat.rs.
    pub depth_k: f32,
    pub depth_n0: f32,
    /// (depth_phys_k) 1 = the depth law of the shove from the physics of a pressed file instead of
    /// depth_k/depth_n0: each rank adds its leaning push (~457 N a man, Fruin 1993) down the file
    /// until the front man carries what a chest bears (~4,000 N, Fruin; Kroll et al. 2017), so
    /// depth_f = n/2 for n <= 8.8 ranks (two fighting ranks = 1) and flat beyond (combat.rs).
    /// 0 = old (logarithmic, 1 + 0.5 ln(1 + n/4)).
    pub depth_phys_k: f32,
    /// Morale lost per metre of ground given face to face, escalating with the ground already given
    /// in this fight: blow = push_ground_k * sens * d * min(G / push_ground_m, 3). The first paces
    /// back are the ordinary sway of bouts (Sabin JRS 2000 p.14); ground given step after step is
    /// what breaks a line never breached (Thuc. 4.96.4 Delium; Xen. Hell. 6.4.14 Leuctra; du Picq:
    /// "if the withdrawal has a certain duration, terror comes"). 0 = off (old behaviour).
    pub push_ground_k: f32,
    /// Ground (m) at which the per-metre blow reaches push_ground_k; also the scale of the
    /// cohesion term. G decays with a 10-minute time constant once the body is no longer being
    /// driven back (a respite restores order and heart).
    pub push_ground_m: f32,
    /// Cohesion lost per metre of ground given with room behind, times min(G/push_ground_m, 3): a
    /// body driven back step after step loses its dress even when nothing presses on its rear
    /// (Thuc. 4.96 'step by step'; Diod. 15.56.2: the Spartans gave ground in order at first,
    /// then broke). 0 = off.
    pub push_ground_coh: f32,
    /// (order_stick) Foot attacking an ordered objective -- a named enemy command or a point --
    /// keeps to it instead of being drawn off by enemy horse riding across its front or by a
    /// fleeing body: such a body diverts it only when within this distance (m) (horse) or in contact
    /// (fugitives); otherwise the foot march on the objective (point) or seek out the ordered
    /// command (named), and fight the horse only if it stands and the fronts meet. Foot cannot make
    /// horse stand, and a phalanx does not wheel after it. Epaminondas aimed the column at the
    /// king's station (Xen. Hell. 6.4.12; Plut. Pel. 23.1); the beaten Lacedaemonian horse fell back
    /// on its own hoplites (Xen. 6.4.13) and did not turn it; Pelopidas' band struck the extending
    /// Spartan right on the column's shoulder (Plut. Pel. 23.2). Horse sent against a named enemy
    /// already ride for it (Arrian 3.14). Ends when the ordered command is routed or gone, or within
    /// 100 m of the ordered point. Wider variants via order_stick_mode. 0 = off (old behaviour).
    pub order_stick: f32,
    /// Which parts of order_stick apply (bits): 1 = the horse/fugitive rule above; 2 = (points)
    /// also ignore any enemy neither in the path nor within order_stick m; 4 = foot attacking a
    /// named command always seek it out unless an enemy is within order_stick m. Default 1 (2 and 4
    /// were measured worse on the suite).
    pub order_stick_mode: f32,
    /// (collapse_file_k) The killing when a foot body breaks in hand contact, per file, not per man.
    /// The men who cannot get clear when a front gives way are its fighting ranks, face to face
    /// with an enemy at a spear's length: the rear ranks, with room behind them, turn first and
    /// run. So the blow that falls at the break is a number of men per file in contact,
    /// independent of the body's depth. Krentz ("Casualties in Hoplite Battles", GRBS 26, 1985,
    /// pp. 18-20 and table p. 19 [V, OCR of the scan]): over eleven set hoplite battles 472-371 BC
    /// the winners lost on average ~5% dead (typical 3-10%), the losers ~14% (typical 10-20%, W:L
    /// 1:2.9), and the Greeks "did not usually pursue far once a battle was decided" (Thuc.
    /// 5.73.4), so the loser's excess of ~9% of the army fell at the break and in a short chase.
    /// Hoplites stood eight deep as the norm (Thuc. 5.68.3; 6.67.1 the Athenians eight deep), so
    /// the excess is 0.09 x 8 = 0.72 dead per file of the broken front (`collapse_file_dead`).
    /// Casualties = collapse_file_dead / 0.45 (the kill share of men cut down from behind, as
    /// Cause::Pursuit) per file in contact with a formed enemy, at most the fighting ranks
    /// (melee_ranks) of those files; booked to the front band as Melee casualties killed at 0.45
    /// (no prisoners are taken in the line of contact while the fight goes on). Foot struck by
    /// foot only: Krentz's battles are foot against foot; broken horse rides clear (the recoil
    /// rule), and horse cutting down foot as it runs is pursuit's (pursuit_cas). Contact with an
    /// intact longer-weapon hedge that holds the loser at its points does not count (held_off:
    /// Pydna, Livy 44.42.8). x steel_k when both sides carry firearms (steel seldom crossed, see
    /// steel_k). 0 = off.
    pub collapse_file_k: f32,
    pub collapse_file_dead: f32,
    /// 1 = ground given and then regained (the body comes on again along its facing) is taken off
    /// G: a line that steps back after a bout and closes again has given nothing (Sabin p. 14).
    pub push_ground_regain: f32,
    /// 1 = a body whose own ranks press up close behind it (no room behind) takes no morale or order
    /// loss from ground given: it is not stepping back, it is held in place and crushed (the
    /// `cramped` cohesion term), and the press from behind keeps the front from turning (Polybius
    /// 18.30.4; Hdt. 7.223, the Persian files driven on from behind at Thermopylae).
    pub push_ground_room: f32,
    /// Segment displacement (m) that constitutes a breach.
    pub breach_m: f32,

    // ---- repeated charges on a hedge that holds (default 0 = off: a refusal or a recoil from
    // formed foot costs only cohesion; the horse rallies in ~5 min and charges again for ever, and
    // each fresh charge rolls break-before-contact anew, so in time a steady hedge breaks with
    // no loss: tests/knights_vs_schiltron.json broke 2 of 17 seeds at 0% loss)
    /// > 0: horses that have been turned away from a hedge of points refuse it more readily the
    /// next time: P(refuse) = 1 - (1 - p) * (1 - refuse_mem)^n after n failed charges at the same
    /// body. "Recoil after 1-3 failed contacts" and 2-4 charges a day at the gallop before a
    /// unit is spent (docs/research/cavalry_charges.md 5-6); at Bannockburn Clifford's horse,
    /// having failed against Moray's schiltron, "could not break in" and drew off (Barbour,
    /// The Bruce XI; Vita Edwardi Secundi).
    pub refuse_mem: f32,
    /// > 0: a refused charge costs the horse: men and horses lost on the points while swirling at
    /// the hedge (refuse_cost * 0.02 per front file, times the hedge's resistance and steadiness;
    /// Barbour: the horses "stickit" on the spears, Sir William Deyncourt killed), a blown and
    /// tired horse (blown += 0.25, fatigue += 0.1 per failure, times refuse_cost: each gallop
    /// charge costs 10-20% of remaining stamina, cavalry_charges.md 6) and a morale loss that
    /// grows with each failure (0.03 per prior failure).
    pub refuse_cost: f32,
    /// > 0: initiative. After refuse_max * (0.5 + leader aggression) failed charges at the same
    /// body, while that body still stands as steady as when it last threw them back, the horse
    /// is not thrown at it again: it waits beyond the body's reach (out of its missile range)
    /// until the hedge is shaken, engaged by other troops, or ~30 min have passed (one failure
    /// forgiven per 30 min: horse recovery 30-60 min at the walk, cavalry_charges.md table).
    /// Falkirk 1298: the schiltrons were broken by the archers, not by the horse, which then
    /// rode in (Guisborough); Waterloo: 6-15 charges in about 2 h (melee_dynamics.md 7).
    pub refuse_max: f32,
    // ---- charges
    pub refuse_k: f32,
    pub break_before_k: f32,
    pub impact_k: f32,
    /// Cohesion lost per 100m at the gallop.
    pub gallop_cohesion_per_100m: f32,
    /// Seconds of gallop before horses are blown.
    pub gallop_blow_s: f32,
    pub blown_recover_s: f32,
    /// 1 = use achieved speed for the wind cost of mounted flight. At Zama
    /// a blown Numidian at 3.04 m/s still paid full gallop cost. Below the
    /// recovery threshold charge no wind, through the existing canter pace
    /// use pursuit's quarter rate, and above it use gallop cost. The bands
    /// and rate are estimates (horses.md §§1, 7, flee_offmap_report.md).
    /// 0 = charge by requested pace.
    pub flight_wind_k: f32,
    /// Charge launch distances (m).
    pub cav_charge_dist: f32,
    pub inf_charge_dist: f32,

    // ---- morale (rates per minute unless stated)
    /// Morale drain per minute at a loss rate of m_loss_ref (share of the body's men per minute),
    /// linear in the rate. UNSOURCED: morale_cohesion.md 9.1 suggests a1 = 0.10 per 1%/min as its
    /// own coefficient, rating every number in that table low confidence, and calls a rate law
    /// "my inference, not a published result" (section 2). The sourced data are cumulative break
    /// points (section 2): ancient line 15-25% (low confidence), Napoleonic 25-40%, Clark's WWII
    /// battalions 40% mean over 1-100%. 0.03 is the engine's tuned value. Check: losses at rout,
    /// Hastings 16 seeds on main, p50 12-32% per seed (repulse_report.md).
    pub m_loss_k: f32,
    pub m_loss_ref: f32,
    pub m_supp_k: f32,
    pub m_flank: f32,
    pub m_rear: f32,
    pub m_contagion: f32,
    pub m_contagion_shock: f32,
    pub m_contagion_r: f32,
    pub m_unanswered: f32,
    pub m_fatigue: f32,
    pub m_recover: f32,
    pub m_leader: f32,
    pub m_support: f32,
    pub m_army_drain: f32,
    pub th_shaken: f32,
    pub th_waver: f32,
    pub th_rout: f32,
    pub rally_base: f32,
    pub broken_after_min: f32,
    pub broken_strength: f32,
    /// Minimum seconds a rout lasts before rallying is possible, and enemy-free radius required.
    pub rally_min_s: f32,
    /// Instant morale shock per (fear-weighted casualty / men).
    pub m_shock: f32,
    /// Morale drain per minute when being driven back along the whole front at full disadvantage.
    /// Default 0 (rout_attrition_report.md): a flat rate on the instantaneous shove with no source
    /// (rates_audit M25, morale_audit [8]); its sourced form is the cost of the ground actually
    /// given (push_ground_k, adopted with it). 0.12 = old.
    pub m_push: f32,
    pub rally_clear_m: f32,

    // ---- depth bands (docs/design/subunits.md phase 1)
    /// How much more strongly the rear band feels fear terms (flank/rear threat, unanswered fire,
    /// contagion from routing friends) than the front, and the front the blow terms (losses, being
    /// driven back, frightening casualties) than the rear; the men-weighted mean is conserved.
    /// PROVISIONAL 2.0: du Picq (rear ranks "subjected to the poignant emotions of combat without
    /// being supported by the animation of the fight"; "flight began in the rear ranks") and Caesar
    /// BG 2.25 give the direction; no source gives a number. 1.0 = no split (pre-band behaviour).
    pub band_fear_k: f32,
    /// Time constant (s) for a rear man to step into a gap in the front band; lengthened when the
    /// rear hesitates (du Picq line ~2906). PROVISIONAL 4 s: two paces (du Picq line 1974) at a
    /// walk plus reaction. 0 = instantaneous.
    pub band_step_s: f32,
    /// Time constant (s) of relief by ranks (front and rear exchange places and so their fatigue),
    /// divided by drill (du Picq: maniples "self-renewing", Gauls limited "to the strength of a
    /// single man", lines 2923-2925). PROVISIONAL 240 s: front-rank contests "lasted but a short
    /// time" (du Picq), flurries "brief" (Sabin; melee_bouts_lulls.md). 0 = instantaneous (one store).
    pub band_relief_s: f32,
    /// Fraction of the rear band per minute that slips away at morale 0, scaled by how far below
    /// the rout threshold its morale is. PROVISIONAL 0.5/min: Caesar BG 2.25 rear ranks drifting
    /// away, du Picq "often they could not stand it until their turn came; they gave way" (line
    /// 1984); no rate given.
    pub band_leave_k: f32,

    // ---- lateral cells (docs/design/subunits.md phase 2): morale per segment along the line
    /// Morale exchanged between neighbouring segments per minute (panic and steadiness spread along
    /// the line, faster in a cohesive drilled body: du Picq's "contagion of fear"). 0 = none.
    /// PROVISIONAL.
    pub seg_diffuse: f32,
    /// Local morale shock to the segments where the line is broken through (in place of part of the
    /// body-wide breach shock). 0 = off. PROVISIONAL.
    pub seg_breach_shock: f32,
    /// Global switch/scale on formations' `second_front` (cells re-facing to meet flank and rear
    /// threats). 0 = off. Merged OFF: on the training set it helps Cynoscephalae, Hydaspes and the
    /// legion test, but without a cost of turning in contact it hands Cannae to the Romans, and with
    /// the provisional cost (`second_front_cost`) Pharsalus and Leuctra fail (VALIDATION.md).
    pub second_front_k: f32,
    /// Cohesion lost per segment turned while the front is in melee, x (1.3 - 0.6 quality)
    /// (Polybius 3.116: "no longer in line, yet singly, or in maniples"). PROVISIONAL.
    pub second_front_cost: f32,

    /// Seconds for a routed body that reaches an embarkation refuge to get aboard and away, during
    /// which it stands on the shore and can be caught. PROVISIONAL 600 s: Hdt 6.115 has the
    /// Athenians fighting at the ships and taking seven, most getting away; no time given.
    pub embark_s: f32,
    /// Seconds a halted stake-carrying unit takes to drive its stakes in. PROVISIONAL 180 s: the
    /// stakes were replanted after Henry's advance before the French moved (Keegan pp. 90-91); no
    /// time is given.
    pub stake_plant_s: f32,
    /// Share of the enemy's shove that a `barrier` (planted stakes) takes off a holding body standing
    /// just behind it; the barrier's `melee_def` also divides the blows it receives across it. The
    /// stakes were planted "before the archers" so that the enemy could not close with them
    /// (Gesta Henrici Quinti c.11); a man cannot push another back through a hedge of sharpened
    /// stakes, he must first work between them in single file. 0 = off (the stake cell's melee_def
    /// helped only a body standing on it, i.e. the attacker who had walked into it).
    pub barrier_k: f32,
    /// (press_k) Compression killing. 1 = a body crammed with no room to step back, held between
    /// enemies on two or more faces or between the enemy and its own pressing rear, is slaughtered
    /// where it stands (Sabin JRS 2000 p.15: "when this flexibility was removed and troops became too
    /// closely packed together ... they risked exposing themselves to one-sided slaughter. Something
    /// like this clearly happened at Cannae"; Polyb. 3.116; Ammianus 31.13 "so crowded together that
    /// hardly anyone could pull out his sword or draw back his arm"; Agincourt, the French van
    /// crushed by its own following battles, men smothered in heaps: Gesta c.13, Monstrelet, Wavrin;
    /// compression_crush.md, armour_breathing_press.md). State `packed` = share of the slack between
    /// the ranks, (ranks - 1)(rank_d - push_rank_min), that the press has closed up. It grows by the
    /// ground a loser of the shove is driven but cannot give (friends, enemies, impassable ground
    /// behind it), by the rear pressing in at its walking pace x (1 - its discipline) while the front
    /// is held, and by
    /// fugitives hemmed in by the enemy running into the press; it opens again only as fast as the
    /// men have room to move. Its effects, each a formula of it:
    /// - the space between ranks is s = rank_d - packed (rank_d - push_rank_min), so the share of the
    ///   fighting men with room to strike or ward is f = (s - s_min)/(rank_d - s_min) = 1 - packed;
    ///   their blows and shove are x f (replaces the constant per-face `crowd` term);
    ///   the shield's warding share of protection is x f;
    /// - the wounded cannot be passed back: Melee kill share k + (1 - k) packed;
    /// - compressive asphyxia (Cause::Crush): the front rank, against the obstacle, bears the push
    ///   of the n men pressing behind it -- the ranks of a friend pressing on its back x (1 - its
    ///   discipline), or, in a crowd of fugitives hemmed in, its own ranks -- L = min(packed *
    ///   press_force_n * (1 - 0.6 fatigue) * n, press_acute_n) (packed men cannot brace: the pushes
    ///   add down the file, Fruin), and dies at the
    ///   hazard of Hopkins et al. 1993 for that load, scaled by the man's breathing demand over his
    ///   breathing capacity (1 + fatigue) / (1 - press_vent min(load_kg / press_harness_kg, 1))
    ///   (Askew et al. 2011 via armour_breathing_press.md 1d);
    /// - fugitives cut down while packed in where they stand are killed in place (Melee), not in
    ///   pursuit, in the share `packed`.
    /// When on, the constant per-face crowding of melee_power is off. 0 = off.
    pub press_k: f32,
    /// Sustained push of one man pressed in a crowd, N: NBS 609 N for 3 persons (Fruin 1993 via
    /// armour_breathing_press.md 2c, 150-350 N).
    pub press_force_n: f32,
    /// Push a man tolerates against a bar, N: 623 N, rising to 800 N when he can push back (Hopkins
    /// et al. 1993, armour_breathing_press.md 2a); interpolated by the share able to brace, 1 - packed.
    pub press_tol_n: f32,
    pub press_tol_push_n: f32,
    /// Death estimates of Hopkins et al. 1993 (armour_breathing_press.md 2a): 1112 N sustained 4-6
    /// min (5), 6227 N for 15 s. The hazard is linear in load between these and the tolerated load.
    pub press_fatal_n: f32,
    pub press_fatal_min: f32,
    pub press_acute_n: f32,
    pub press_acute_min: f32,
    /// Breathing capacity lost to full armour and closed helm, 0.10 (5-15%), at a full harness of 35 kg
    /// (Askew, Formenti & Minetti 2011; armour_breathing_press.md 1a, 1d).
    pub press_vent: f32,
    pub press_harness_kg: f32,
    /// 1 = the side that steps back at the end of a bout is drawn by pressure (the side behind with
    /// probability (1 + s)/2), not always the side behind; 0 = off.
    pub bout_luck: f32,
    /// > 0: doctrine-driven relief of lines (Doctrine::relief; docs/research/params/line_relief.md).
    /// (a) Support: a formed body of a relief doctrine whose path to its enemy is covered by a
    ///     formed body of its own command keeps station behind it instead of closing (Sabin JRS 2000
    ///     p. 15: rear lines held "back outside javelin range at first", "insulated from the
    ///     wearing-out process"; Livy 8.8.10 the triarii wait kneeling under the standards).
    /// (b) Relief: a front body that cannot win (push share s_F <= 1/2: "si hastati profligare hostem
    ///     non possent", Livy 8.8.9) is relieved by the body behind it when that body would fight
    ///     the same enemy better (s_R > s_F), both shares from the engine's own melee pressure (fatigue, morale state,
    ///     cohesion, men, depth). The order needs the command's latency (processing + signal); the
    ///     passage is made in a lull (Sabin p. 14-16; Appian BC 3.68) and only if the relievers can
    ///     come up and the front pass back through the intervals before the lull ends.
    ///     Relievers are bodies of the same command drawn up in a line behind (hastati, principes,
    ///     triarii); a relieved body follows as a support and is not sent in again (Livy 8.8.10).
    /// (c) A `last_reserve` unit type (triarii) relieves only when no other line can (Livy 8.8.11).
    /// Micro test: scenarios/tests/triplex_vs_deep_line.json. Debug: BSIM_DEBUG_RELIEF="<name prefix>".
    /// 0 = off (old: no relief unless a scenario scripts OrderKind::RotateLines).
    pub relief_k: f32,

    // ---- fatigue (per minute)
    pub f_fire: f32,

    // ---- command
    /// Staff processing minutes by era scale (multiplied by leader skill/caution).
    pub staff_min: f32,
    pub courier_mps: f32,
    pub order_loss: f32,
    pub succession_min: f32,
    pub leader_exposure: f32,
    pub x_contact_cap: f32,
    pub x_hold_anchor: f32,
    pub x_a: f32,
    pub x_b: f32,
    pub x_c: f32,
    pub x_chief: f32,
    pub x_evade: f32,
    /// (cav_era_k) Multiplier on the chance that armoured, shielded foot of the ages before firearms
    /// break before a cavalry charge reaches them in front (1 = old, no era factor; flank and rear
    /// charges are unchanged: Cannae, where the Roman rear was ridden into). The infantry charge test
    /// already has this factor (0.35, `era_k` in resolve_charges): heavy foot in close order was
    /// built to receive a charge. Against horses that mostly refuse a steady wall the case is the
    /// stronger: the English shield wall at Hastings stood against the Norman horse all day "as if
    /// rooted to the ground" (William of Poitiers, Gesta Guillelmi II.17-18; Carmen 400-430) and
    /// gave way only when worn down; the Scots schiltrons at Falkirk (1298) stood until shot
    /// apart; the Flemish foot at Courtrai (1302). 0.35 mirrors the infantry factor.
    pub cav_era_k: f32,
    /// (leader_one_el) 1 = a leader shares the risk of the one body he stands with (the friendly
    /// body nearest him), not of every body whose footprint he is within 25 m of. A general riding
    /// along a line of eight packed blocks is not struck by the casualties of all eight at once:
    /// a man's danger is the blows and missiles falling where he stands. Without it William's
    /// day-long risk at Hastings is summed over a dozen infantry and knight bodies (cumulative
    /// p 0.16-0.37), and his death -- he was unhorsed three times but lived (William of Poitiers,
    /// Gesta II.18-22) -- breaks the Norman army in every run the Normans lose. 0 = old.
    pub leader_one_el: f32,
    /// (leader_risk_k) 0 = old leader-risk model (the leader shares the casualty fraction of every
    /// body of his command within 25 m of its footprint, times the unsourced `leader_exposure`
    /// factors). > 0 = the risk comes from where he physically is, counted once: the one friendly
    /// body he stands with (gap <= 10 m; none when his post is behind the line), and within it the
    /// hazard of his post -- the front (fighting) band when he leads from the front, the rear band
    /// when he directs from behind it; missiles, pursuit and trampling fall across the depth. That
    /// band hazard is scaled by his armour (defeat_prob of the hit's weapon against the best
    /// protection in his command over that of the body) and, against missiles, his mount (a rider
    /// among foot: cavalry target size over the body's). The value is the ratio of an officer's hazard to that of the men in the same place: line officers
    /// 1.2-1.6 x their men (Fox 1889 ch. IV: Gettysburg 27% vs 21% k+w, Shiloh 21.3% vs 17.9%;
    /// Dumas & Vedel-Petersen 1923: British Peninsula officers 0.96 hits per effective vs 0.59 for
    /// the men = 1.6), French great lords at Agincourt about 1.4 x the French army's death rate
    /// (13 of ~20 killed vs ~45%). Use 1.4. docs/research/params/leader_risk.md.
    /// Adopted (default 1.4) with the leader set: early_break_report.md.
    pub leader_risk_k: f32,
    /// (leader_stay_k) > 0 = a leader in a body locked in melee (if he leads from the front) or in a
    /// broken body with an enemy within min(this, 30) metres goes with that body. 0 = old (front
    /// leaders jump each tick to the body nearest the enemy, so a leader leaves an encircled or
    /// broken body the instant it stops fighting). Use 1 (30 m: a pursuer within a few horse
    /// lengths of the fleeing mass). >= 2 also makes him ride to his post at a gallop (8 m/s)
    /// instead of jumping to it (tried: Pydna -8, Thermopylae -6 at 4 seeds, through his morale
    /// aura and command radius lagging the body he leads).
    /// Adopted (default 1) with the leader set: early_break_report.md.
    pub leader_stay_k: f32,
    /// (leader_ride_k, with leader_stay_k) 1 = a mounted leader (with a mounted body, or one who does
    /// not fight on foot in the front rank) is held in a broken body only while it is cut off
    /// (World::cut_off); otherwise he rides clear ahead of the fugitives: Philip at Cynoscephalae
    /// (Polybius 18.26.4-5), Pompey at Pharsalus (Caesar BC 3.94.5-96.3). A man on foot in the front
    /// rank (Leonidas, Paullus, Cleombrotus) goes where his men go. 0 = old (held whenever pressed).
    /// Adopted (default 1) with the leader set: early_break_report.md.
    pub leader_ride_k: f32,
    /// (leader_kill_k) 1 = a leader's hit kills him with the probability that the same cause kills
    /// his men (kill_frac of the cause), and a second hit on a wounded leader puts him out of action
    /// (counted as killed). 0 = old: every hit kills with a flat 0.55 and a second wound does nothing.
    /// Adopted (default 1) with the leader set: early_break_report.md.
    pub leader_kill_k: f32,
    /// Horses' fear of elephants (0 = old: a flat 0.15/min morale drain on any cavalry body within
    /// 200 m of a fighting enemy elephant group, standing or not). 1 = the drain comes only from
    /// elephants bearing down on the horses (closing on them) or in contact with them, falling off
    /// with distance; horses kept at a distance from a standing elephant line shy and refuse to
    /// close (the charge-refusal test) but the riders are not demoralised. Arrian 5.11.4: Alexander
    /// feared to cross because the horses would not face the elephants -- he kept them away, and
    /// his cavalry fought for hours beside Porus' elephants (5.16-17) without breaking; Heraclea
    /// (Plutarch, Pyrrhus 17) and Zama (Polybius 15.12) show horses bolting when elephants charge them.
    pub horse_fear_k: f32,
    /// 1 = maddened elephants run away from the pain, i.e. from the nearest enemy (+-60 deg), and so
    /// back through their own side; 0 = old (a random bearing). Arrian 5.17.5-7: wounded and
    /// leaderless, the elephants turned on their own men and trampled them, then gave way backwards
    /// "like ships backing water"; Polybius 15.12 (Zama): the elephants turned back on the
    /// Carthaginian cavalry; Livy 27.14 (Metaurus) the mahouts' chisel.
    pub rampage_away: f32,
    /// "La Garde recule!": an elite body's rout adds min(0.3, 8 x its share of the army) to the side's
    /// demoralization. 0 = old (every rout of every elite body, so the same corps split into eight
    /// squadrons that break, rally and break again shakes the army eight-fold and more: at the
    /// Hydaspes eight Companion ilai give the Macedonians > 1.0 demoralization from a few hundred
    /// men recoiling). > 0: each elite body counts on its first rout only, and the total from elite
    /// routs per side is capped at this value (0.3 = the old single-body cap), so the shock depends
    /// on how much of the elite fled, not on how the scenario divides it into elements. Cavalry
    /// combats were a sequence of charges, recoils and rallies (Xenophon, Hipparchicus 8;
    /// Arrian 5.17.1-2: the Indian horse rallied and charged again); the army reads a corps'
    /// defeat, not each squadron's recoil.
    pub elite_demor_cap: f32,
    /// 1 = elite_demor_cap applies to mounted elite bodies only (foot keep the old per-body rule):
    /// a cavalry corps' squadrons recoil and rally as a matter of course, while the retreat of an
    /// elite foot corps (the Guard, the Libyan lines at Zama) is the decisive sign. 0 = all bodies.
    pub elite_cap_mode: f32,
    /// > 0: a cavalry body does not pick as its quarry an elephant group or an enemy body within this
    /// many metres of a fighting enemy elephant group (unless it is already within 80 m of it); 0 = old.
    /// Horses would not face elephants (Arrian 5.10.2, 5.11.4); Alexander kept his horse clear of
    /// Porus' elephant centre and struck the wing (5.16.2); at Zama the Roman and Numidian horse
    /// rode at the Carthaginian cavalry, not at the elephants (Polybius 15.12).
    pub cav_shun_eleph: f32,
    /// 1 = the army takes back the "La Garde recule" shock of an elite body when that body rallies
    /// and re-forms, and a body adds it only once while it is out (no re-counting a squadron that
    /// breaks, rallies and breaks again); 0 = old (every rout adds, nothing is withdrawn). The army
    /// reads whether its elite has been beaten, and a corps that is seen to re-form and come back
    /// is not beaten: cavalry fights were a sequence of charges, recoils and rallies (Xenophon,
    /// Hipparchicus 8.23-25; Arrian 5.17.1-2 the Indian horse rallied and charged again; Polybius
    /// 3.115 / Livy 22.47 the Roman and Carthaginian horse at Cannae). Unlike elite_demor_cap, a body
    /// that breaks for good (Zama's Carthaginian lines, the Guard at Waterloo) still counts in full.
    /// Default 1 (C6, 2026-12-09): 15 x 2 78.8 -> 79.1 (only Austerlitz +1.0, Waterloo +3.4 move); inv 0.
    pub elite_rally_k: f32,
    /// (refuse_fire_fix) 1 = the +0.05 refusal chance for "a volley at close range staggers the
    /// charge" is triggered by fire the CHARGING horse is receiving (its own incoming_tick), as the
    /// comment intends. Legacy 0 uses the defender's incoming fire or first-volley timer.
    pub refuse_fire_fix: f32,
    /// (mor_cap_fix) 1 = the morale cap (morale0 + 0.08 aura + 0.05) only stops recovery from
    /// lifting a band above it; drains still act on a band that is already above it. 0 = old: the
    /// clamp `m.max(cap.min(m_new)).min(m.max(cap))` returns the OLD morale whenever both old and new
    /// are above the cap, so every drain smaller than (m - cap) is discarded each tick and a band
    /// left above its cap (leader rode off or fell, band offsets re-centred) is frozen there until
    /// a one-off shock knocks it below (morale audit 2026-11-30).
    pub mor_cap_fix: f32,
    /// (mor_relax) 1 = morale recovers by closing the gap to a target, rec = k (target - M), instead
    /// of the old deficit term plus constant leader (m_leader aura), support (m_support) and
    /// formation/motivation (0.01 fb + 0.004 mot) terms, the cap morale0 + 0.08 aura + 0.05 they
    /// needed, and the contact_rec_k exception the cap then needed (morale audit 2026-11-30 #3).
    /// target = morale0 + 0.08 aura (the leader's bounded lift, the old cap's leader term);
    /// k = rec_k0 (0.4 + 0.6 officers)(0.5 + quality)(1 + aura)(1 + rec_support [support])(1 + fb) x rec_contact
    /// when under fire, in contact, in a bout lull or face to face. A target bounds the lift, so
    /// no cap is needed, and a band left above its target (leader gone) relaxes down to it.
    /// 0 = old.
    pub mor_relax: f32,
    /// (mor_relax) base gap-closing rate per minute for a quiet body with its full cadre and no
    /// leader near. morale_cohesion.md 9.1: b1 C (1 - M) with b1 = 0.02/min, the same relaxation
    /// form; and 7: rallied men take 10-30 min to Wavering and 30-90 min to Steady, i.e. the gap
    /// With the doc's own thresholds and target 1 (Routing 0.3 -> Wavering 0.5: ln(0.7/0.5) in
    /// 10-30 min; Wavering 0.5 -> Steady 0.75: ln 2 in 30-90 min) k = 0.011-0.034 and 0.008-0.023;
    /// 0.02 lies in both. "Veteran units faster; conscripts slower" (7): x (0.5 + quality), = 1 at
    /// q 0.5, the same form as the rally odds.
    pub rec_k0: f32,
    /// (mor_relax) factor on k under fire or face to face with the enemy: morale_cohesion.md 9.1 /
    /// 7 "under fire x0.3" on recovery; Sabin JRS 90 (2000) p. 15 lines broke from accumulated loss
    /// and fatigue (no recovery of nerve while the men who beat them stand a few paces off), du
    /// Picq: a lull lets men breathe, not forget.
    pub rec_contact: f32,
    /// (mor_relax) extra share of k with a supporting line behind (morale_cohesion.md 7: reserve
    /// within 300 m x1.3).
    pub rec_support: f32,
    /// (army_news) 1 = no army-wide demoralization drain (m_army_drain x demoralization on every
    /// body every minute, a level that never fell) and no demoralization factor on the army break
    /// threshold. The army breaks on its lost-or-fleeing share (bad_frac) against army_break x the
    /// chief's resolve only (morale_cohesion.md 8). The chief's loss and an elite corps breaking
    /// become one-time news shocks, falling off with distance from where it happened
    /// (collapse_triggers.md:46: "a morale shock to units near and within sight of the leader,
    /// weighted by proximity"; Gesta Guillelmi II.18, Hastings: the rumour of William's death set
    /// the Norman line running and was reversed when he showed himself -- a shock men recover
    /// from, not a lasting drain). The elite shock is by the share of the army's men in the elite
    /// bodies that have broken (each body once), not per element, in the contagion shock's form
    /// and unit (m_contagion_shock x min(4 share, 2)). The chief's/a leader's loss: morale 0.05,
    /// cohesion 0.10 (morale_cohesion.md 9.1) x his standing (charisma, x1.5 leading from the
    /// front), full within his aura radius, r/d beyond; replaces 0.3 x (1.3-0.6q) to his whole
    /// tree at any distance + 1.5 x shock of lasting demoralization. The kept demoralization level
    /// decays (demor_decay_s) and is read only for display. Rally odds x (1 - the side's
    /// lost-or-fleeing share) instead of x0.2 once demoralization > 1. 0 = old.
    pub army_news: f32,
    /// (army_news) decay time of the kept demoralization level, s (morale audit #1(c): 10-20 min).
    pub demor_decay_s: f32,
    /// (flank_union) 1 = the weight of a flank threat is the union over enemy bodies: each enemy
    /// counts once, by the largest of its perceived threat (threat_men), its overhang wheeling in
    /// (wrap_men) and its flank contact, instead of the sum of the three, which counts an enemy in
    /// contact on the flank and overlapping the end two or three times (morale audit #5). 0 = old.
    pub flank_union: f32,
    /// (melee_kill, audit F10) Share of melee casualties killed outright. Old 0.11 came from Ilerda
    /// (Caesar BC 1.46: ~70 killed, ~600 wounded), but that fight was five hours under missiles from
    /// higher ground ("no weapon was thrown at them without effect", BC 1.45; swords only at the end,
    /// 1.46): it is a missile ratio for armoured, shielded men, not a hand-to-hand one.
    pub melee_kill: f32,
    /// (steel_k, F1) Infantry with firearms against infantry: share of the time in contact in which
    /// steel actually crosses (the rest is a close-range firefight and one side giving way, already in
    /// the fire model). du Picq and Muir: bayonet fights rarely came to steel; in the US Civil War
    /// sabre and bayonet wounds were ~0.4% of wounds treated (922 of ~246,000, Medical and Surgical
    /// History of the War of the Rebellion). 1 = old (no reduction).
    pub steel_k: f32,
    /// (standoff_k, F1) 1 = a body held at the points of an intact longer-weapon hedge stands at
    /// spear's length: the pikes reach it as little as its swords reach them, so the hedge's own
    /// blows are scaled by the same reach factor as the shorter weapon's (reach_penalty x intact).
    /// Pydna: the Romans could not get in and fell back in order (Plut. Aem. 20; Polyb. 18.29-30);
    /// "of the victors not more than 100 fell" (Livy 44.42.8) while the hedge held. 0 = old: the
    /// short side is kept off but the pikes strike it at full rate.
    pub standoff_k: f32,
    /// (rush_k) 1 = a shorter-weapon body that came onto the hedge at the charge (an impact) has
    /// rushed in among the points, and until it has given ground before them (`pedem`) the pikes
    /// strike it at their full rate (Plut. Aem. 20.2-3; Livy 44.40.8: the Paelignians' first ranks
    /// cut down, the rest fell back toward Olocrus in order). 0 = old (standoff from first contact).
    /// Set when the charge test passes or the charge strikes home. Left 0: with standard_k, Pydna 16
    /// seeds 87.9, Paelignian dead median 0.4-0.8% either way; the hedge's kill rate is the limit.
    pub rush_k: f32,
    /// (standard_k) 1 = a charge made under an order with `standard_thrown` (the standard hurled into
    /// the enemy's ranks) does not falter at the enemy: the men press in to recover it (Frontinus,
    /// Strat. 2.8.1-5 [V]; Pydna: Plut. Aem. 20.1-2, Livy 44.40.7). 0 = old. Default 1 (only Pydna's
    /// Paelignians carry the flag; Pydna 16 seeds 88.2 -> 87.7, noise; circ_pydna_report.md).
    pub standard_k: f32,
    /// Closest a rank can be pressed onto the one in front, m (a man's chest-to-back depth ~0.45 m).
    pub push_rank_min: f32,
    /// (cav_cav_k, F1) Horse against horse: share of the time in contact in which blows are actually
    /// exchanged (cavalry melees swirl, riders pass and wheel off; they do not stand locked like a
    /// foot front). Unit conversion from the one cavalry anchor: Arrian 3.15.6, "about sixty" of the
    /// Companions fell in the hardest horse fight at Gaugamela (~800 engaged, ~15 min), i.e. ~0.04
    /// casualties per engaged rider-minute at kill 0.13, against the engine's 0.097 at melee_mult 6 ->
    /// 0.4. 1 = old (no reduction).
    pub cav_cav_k: f32,
    /// (pursuit_rate, audit F1/F7) Blows per engaged pursuer per minute that reach a fugitive, times the
    /// unit's `pursuit` skill: the old hidden x10 in pursuit_hit (default 10 = old).
    pub pursuit_rate: f32,
    /// (push_coh, audit F7) Cohesion lost per minute by the loser of the shove at full imbalance and
    /// full share (old literal 0.03 x 10 = 0.3/min; unchanged, now named). PROVISIONAL, unsourced.
    pub push_coh: f32,
    /// (fire_geo, constants audit Top-10 #3 / F-8, F-16, F-18) Hit probability of a shot from the
    /// target's presented geometry (sim::firegeo): height, frontage and file interval, ranks and depth,
    /// orientation (enfilade = the chord is the line's length), and the beaten zone of arcing missiles
    /// (descent slope from the weapon's speed). Replaces the per-formation `target_mult` (direct fire
    /// and canister), the 1+dz/r elevation bonus on direct fire (dz enters the descent angle), the
    /// prone 1/(1+3k) (a prone man is 0.5 m high), and on roundshot the x1.4 mounted factor and
    /// sqrt(target_mult) (the ball's lane = the body's presented width + 0.25 m of ball and bounce,
    /// the old 0.7 m lane for a man of 0.45 m). 0 = old.
    pub fire_geo: f32,
    /// (fire_sigma, audit F-2/F-3/F-12/F-15; needs fire_geo) The shooter's state acts on his aim
    /// dispersion sigma, not linearly on p: troop quality (sigma / (0.6 + 0.8 q)), suppression
    /// (moved out of the rate of fire), smoke, controlled volleys and the first volley. The first
    /// volley keeps only the care of loading, x1.2 (musket_fire.md: "modest, 1.1-1.3x"); its clean air
    /// is the smoke term. Against a broad target sigma ~ 1/p (old behaviour); at short range and
    /// against small targets the effect saturates. 0 = old.
    pub fire_sigma: f32,
    /// (fire_mdef, audit F-9) Drop the formation `missile_def` divisor: the shield is counted in
    /// `protection` (p.shield x aspect) already. 0 = old.
    pub fire_mdef: f32,
    /// (line_face_k) 1 = a formed body that turns to an enemy body (to shoot at it, to receive it,
    /// to close with it) turns square to the face of that body it stands before -- when that face
    /// lies across its own frontage -- instead of toward the body's centre. Two lines meet front to
    /// front along their whole overlap; a block that pivots on the centre of an enemy block 50 m to
    /// one side presents a corner, and its men cannot all face the enemy (combat audit F9:
    /// Marathon's Persian blocks 54-57 deg off their line, met corner-on). Sources: Polybius 18.29
    /// (the phalanx fights to its front, files square to the enemy, 3 ft per man); Asclepiodotus
    /// xii.11 and Vegetius 3.14-15 (the line dresses on the front and keeps its order); Hdt 6.111-112
    /// (the Athenian line, lengthened to equal the Median front, charged it front to front).
    /// 0 = old (pivot toward the centre of the target).
    /// Back to 0 (C6, 2026-12-09): on, with the rest of main as of 480c4e6, the cells of two bodies cross by
    /// 4.7 m in tests/lattice.rs interp_cannae_crush (lattice_k 3) and tests/unwilling_stick.rs fails
    /// (switch_debug_fire_dead_report.md 2, Leuctra/lattice follow-up).
    pub line_face_k: f32,
    /// (deploy_k) 1 = musket-era foot takes the formation its doctrine prescribes for what it is
    /// doing, instead of keeping the ordered one all day: it deploys into its doctrine's
    /// `fire_formation` (the battalion line) to give fire or to receive an attack, forms its
    /// `assault_formation` (the attack column) to go in with the bayonet, and resumes the ordered
    /// (march/manoeuvre) formation once the enemy is out of reach. Squares stay the auto_square
    /// reaction's. The deployment begins when the enemy can come within its fire range in the time
    /// the change takes: d <= max(own fire range, enemy's) + v_close * t_change -- the drill
    /// deployed out of musket range, under the guns, and halted columns that did not deploy lost
    /// the firefight (Nosworthy, With Musket, Cannon and Sword 1995 ch. 4-5; Muir, Tactics and the
    /// Experience of Battle 1998 pp. 68-76; Sigler, Napoleonic Scholarship 4, 2011, on Austerlitz:
    /// the 10e Legere deployed in line, Thiebault's brigade in battalion columns behind; the
    /// Austrians "engaged the 36e in a firefight, halting an enemy advance with volley fire").
    /// 0 = old (formation changes only by order and by the auto-square reaction).
    pub deploy_k: f32,
    /// (face_k) 1 = a formed body that is idle, or marching, changes front to face an enemy body
    /// that threatens it -- one within its reach (charge distance or effective fire range) or that
    /// can come within it in the time the turn takes (d < reach + v_close * t_turn, t_turn = angle /
    /// wheeling rate) -- instead of keeping the facing of its last order. The change of front is a
    /// drilled evolution: French Reglement 1791, Titre IV 5e partie art. 11 "Changement de front"
    /// and Titre V 5e partie art. 10 "Changemens de front" (perpendicular and oblique, on a wing or
    /// the centre; napoleon-series.org TOC); Dundas 1788 on refusing a wing (second_front.md);
    /// Xenophon Lak. Pol. 11: a column with the enemy on its flank wheels by companies to front him;
    /// Caesar BG 1.25: the legions faced about to meet the Boii on their flank; Austerlitz: Kamenski
    /// wheeled back the left battalion of the Ryazan regiment against the French dragoons on his
    /// flank, Thiebault "turned his exhausted men to face them" (warhistory.org 2019, "We are heroes
    /// after all", after Thiebault's memoirs and the Austrian official account).
    /// The wheel runs at the existing wheeling rate (outer flank at the quick step, turn_rate).
    /// It does not turn (a) toward an enemy already across its own frontage --
    /// that is the line's to fight, squared by line_face_k -- nor (b) toward a threat on a side
    /// covered by a neighbour in line no farther than its own width away (the interval is covered,
    /// flank_interval), so a continuous line keeps its facing and only its open ends refuse.
    /// A marching body halts to form front only against an enemy closing on it or within charge
    /// distance; one merely within fire range it marches past under fire. 0 = old.
    pub face_k: f32,
    /// (arrive_inside_k) 1 = a command arriving at its entry point is shifted so that every body
    /// stands on the map: the march-column layout placed about its entry point can put the rear
    /// bodies off the map edge, where a body cannot step (move_cost is infinite off the map) and
    /// stands all day (Austerlitz: the 4th battalions of Kister's and Lochet's brigades at
    /// y = 11555 on an 11500 m map, "Moving" at 09:30). 0 = old.
    pub arrive_inside_k: f32,
    /// (spawn_fit_k) 1 = at set-up, formed bodies placed abreast closer than their frontages need
    /// (Waterloo: Guard lines 255 m wide 170 m apart; cav_line 170 m wide 167 m apart) each take
    /// their share of the spacing and stand deeper by the same factor, so no two bodies start
    /// inside each other (World::fit_spawn_frontage). 0 = old.
    pub spawn_fit_k: f32,
    /// (square_side_k) 1 = a hollow square of n ranks has outer side men*file_w/(4n) + n*rank_d (the
    /// ranks hold 4n(L - n*rank_d)/file_w men); 0 = old, + 2n*rank_d (a 500-man 4-rank square drawn
    /// 26.8 m instead of 22.8 m, area +38%). The smaller square exposes a formation-change reshape
    /// edge case (Waterloo seed 1, friend overlap with onset 'form'; geometry_report.md).
    pub square_side_k: f32,
    /// (slot_width_k) 1 = an order that draws bodies up in line spaces them by the frontage they will
    /// have in the formation the order gives them, not the one they are in when it arrives
    /// (Austerlitz: Kister's and Lochet's battalions, arriving in march column 4 m wide, were given
    /// slots 34 m apart for a line of 36 m battalion columns). 0 = old.
    /// Default 1 (C6, 2026-12-09): 15 x 2 78.8 -> 78.9; inv 0 (switch_debug_fire_dead_report.md 2).
    pub slot_width_k: f32,
    /// (line_charge_k) 1 = a formed body charging (or closing within charge distance of) an enemy
    /// whose face lies across its own frontage runs straight at that face, square to it, inclining
    /// laterally only as far as needed to cover the face (at most 1:3, an oblique step) and not at
    /// all toward a side held by a neighbour in line; it does not converge on the enemy body's
    /// centre. Each body so engages the enemy frontage directly before it and a line's contact
    /// forms along the whole overlap instead of piling onto single enemy bodies (Polybius 15.13-14:
    /// Scipio closes up principes and triarii on the hastati's wings to meet the veterans' front;
    /// Hdt 6.111). An enemy wholly off its frontage is still closed with as before (the overlapping
    /// wing wheels in). 0 = old (charge at the target's centre, wheeling to face it).
    /// Back to 0 with line_face_k (see there).
    pub line_charge_k: f32,
    /// (line_room_k) 1 = a formed foot or horse body cannot march into a formed friend that stands
    /// in its path (one not withdrawing or fleeing): it is stopped behind it, in support, as by an
    /// enemy; and a friend in the press no longer exempts two formed bodies from keeping apart.
    /// Men occupy ground: a maniple cannot stand where another maniple stands. Without it, rear
    /// lines and converging bodies walk into the bodies already fighting and stack 5-20 deep on
    /// one enemy block (Cannae: 15 Roman bodies on one 17 m Gallic block; 64-93% of engaged
    /// body-minutes overlap an engaged friend). The relief of lines is by withdrawal through the
    /// intervals (Polybius 15.13-14, Livy 8.8.9-13), which stays allowed. 0 = old.
    /// 2 = all of 1, and (docs/research/audit/interpenetration_report.md):
    /// - formed friends standing on each other's ground step apart, at rest as well as on the move,
    ///   the one not held by the enemy giving way, at a walk, along the shortest way out
    ///   (movement.rs `give_way`; replaces `separate`'s 0.75 m/tick push);
    /// - a body held up by a formed friend goes round it by the oblique step (up to 45 deg,
    ///   line_dressing.md) through an interval wide enough for its front or round the friend's
    ///   flank, else halts in support (intervals: Polybius 15.9.7 quincunx; 1791 Reglement 8 toises);
    /// - relief at the commander's order: a fresh body sent to attack the enemy a friend of a
    ///   relief doctrine is fighting, held up behind it, takes its place by the passage of lines in
    ///   the next lull (BC 3.94, BC 1.45; command.rs `relieve_lines`);
    /// - an overhang cannot wrap round an enemy flank into ground a friend already holds;
    /// - a cavalry recoil stops at its own supports;
    /// - only a body relieved in the passage of lines passes through friends' ground; any other
    ///   withdrawal goes round them.
    /// The crowding consequences (packing, lost weapon use, no step back, crush) are press_k's.
    pub line_room_k: f32,
    /// (line_change_k) 1 = a body deployed out of its ordered column into a line to fire, standing on
    /// its station with the fight over (no enemy still standing within twice its fire reach) and its
    /// wheel to its front refused for want of room among its friends, ploys back into its column on the
    /// same centre (Règlement du 1er août 1791, École de bataillon art. 71-85, 'ployer le bataillon en
    /// colonne'); and a pike phalanx (sarissa_phalanx, which does not face about man by man) more than
    /// 1.9 rad off its front reverses it by the countermarch (Asclepiodotus, Tactics 10, the exeligmoi;
    /// Hydaspes s3: Antigenes' taxis 1 faced -11 vs its line's 180 from 10:20 to dark). 2 = also a wide line (front >= 4 x depth) changes front by subdivisions wherever the
    /// line at the new front on the same centre is clear of formed friends (1791 art. 619-620,
    /// 'changement de front' by platoon wheel). 0 = old: the line keeps the wrong front for good
    /// (Austerlitz s2, obj_done_k 5 + sup pair: 28e Ligne 1/3-3/3, 97 m lines on stations 40-53 m apart,
    /// 43-68 deg off their front 12:30 to dark).
    pub line_change_k: f32,
    /// (reserve_shock) 1 = a fresh body thrown in where the enemy line is already engaged delivers
    /// a one-time morale shock to the enemy bodies it strikes and to those that see it strike
    /// (collapse_triggers.md implication 6; Caesar BC 3.94: the third line, "fresh and unhurt",
    /// relieved the tired and "all turned their backs"; Clausewitz, On War IV.4: the moral weight
    /// of fresh reserves). Fires once per body, at its first melee contact, only when a body it
    /// strikes has already been fighting (a line meeting a line at the opening clash is no
    /// surprise). Size in the contagion shock's form and unit: m_contagion_shock x min(4 share, 2)
    /// (morale_cohesion.md 5), share = the fresh body's men over the threatened side's men engaged
    /// within m_contagion_r of the impact (distance-weighted); x flank_mult on a flank, x rear_mult
    /// in the rear (the same weight a blow from there carries in melee); witnesses by visibility and
    /// distance as news_shock under news_vis (seen: full within the sight radius, r/d beyond).
    /// x (1.3 - 0.6 q) as every shock. 0 = off.
    pub reserve_shock: f32,
    /// (front_k) 1 = a formed body that is not fighting stands on its standing order's front -- the
    /// facing of the order it was last given (`axis`: its slot's front, or the home front it was
    /// drawn up on) -- and turns off it only toward a real threat, as a layer on top: an enemy within
    /// charge distance, one that can reach it while it turns (gap < reach + v_close x t_turn, t_turn =
    /// angle / wheeling rate), or fire it can answer. Horse threatens only when it comes on at a trot
    /// or faster: closing faster than its own walk (the walk-trot transition, Hoyt & Taylor 1981,
    /// horses.md; a cavalry fight milling on the wing at a walk is not a charge on the foot -- the
    /// face_k failure at Cannae, deployment_report.md 6). The threat is measured from the standing
    /// front, not from the last facing, so the front no longer ratchets round with each enemy that
    /// passes; once the threat or fight is over the body re-forms on its front (Asclepiodotus xii.8
    /// "close up to the right, and then face to the front"; 1791 Reglement Titre IV, the battalion
    /// re-aligned on its jalonneurs). A foot body more than a right angle off its front faces about
    /// man by man (Asclepiodotus 10.1 metabole; Caesar BG 1.25 "conversa signa"), which needs no
    /// room, as the marching about-face already does; a sarissa phalanx cannot (Polybius 18.26.4,
    /// 18.30.4) and a hemmed-in block that cannot wheel keeps its wrong facing (line_room_k).
    /// Under face_k the same horse-at-a-trot rule applies to change_front. 0 = old (the facing of the
    /// last order, target or enemy is kept, and a Hold body's front follows the nearest enemy).
    pub front_k: f32,
    /// (hold_march_k) 1 = a body under a hold order that is still short of its station (a rallied
    /// body led back to its order's slot, a body pushed off it) marches there as a body on the move
    /// -- in march order where its doctrine says, wheeling to its line of march, under the march
    /// rules -- instead of sliding there "idle" while facing its front (Waterloo: rallied d'Erlon
    /// battalions sliding idle to far-off slots). 0 = old.
    pub hold_march_k: f32,
    /// (aim_k) bit 1 = (a), bit 2 = (b), 3 = both: an attack order aims where a line of battle strikes, not at a point: (a) a
    /// command attacking an enemy command closes on the stretch of that command's front opposite
    /// itself (clamped to the enemy's frontage) instead of its centroid, so bodies drawn up side by
    /// side do not converge on one spot (Zama: Scipio's principes and triarii came up "on either
    /// wing" of the hastati to extend the line, Polybius 15.14); (b) an arrangement kept as it
    /// stands (deploy keep) is placed with its head on the objective, its rear echelons following
    /// at their present distances, instead of its centroid -- a column ordered to storm a village
    /// does not send its first battalions half its depth beyond it while the rear marches into
    /// the back of the stalled head (Austerlitz: Dokhturov's 1st Column on Telnitz). 0 = old.
    pub aim_k: f32,
    /// (dress_abreast_k) 1 = a body dresses its pace only on bodies abreast of it in the line, not on
    /// bodies of its own file or column behind it: a column's head checked its pace for the bodies
    /// marching in its rear, which the head itself was holding up, so a column on an attack order
    /// crawled at the 15% floor (Thermopylae: Hydarnes' Immortals on the Anopaia path at 0.07 m/s).
    /// Dressing is on the line's neighbours (line_dressing.md). 0 = old.
    pub dress_abreast_k: f32,
    /// (dress_line_k) 1 = a body dresses its pace only on the bodies drawn up in its own line (neither
    /// drawn up ahead of the other: Element::deployed_ahead, the relief's own test of which line a
    /// body stood in), not on a body of the line behind it or ahead of it. The line's window was the
    /// two bodies' half-depths plus 10 m along the front, so with deep bodies and close lines the
    /// next line fell inside it: at Cannae (maniples 32 deep, 58 m, the lines 62 m apart, Polybius
    /// 3.113.3) the hastati counted the principes diagonally behind them as line-mates 62 m back and
    /// crept at the 15% floor (0.17 m/s) from 06:42 to contact while the principes and triarii, who
    /// saw the line ahead of them as negative lead, came up into their backs.
    /// Dressing is on the line's guides and neighbours (line_dressing.md; Asclepiodotus xii.11). The same
    /// window held Hasdrubal's first line of horse (two lines 60 m apart) at 0.2 m/s. Adopted: 15 battles x
    /// 16 seeds -5.9 (thr 20), inv 0, audit holes better (cannae_closeup_report.md). 0 = old.
    pub dress_line_k: f32,
    /// (path_k) 1 = a formed body whose way to its destination crosses impassable ground (cliff,
    /// sea, river) or is much slower straight than round, marches by a route over the ground found
    /// by least-time search on the terrain grid (each cell's movement cost and slope, the same terms
    /// the march applies), not straight at the obstacle (Thermopylae: Hydarnes' column slid along
    /// the cliff above the pass; the Anopaia path is a road, Hdt 7.216). 0 = old. Adopted (default 1)
    /// on main 76d5f37: local A/B +2.1 at 8 seeds (Thermopylae +8.9), audit xcross 1.03 -> 0.84 and
    /// holes level, invariants 0 (adoption_sweep_report.md 9). On main b1f481e it had raised xcross
    /// 1.12 -> 1.92; pod +15.9 at 4 seeds, +9.2 at 8 on an older main.
    pub path_k: f32,
    /// (unjam_k) 1 = the 'Moving at 0 m/s' fixes (facing_report.md class B): a body that went on
    /// from its place at an unseen enemy keeps at it while its objective is unchanged (seize_k
    /// flip-flop); a formed body held up by a friend with no way round side-steps to its right
    /// (two bodies head on pass each other); a body whose place is under its footprint's
    /// half-diagonal and held by a friend counts as at its place. 0 = old.
    pub unjam_k: f32,
    /// (seize_k) 1 = a body sent to attack that has reached its slot on the objective with no enemy
    /// in sight, while enemy bodies still stand within its engagement reach (300 m foot), goes on
    /// at the nearest of them instead of standing idle: an attack on a village is not over when
    /// the men reach its edge and lose sight of its defenders among the houses (Austerlitz:
    /// Friant's brigades, sent to retake Telnitz, stood idle 250 m from the Russians holding it,
    /// out of sight behind the buildings; the village was retaken, Sigler). 0 = old.
    pub seize_k: f32,
    /// (limber_k) 1 = guns limber to move and unlimber to fire (tactics.rs limber_choice): a battery
    /// ordered across ground it would otherwise cross at the handspike crawl of the `battery`
    /// formation limbers when the time saved exceeds the two changes, and unlimbers on arrival or to
    /// fire. (Austerlitz: IV Corps battery 2 crawled ~3.5 m/min from 08:55; the Allied column
    /// batteries never reached the front.) 0 = old (only an order changes a battery's formation).
    pub limber_k: f32,
    /// (retire_k) 1 = a body falling back as ordered (withdraw, leave -- a volleys-then-retire line
    /// that has fired its volleys among them) is not tempted to pursue a fugitive it passes (Cowpens
    /// seed 1: Militia bn 1, ordered back, "broke ranks to pursue"). Morgan's order was two fires
    /// at killing range, then retire behind the Continentals in order (conduct/cowpens.md 4.3).
    /// Falling back early, as soon as the enemy comes within charge distance, was tried and dropped:
    /// a line that turns its back on a shock column at 70 m is caught from behind
    /// (tests/retire_before_bayonets: 0% vs 25%; Cowpens -11 at 4 seeds). 0 = old.
    pub retire_k: f32,
    /// (army_pursuit_k) 1 = once an army breaks, the victor's horse (cavalry, chariots) and light foot
    /// (skirmishers) not held by an unbroken enemy pursue its fugitives with no distance limit, until
    /// dark (env light gone: the end of evening twilight) or until spent (the existing fatigue and
    /// blown limits) or recalled by an order -- the pursuit of a beaten army, not a body's follow-up:
    /// Pydna, the killing went on till dark (Livy 44.42; Plutarch Aem. 21-22); Zama, Masinissa and
    /// Laelius' horse (Polybius 15.14); Gaugamela, Alexander's pursuit toward Arbela (Arrian 3.15);
    /// Cannae (Polybius 3.116-117). The kill rate is the pursuit model's (pursuit_cas). With
    /// flee_off_k, a body in this pursuit follows fugitives off the map until dark (dark_in). Never
    /// for a command whose doctrine forbids pursuit. 0 = old.
    pub army_pursuit_k: f32,
    /// (form_ground_k) 1 = a change of formation takes longer on broken ground: the drill time is
    /// divided by the order the target formation can keep on the ground under the body (the march's
    /// ground cap: 1 - disorder x rough_sens x 20 x (1.3 - 0.5 drill), at least 0.15). A sarissa
    /// phalanx cannot be formed on a rocky crest in a quarter of an hour (Polybius 18.25.7: Nicanor's
    /// column, on broken ground and still in march order, could not form; 18.31 the phalanx needs
    /// level, open ground). 0 = old. Default 1 (A/B +0.7 at 4 seeds, engine_realism_report.md).
    pub form_ground_k: f32,
    /// (pike_gap_k) 1 = a pike front whose files have come apart is entered through its gaps: when
    /// the broken share of its files on a contact (1 - files_intact(cohesion)) times the contact width
    /// is as wide as the shorter-armed foot's file width x pike_gap_k, the hedge is breached (breach
    /// state). Plut. Aem. 20.4-6; Polybius 18.31.5-7, 18.32; Livy 44.41. See combat.rs pike_gap.
    /// 0 = off. Default 1 (phalanx_report.md: pod neutral, invariants unchanged).
    pub pike_gap_k: f32,
    /// (pedem_k) 1 = a formed foot body losing the shove to a front it cannot reach -- an intact
    /// longer-reach hedge holding it off (held_off) -- gives ground step by step, still facing the
    /// enemy, instead of standing pressed against the points: it steps back out of the points at its
    /// walk (ut.walk x formation speed x fatigue, under displace's cap) and, while that hedge stands
    /// before it, waits at the points' length instead of walking back into them; it closes again when
    /// the hedge comes apart (breached, or its files under half intact). Livy 8.8.9 the hastati
    /// "pedem referentes" into the intervals of the principes; Polybius 18.25.3 (Cynoscephalae) the
    /// Roman left "slowly retiring" before the phalanx; Livy 44.40.8 (Pydna) "not yet in open flight";
    /// Plut. Aem. 20.3-7; Polybius 18.29-30 a Roman cannot get at a phalangite through ten points.
    /// combat.rs pedem_referre, tactics.rs pedem_hold. 0 = off. Default 1 (line_phalanx_report.md: local
    /// A/B -8.3 at 4 seeds, neutral; Pydna Roman losses p50 9.6% -> 2.6%; audit level; inv 0).
    pub pedem_k: f32,
    /// (cleft_k) 1 = a pike front is also entered where its line has clefts: its front stands ahead
    /// of its neighbour's in the line by more than that neighbour's points reach, so the flank files
    /// beside the step are covered by no point, and the enemy at that corner gets in when the
    /// uncovered stretch is as long as pike_gap's room (Plut. Aem. 20.4, some parts pushed back while
    /// others press on; Livy 44.41.6-7; Polybius 18.31.5-7). combat.rs cleft. 0 = off. Not adopted: it
    /// breaks Philip's winning right at Cynoscephalae at first contact, whose syntagmata arrive 9-35 m
    /// out of line (line_phalanx_report.md).
    pub cleft_k: f32,
    /// (ground_dress_k) 1 = a body at rest re-dresses its files only up to the order the ground under
    /// it allows (the march's ground cap), not to full order on broken ground (Polybius 18.31.5-7,
    /// 18.25.7). morale.rs. 0 = off. Adopted (default 1) after the movement deadlock fix: local A/B
    /// -1.7 at 8 seeds, audit level at 8 seeds, invariants 0 (adoption_sweep_report.md 9).
    pub ground_dress_k: f32,
    /// (cav_decide_k) 1 = a horse-against-horse melee is decided in about a minute, not by the slow
    /// drain of a foot fight: while two mounted bodies (neither in flight) are in contact, the fight is
    /// decided at a rate 1/cav_melee_s, and the side with less weight in the contact gives way (the
    /// melee pressure: men engaged, quality, order, fatigue, morale state, mass, armour, charge
    /// impetus, slope; as on foot the side behind on pressure loses the bout, bout_luck 0; Nolan,
    /// Cavalry, its History and Tactics (1853): order and impetus decide). The loser turns and flies, as
    /// in a charge broken before contact, and rallies by the ordinary rally rule; the winner may
    /// pursue. Cavalry seldom stood in a static melee: one side turned at or soon after the shock
    /// (Xen. Hell. 6.4.13, the Lacedaemonian horse "speedily" worsted; Xen. Hipparchicus 8; Muir,
    /// Tactics and the Experience of Battle, ch. on cavalry; Nosworthy, Battle Tactics of Napoleon;
    /// cavalry_charges.md 6, a melee phase of 30-90 s). 0 = old (decided by the morale drain:
    /// Leuctra's horse fight stood 10-18 min). See combat.rs `cav_decide`. First not adopted
    /// (cav_eleph_report.md item 1: Pharsalus -12 to -14, the fourth line's charge on Pompey's horse
    /// was only won while that horse was held in a long melee). Adopted (default 1) with cv_halt_k
    /// (horse at the halt gives way to a foot charge) and cv_evade_k: cavalry_decision_report.md.
    pub cav_decide_k: f32,
    /// (cav_overlap_k) 1 = in cav_decide's horse fight the wider line's files beyond the other's front,
    /// up to the other's depth, wheel onto its flank at the shock and add their weight (the side's
    /// pressure per engaged metre of front): a 41 m line of 81 Continental dragoons against 47 of the
    /// 17th on 24 m (Cowpens s5) no longer loses on the 24 m in contact alone. Warnery, Remarks on
    /// Cavalry (1798) [V]: outflanking, 'extending the front, until it exceeds the length of that
    /// occupied by them', and a wing outflanked overthrows the best horse. combat.rs cav_overlap. 0 = old.
    /// Default 1 (2026-12-09): micro test cav_overlap.rs (80 on ~40 m vs 40 on ~20 m: the narrow line
    /// gives way 11 of 12 seeds, 7 at 0); 15 x 2 seeds 78.85 -> 79.09 (Zama +2.3, Austerlitz +1.5,
    /// Cannae +1.1, Waterloo -2.2; Hastings, Agincourt and Cynoscephalae identical: the earlier
    /// first-chunk -17.6 there was noise), inv 0 (switch_debug_movement_report.md).
    pub cav_overlap_k: f32,
    /// (reshape_occ_k) 1 = a change of a body's footprint (reshape_to: a change of formation, the
    /// periodic re-fit of its frontage, a defile) is judged against a friendly body of beasts or cars
    /// by the ground its beasts stand on (`occ`), as `battlesim inv` and footprint_room judge it, not
    /// by that body's box, which spans the intervals between the beasts. 0 = old (box): a body
    /// narrowing and deepening could step onto a beast while staying no deeper in the box
    /// (Gaugamela s1 with axis_keep_k, t 5680, Immortals/Guard 2 onto Indian elephants (15), -2.1 m;
    /// switch_debug_movement_report.md). Default 1 (2026-12-09) with axis_keep_k: 15 x 2 seeds -0.56
    /// together, inv 0; alone +0.07 but it moved Gaugamela s2 onto a routed horse body held in melee
    /// inside the Companions (fug_in 253, a rout/melee fault handed off).
    pub reshape_occ_k: f32,
    /// (wheel_room_k) 1 = a horse body that would give way in cav_decide's quick rule but has no room
    /// to wheel and face about (free ground beside it, on either flank, narrower than its own front:
    /// Polybius 12.18.3 [V]; World::wheel_room) does not turn: the fight is fought out by the drain.
    /// Cannae, the river flank: "there were none of the normal wheeling evolutions, but having once
    /// met they dismounted and fought man to man" (Polybius 3.115.2-3 [V]; Livy 22.47.3 [V]). 0 = old. Default 1
    /// (pod A/B 24 seeds +0.1, thr 16: Cannae +2.4, Pharsalus -2.7; inv 0 on 15 x 1-4; circ_cannae_report.md).
    pub wheel_room_k: f32,
    /// Mean duration of a horse-against-horse melee, s: cavalry_charges.md 6 (30-90 s), midpoint.
    pub cav_melee_s: f32,
    /// (cv_evade_k) 1 = a mounted skirmisher rides off from enemy horse only if its horses can
    /// outrun them (its run above theirs, not blown): evasion is the light horseman's escape by speed,
    /// and a swarm cannot ride away from horse as fast as itself (Polybius 3.116.5, the Numidians
    /// "attacking from all sides" the slower Roman horse; the same outrun test as the jav_horse charge
    /// rule in combat.rs). Light horse against light horse closes and fights it out: Masinissa's
    /// Numidians stripped the Carthaginian left of its Numidian horse (Polybius 15.12.2-3, 15.12.6;
    /// Livy 30.33.14), at Cannae the Numidians and the Roman allied horse skirmished, but the
    /// Numidians were the faster (Polybius 3.116.5). 0 = old: a skirmisher evades all horse within
    /// 200 m, so two swarms of the same horse evade each other without end (Zama: Masinissa and the
    /// Numidian allies dance 07:10-08:30 for 14 dead). tactics.rs skirmisher evasion. Default 1
    /// (cavalry_decision_report.md).
    pub cv_evade_k: f32,
    /// (cv_halt_k) 1 = horse at the halt cannot stand a determined foot charge. A horse body's
    /// resistance to a charge is its impetus: in the foot-charge test (resolve_charges, the contest of
    /// nerve r = a / (a + d)) the mounted defender's d is scaled by its own impetus toward the
    /// attacker, 0.4 + 0.6 x (speed toward the attacker / its run), the same law the test already
    /// applies to the attacker's impetus (du Picq: the effect of a charge is moral), so horse standing
    /// still keeps 0.4 of its steadiness and horse counter-charging at the gallop all of it. The
    /// pre-gunpowder damping (era_k 0.35, "close-order shielded bodies were built to receive a
    /// charge") is for foot and does not apply to horse. Sources: Caesar BC 3.93-94 (the six cohorts
    /// ran out at Pompey's horse "with such speed" that none of the horse could stand, all turned and
    /// fled to the hills); Plutarch Pompey 69.3-5 and 71.4-5, Caesar 45.1-3 (the cohorts ran at the
    /// horse thrusting their pila at the riders' faces, and the horse turned without a blow); the
    /// cavalry rule that horse must never receive a charge standing (Frederick II, cavalry
    /// regulations 1743 and Instructions for his Generals 1747 [M]; Nolan, Cavalry 1853 [M]).
    /// 0 = old: halted horse defends like formed foot (the cohorts falter short of the horse).
    /// Default 1 (cavalry_decision_report.md).
    pub cv_halt_k: f32,
    /// (eleph_horse_k) 1 = horses do not stand to elephants: a cavalry body that an elephant charges,
    /// or that is in contact with one, draws off out of its reach (evades) if it can outrun it (its
    /// horses' run above the beast's, not blown), instead of breaking before it (the old +0.3 to the
    /// break chance) or standing in melee with it. Horses will not face elephants (Arrian 5.10.2,
    /// 5.11.4: Alexander dared not put his horse across in face of them), nor strange beasts (Hdt
    /// 1.80: horses cannot bear the sight or smell of the camel); Alexander's cavalry fought for
    /// hours beside Porus' elephants without being broken by them (Arrian 5.16-17), and the beasts,
    /// slower than horses, were dealt with by the foot (5.17.3-7). Horses that cannot get away still
    /// break (Heraclea, Plut. Pyrrhus 17; Zama, Polybius 15.12). 0 = old. Adopted (default 1) once
    /// movement.rs made elephants friend obstacles: local A/B +1.2 at 8 seeds, audit level,
    /// invariants 0 (adoption_sweep_report.md 5; earlier pod +9.2 at 4 seeds, cav_eleph_report.md 2).
    pub eleph_horse_k: f32,
    /// (occ_k) 1 = an elephant or chariot body holds only the ground its beasts or cars stand on
    /// (phys.rs `occ`: about 3 x 6 m a beast with its crew, 3 x 5 m a four-horse chariot, in the
    /// file interval of its line, Arrian 5.15.5 a plethron apart), and that ground is held against
    /// friends: a beast stops at contact with a formed friend or another beast instead of walking
    /// onto it, friends standing on each other's ground draw apart (resolve_friend_overlaps), and the
    /// interval between the beasts is open ground that friends pass through, as the beasts are driven
    /// through the intervals of a line (Polybius 15.9.7-10, 15.12.4; Livy 30.33.1-3; Arrian
    /// 5.15.5-7, 5.17.3; Arrian 3.13.6 for chariots). A loose body of men left too little ground for
    /// its men by the close-order friends in its outline (phys.rs `loose_crowded`) steps to where it
    /// has room. 0 = old: the beasts' whole spaced line was one solid box to a friend's march step and nothing
    /// else, so beasts stood on their friends for hours after a fight (adoption_sweep_report.md 5;
    /// open_order_report.md). Adopted (default 1): local A/B -10.3 at 8 seeds (neutral, thr 28),
    /// audit overlap 1.17 -> 0.03 a snapshot (elephants and chariots 1.14 -> 0.02), drift_idle level,
    /// inv 0 on 15 battles x seeds 1-4 under the occupied-ground count.
    pub occ_k: f32,
    /// (push_files_k) 1 = the push (melee pressure) of a push-depth formation counts the files in
    /// contact x 2 fighting ranks (melee_dynamics.md 9), and the depth law carries every rank behind
    /// them; 0 = old (it counted the formation's striking ranks, 5 in a sarissa phalanx, then
    /// multiplied by the depth law that already holds those ranks: the front five counted twice).
    /// Polybius 18.29.2-30.4: the first five ranks' sarissas project and strike, the ranks behind
    /// "press forward with the weight of their bodies"; the strikes stay in the blow term
    /// (`engaged`). Cynoscephalae: the 32-deep phalanx's pressure 107 against 23 on a Roman maniple.
    /// Adopted (default 1): pod +12.3 at 4 seeds, invariants 4 -> 0, audit level outside the
    /// elephant pairs (cav_eleph_report.md item 3).
    pub push_files_k: f32,
    /// (pursuit_anchor_k) 1 = a body that has pursued to its limit (500 m ordered, 1800 m free) is
    /// not tempted into a fresh chase from the end of the last one: it goes back to its station
    /// and re-forms first (it may pursue again once it has reached it). And a fleeing body within
    /// 80 m is no longer an enemy "upon" a body attacking (decide_attack): following it is a
    /// pursuit, under the pursuit rules, unless it is in hand contact (Agincourt seed 1: archers
    /// under an attack order with pursue false "charged" a routed French battle 1.2 km to the map
    /// edge). An ordered (limited) pursuit is a follow-up
    /// to secure one's own victory (conduct/agincourt.md; the pursuit limits in tactics.rs), not a
    /// relay across the map (Agincourt seed 1: York's battle and the archers chased 1.2 km to the
    /// map corners). 0 = old.
    pub pursuit_anchor_k: f32,
    /// (remnant_k) 1 = a body under a withdraw, move or leave order whose only hand contacts are
    /// fugitives (routing or broken remnants pressed against it) is not held in the press: it obeys
    /// the order and marches off. Men already running cannot hold a formed body that means to go;
    /// the fight is over when the enemy has turned (Thermopylae seed 1: the Spartiates held in
    /// "melee" for over an hour by 4-40 broken Persians, ignoring the 09:54 withdrawal to the
    /// hillock, Hdt 7.225). 0 = old (any contact holds it). Default 1 (A/B within noise:
    /// engine_realism_report.md).
    pub remnant_k: f32,
    /// (via_reach_k) 1 = a waypoint of a route (`via`) is passed once it lies under the body's
    /// footprint, or once the body, held up by friends, stands within its own half-diagonal of it:
    /// a waypoint is a route marker (a gate, a ford) for the whole body, not a 3 m spot each body's
    /// centre must touch. Bodies converging on one waypoint otherwise block each other on it
    /// (Thermopylae seed 2: five Immortal bodies frozen for an hour round (2840, 460)). 0 = old.
    /// Default 1 (A/B within noise: engine_realism_report.md).
    pub via_reach_k: f32,
    /// (route_march_k) 1 = a body ordered along a route (`via`) marches by the route as a column on
    /// a road does (command.rs):
    /// (a) it joins the route at the nearest point when a later leg is nearer to it than the
    /// route's first waypoint, dropping the waypoints of the legs it is already past;
    /// (b) a `deploy: column` order along a route halts its column on the route: the head at the
    /// destination facing along the last leg, the bodies behind it strung back along the road they
    /// came by (each body's depth and the column gap apart), the head slot going to the body
    /// furthest along, and each body leaving off the waypoints beyond its own slot.
    /// 0 = old: every body marches to the route's first waypoint, wherever it stands, and the
    /// column's slots run straight back from the destination along the bearing from the command's
    /// centroid, over whatever ground lies there. Thermopylae on the real ground (seed 2): at
    /// 09:00 eight of Hydarnes' ten bodies stood 100-270 m from the path's later legs after
    /// driving the Phocians to the peak and countermarched 220-490 m to its head at (1450,1500),
    /// through the bodies filing on, up and down the 40% plateau edge, two of them locked side by
    /// side there until the end; with (a) alone the column came down by 09:40 and then stood
    /// jammed at the foot of the path for over an hour, the slots of the bodies behind the head
    /// lying 100-500 m up the cliff band north-west of the destination. Default 1 (adopted: local
    /// 15 x 24 seeds +0.2, neutral; inv 0 on 15 x 1-4; audit seeds 1-2 mixed within noise; real-ground
    /// Thermopylae 16 seeds 75.5 -> 78.4; circ_thermopylae_report.md 13).
    /// >= 2 also lets a pursuer checked by a fresh enemy resume the same fixed-point attack
    /// past its single approach waypoint if it has passed the objective along the final leg
    /// and lies within one final-leg length of the objective, with passable ground
    /// to its assigned slot. New orders keep their routes. See cowpens_video.md.
    pub route_march_k: f32,
    /// (flee_off_k) 1 = fugitives who reach the map edge leave the field (dispersed, not casualties)
    /// instead of standing pressed against it: the edge is not an obstacle to men running away.
    /// Losses to the pursuit beyond the map come from the pursuit model, not from bodies parked at
    /// the edge: each enemy body pursuing them when they go follows them off for the rest of its
    /// pursuit (its pursuit limit less the ground already ridden, tactics.rs), cutting them down at
    /// its present pursuit rate (combat.rs pursuit_hit) for the time that takes at the fugitives'
    /// speed; it is then away from the field for the ride out and back at its own speed (the
    /// pursuit returning: Zama, Polybius 15.14.7-9; Livy 30.35). 0 = old (fugitives slide along the
    /// edge and stay on the map, standing in for the pursuit ground beyond it).
    pub flee_off_k: f32,
    /// (close_k) 1 = a line closes its intervals when a body leaves it: a formed body standing on
    /// its order (Hold, or Attack at its slot, not fighting) whose neighbour on the side toward its
    /// command's centre is gone sidesteps toward the centre, along its front and without turning,
    /// until its interval to the next standing body is the one it was drawn up at (the interval of
    /// its order's slots). The centre is the command's standard: its median body. Sources:
    /// Asclepiodotus xii.5, xii.8 ("close up to the right, and then face to the front"); Hastings,
    /// the English line contracting on the standard as it was thinned (William of Poitiers; Wace,
    /// hastings_deepdive_report.md); 1791 Reglement (intervals of 8 toises restored, "serrez");
    /// Steuben 1779 ch. on closing files. At the walk (the drill's flank march: ut.walk). 0 = old.
    pub close_k: f32,
    /// (fire_harm) 1 = fire one cannot answer amplifies the morale effect of the harm it does
    /// instead of a flat m_unanswered per minute (morale audit #6; du Picq: the fire one cannot
    /// reply to; Carrhae, Plutarch Crassus 24-27, and Arsuf 1191, Baha ad-Din: harmless arrows
    /// were borne for hours). The loss, suppression and fear-shock terms are multiplied by
    /// 1 + m_unanswered / m_loss_k while under fire with no weapon able to reply. The factor is a
    /// unit conversion of the old constant: at the reference loss rate m_loss_ref the extra drain
    /// equals the old m_unanswered (morale_cohesion.md 9.1: a6 = 0.05 against a1 = 0.10 per 1%/min
    /// is the same order). 0 = old.
    pub fire_harm: f32,
    /// (fat_target, with mor_relax) 1 = fatigue lowers the recovery target instead of draining
    /// morale every minute (a rate applied to a state, morale audit #6/#1): target -= (m_fatigue /
    /// rec_k0) x sens x fatigue, the equilibrium the old drain reached against the base recovery
    /// rate (morale_cohesion.md 9.1: a7 = 0.02/min at full fatigue against b1 = 0.02/min gives the
    /// same ratio, 1). Tired men's spirit settles lower; it does not leak away at rest. 0 = old.
    /// 2 = also under the additive recovery (mor_relax 0): fatigue lowers the level the recovery
    /// closes to by (m_fatigue / m_recover) x sens x fatigue, at the recovery's own rate (quartered
    /// under fire or in contact, morale_cohesion.md 7), i.e. the m_fatigue term is scaled by the
    /// recovery's factor (morale.rs); at rest with the full cadre it is the old drain exactly.
    pub fat_target: f32,
    /// (reshape_edge_k) 1 = a body edging away from what blocks its new footprint (`reshape_to`)
    /// keeps the edge only when it leaves the new footprint less deep in what blocks it; otherwise
    /// it stands where it was. A body wedged between two friends no longer steps off one and back
    /// off the other every tick (Waterloo s1: a square 0.83 m to and fro for half an hour). 0 = old.
    pub reshape_edge_k: f32,
    /// (wedge_depth_k) 1 = a formed body wedged with a friend through its depth (phys.rs, the
    /// wedged pair: "shallower by `step`, the files spreading to both flanks") grows shallower
    /// only down to half its own depth in ranks and never under one rank. Spreading the files
    /// to the flanks from the rear is the doubling of the front, which halves the depth once
    /// (Asclepiodotus, Tactics 10.17-18, the doublings by number; Règlement du 1er août 1791,
    /// the line of three ranks and the column of nine: drill_manuals_1791_1792.md 2.3): no drill
    /// thins a body further, and a man or a horse is a rank deep. The step went down to 1 m
    /// whatever the formation: Hastings s2, Breton knights 5 (100 horse, cav_line in 3 ranks,
    /// 33 x 9 m) went 59 x 5.1 -> 159 x 1.9 m in one tick at 10:00 (less than one rank of 3 m
    /// horses), and the re-dress to 33 x 9 m (reshape_to every 15 ticks) was refused for want of
    /// room for the rest of the fight. visual_defects.md 5, thin_bodies_report.md. 0 = old. On since 2026-12-11.
    pub wedge_depth_k: f32,
    /// (ground_rest_k) 1 = a weapon with `ground_rest` (the Indian bow, set on the ground to draw)
    /// shoots at its rate x (1 - ground wetness), and takes no rain misfire (a bow does not
    /// misfire: data_audit.md 3). Curtius 8.14.19, verified in the Latin (LacusCurtius). 0 = old.
    pub ground_rest_k: f32,
    /// (dust_k) 1 = dust blown into a body's face takes its sight: a wind over dry ground raises
    /// dust from Beaufort force 4 ("raises dust and loose paper", 5.5 m/s), and the share lifted
    /// rises linearly to full at force 6 ("strong breeze", 10.8 m/s), the "strong and blinding
    /// wind" that carried dust "into the eyes of the Romans, which prevented them from seeing their
    /// enemies" (Appian, Hann. 22; Livy 22.46.9 "prospectum ademit"; Plutarch, Fabius 16). It is
    /// scaled by the dry share of the ground (1 - wetness) and by how squarely the wind meets the
    /// body's front (the cosine; none with the wind abeam or behind). Sight is 1 / (1 + smoke_k x
    /// dust), the conversion dense powder smoke already uses: the shooter's aim (Appian 22: "the
    /// impetus of the Roman missiles was lessened") and the shield's warding of blows and missiles
    /// the man cannot see coming (Appian 22: "not being able to see and avoid the enemy's weapons").
    /// 0 = no dust (before).
    pub dust_k: f32,
    /// (first_break_k) 1 = when both armies have broken by the end, the one that broke first is
    /// beaten: it left the field to the other, whose own break came later, in the pursuit. 0 = old
    /// (zones held, then relative losses, as when neither has broken).
    pub first_break_k: f32,
    /// (chariot_wheel_k) 1 = a chariot on wet ground sinks by its wheels: its mud factor in
    /// Terrain::move_cost is the wheeled carriage's (1.4, artillery and engines) instead of the
    /// horse's (0.9). Curtius 8.14.4 (verified in the Latin, LacusCurtius: 'graves et propemodum
    /// inmobiles currus inluvie ac voraginibus haerebant'); Arrian 5.15.2 (Chinnock, Wikisource).
    /// 0 = old. Default 1 (only chariots on wet ground change, so only Hydaspes moves: 16 seeds
    /// 72.0 -> 73.8, Macedonian wins 15 -> 16; circ_hydaspes_report.md).
    pub chariot_wheel_k: f32,
    /// (wall_walk_k) 1 = horse whose horses refuse to crash into a standing wall of foot (the
    /// `charge_refused` test) need not always swirl and fall back: before firearms, where the
    /// foot's weapons do not outreach the riders' (reach gap within reach_gap_m, as held_off), the
    /// riders come on at a walk to the wall and fight it hand to hand in the engine's ordinary
    /// melee (melee_power with its horse terms, no impact, no charge bonus), until the existing
    /// static-melee recoil takes them off (or they get the better of it). William of Poitiers,
    /// Gesta Guillelmi II.17 (Latin read, CfA Bellaria 34): 'subveniunt equites ... pudet eminus
    /// pugnare, gladiis rem gerere audent ... sic aliquandiu summa vi certatur'; the English
    /// 'sustinent vel propellunt ausos in se districtum ensibus impetum facere'. The Bayeux
    /// Tapestry shows knights at the halt against the wall, spears overarm. Replaces the one-off
    /// strike bout (cav_strike) for those horse. 0 = old. Default 1 (wall_assault_report.md: A/B -2.3
    /// at 4 seeds, neutral; Hastings 16 seeds 64.5 -> 64.8; inv 0 on 15 x 4; audit face3 -2.2).
    pub wall_walk_k: f32,
    /// (halt_feed_k) 1 = the slow store's recovery at a halt (5%/h: the fed rate, a mean glycogen
    /// storage rate of 5-6 mmol/kg ww/h over the recovery with carbohydrate eaten, against a store
    /// of ~80-120 mmol/kg ww) falls to the unfed rate (1-2 mmol/kg ww/h by gluconeogenesis
    /// "even in the absence of post-exercise CHO intake"; Burke, van Loon & Hawley 2017, J Appl
    /// Physiol 122:1055, author manuscript read) for a body that cannot stand down to eat: an enemy
    /// within a bowshot (~300 m, Strategikon, Dennis 1984 note 3), or shot at or in hand contact
    /// this tick. Rate x 1.5/5.5 (midpoints).
    /// wall_assault_report.md. 0 = old. Default 1 (rally_report.md): the Cannae loose-body
    /// overlaps no longer occur (inv 0 on 15 x 4), the A/B is neutral, and the audit's idle_off rise
    /// (23.6 -> 30.3) is 80% idle bodies after an army has broken (traced example by example).
    pub halt_feed_k: f32,
    /// (screen_pass_k) 1 = light troops (a `skirmisher` unit type) standing formed before their own
    /// line give way to it when it comes up behind them to close with the enemy: a formed friend
    /// advancing to hand-to-hand (mode Attack, not a shooting style) whose next step would carry its
    /// front into them. They fall back straight through it to stand just behind its rear rank, as a
    /// passage of lines (`passing_lines`: no overlap is a violation while it lasts, and the tail
    /// walks clear), at their own retiring pace, then take up their order again behind it. Vegetius
    /// 2.17 (Latin read): the ferentarii, archers and slingers 'ante aciem praecedentes' ...
    /// 'revertebantur ad suos et post eos stabant'; 'excipiebant autem proelium gravis armatura';
    /// Polybius 15.9.9-10 (read): the velites in the intervals, to open the action and, forced
    /// back, to retire through the lanes to the rear; William of Poitiers, Gesta Guillelmi II.17
    /// [V]: the foot came up behind the archers, and 'subveniunt equites et qui posteriores fuere
    /// fiunt primi'. passage_report.md. 0 = old. Default 1 (only formed light troops change:
    /// Hastings' archer blocks, Waterloo's riflemen and tirailleurs; local 15 x 4 +9.6, Hastings
    /// 16 seeds 63.6 -> 64.8, knights stuck behind the archers 59-64% -> 8-9% of steady minutes;
    /// inv 0 on 15 x 4; pod A/B with halt_feed_k +0.6 at 16 seeds).
    pub screen_pass_k: f32,
    /// (chief_rally_k) 1 = the commander-in-chief rides to his own men in flight and rallies them
    /// where they run: while any body of his army (not light troops) is routing and the army
    /// still stands, he rides at the gallop to the nearest such body (William 'rushed towards them,
    /// met them as they fled and halted them ... Baring his head and lifting his helmet', William of
    /// Poitiers, Gesta Guillelmi II.17 [V, translation]; Sulla at Orchomenus 'pushed his way through
    /// the fugitives against the enemy ... The fugitives rallied', Plut. Sulla 21.2 [V]; Caesar
    /// at the Sambre, BG 2.25 [V]: 'his coming brought hope to the troops and renewed their
    /// spirit'). A routing body he is with (`leader_with`) may rally at the ordinary rate (with his
    /// aura) without first running the rally_min_s and getting rally_clear_m from the enemy: the
    /// men are stopped by him where they are, not after they have run clear. Not in hand contact.
    /// rally_report.md. 0 = old. Stays 0: pod A/B WORSE (-50.2 at 4 seeds) before the radius and
    /// leads-from-front conditions, still negative after (Cynoscephalae -8.3, Leuctra -3.9 at 8 seeds).
    /// Candidate under the build-it-right rule (micro test crates/sim/tests/chief_rally.rs:
    /// the consul rides in among his fugitives, 4 m; first rally 631 -> 432 s mean over 12 seeds).
    pub chief_rally_k: f32,
    /// (chief_shield_k) 1 = a commander-in-chief is not a front-rank file: he fights inside his
    /// household, whose men interpose their shields and bodies, so only a share of the blows and
    /// missiles that would reach a front-rank man of the body he is with reach him (William had
    /// three horses killed under him and lived, WP II.18 [S]). The share is derived, not fitted:
    /// s = ln(1 - P_w) / ln(1 - P_f), where P_w = 4/58 = 0.069 is the share of winning C-in-Cs killed
    /// in the pre-gunpowder battles of leader_risk.md section 3 (Callimachus, Brasidas, Epaminondas,
    /// Murad I), and P_f the per-battle death chance of an unshielded leader in a winning front rank:
    /// victors lose ~5% dead (Krentz, GRBS 26, 1985), concentrated ~4x in the fighting ranks
    /// (leader_risk.md section 2), at the officer ratio leader_risk_k (1.4): P_f = 1 - (1 - 0.2)^1.4
    /// = 0.27, s = 0.23. Only while the household stands: not once the body he is with is in flight,
    /// when the ring round him breaks with it and he is a man in the press like any other (Harold
    /// at the end; Paullus, Livy 22.49). leader_shield_report.md. 0 = old.
    pub chief_shield_k: f32,
    /// (chief_rumour_k) 1 = a commander-in-chief struck down but not killed (wounded) is believed
    /// dead by his army: it takes the news of his death (leader_lost_shock at the killed size) and
    /// its break threshold drops as for a dead chief (army_phase resolve), until he shows himself:
    /// alive, with a body of his army that is not in hand contact, where its men can see him. 'The
    /// Normans believed that their duke and lord had fallen ... Baring his head and lifting his
    /// helmet, he cried, Look at me' (William of Poitiers, Gesta Guillelmi II.17 [V, translation]);
    /// Alexander at the Malli town, believed dead by the army until shown to it (Arrian 6.12-13 [S]).
    /// leader_shield_report.md. 0 = old.
    pub chief_rumour_k: f32,
    /// (chief_post_k) 1 = a leader marked `mounted` in the scenario who leads from the front is posted
    /// with the mounted bodies of his post where it has any, and rides clear of a routing body as a
    /// rider does (leader_ride_k); with chief_shield_k, a blow his household and horse take for him
    /// may kill his horse under him ('horse killed under him', the start of chief_rumour_k). WP
    /// II.17-18 [S]: William fought among his knights and had three horses killed under him.
    /// leader_post_report.md. 0 = old.
    pub chief_post_k: f32,
    /// (repulse_k) 1 = foot whose assault is beaten off falls back and re-forms instead of routing.
    /// It applies to a body attacking (Attack mode) whose fighting ranks lose heart, but only when:
    /// its order holds (cohesion, rear ranks); it has lost less than a quarter (the low bound of
    /// morale_cohesion.md 8's 25-40%); nothing threatens its flank; and the enemy before it holds
    /// its ground (holding, no horse or beasts, none charging or pursuing). It falls back under
    /// control to the rally distance (rally_clear_m), re-forms (the rally path) and comes on again.
    /// If it is caught in hand contact on the way, the recoil is a rout. Sources: the Normans
    /// attacking 'with sallies and different movements' (William of Poitiers, Gesta Guillelmi
    /// II.21 [V, extract]); the Medes and then the Immortals at Thermopylae attacking again and
    /// again and drawing off (Hdt. 7.210-211); the assaults on Hougoumont renewed through the day [S].
    /// Pod A/B -5.3/-3.0/+0.2 at 4/8/16 seeds, inv 0, audit unchanged: adopted. repulse_report.md.
    /// 0 = old (a beaten assault routs).
    pub repulse_k: f32,
    /// (leader_news_k) 1 = the loss of a leader (killed, wounded, fled) reaches his men by sight and
    /// by word, not in one tick at any distance (with army_news 0). The shock and its recipients
    /// are unchanged. The weighting: full to bodies that see where he fell within his aura radius;
    /// r/d to those who see it from further; to the rest only when the word arrives, d / courier
    /// seconds later, at r/d. Sources: Xen. Anab. 1.9.31 [V, Dakyns]: Ariaeus 'no sooner perceived
    /// the fall of Cyrus than he betook himself to flight'. 1.10 and 2.1.2-3: the Greeks on the
    /// other wing 'were in complete ignorance of his death' until messengers came at daybreak.
    /// collapse_triggers.md implication 2: 'units near and within sight of the leader, weighted by
    /// proximity'. The size is not sourced (leader_news_report.md). Pod A/B -3.7/-2.2/-1.7 at
    /// 4/8/16 seeds, inv 0, audit no worse: adopted. 0 = old.
    pub leader_news_k: f32,
    /// (mail_k) 1 = arrow_energy_k's rule for mailed men (unit `mail_j`, the energy to defeat
    /// riveted mail over padding, Williams 2003 via Devereaux 2019) and for a shield whose cover
    /// leaves exposed parts armoured differently from the rest (`cover_out`: a shield wall leaves the
    /// head, shins and feet). Data: the Hastings housecarls (hauberk, kite shield, Bayeux Tapestry)
    /// and the Norman self bow's release energy. arrow_energy.md section 5. Pod A/B +0.5/-0.4/-0.6 at
    /// 4/8/16 seeds (only Hastings moves), inv 0, audit no worse: adopted. 0 = old.
    pub mail_k: f32,
    /// (army_rule) 1 = the army breaks on the share lost or fleeing of the troops actually
    /// committed (engaged in melee or under fire within army_window_s, or already out), against
    /// theta x resolve x (1 + intact reserve / committed): theta = 0.40 for a fresh line falling to
    /// 0.25 for an exhausted one (morale_cohesion.md 8: "collapse thresholds around 25-40% of
    /// frontline units broken within an hour, lower when the army is already exhausted"), by the
    /// committed bodies' mean fatigue; the intact reserve (formed, steady or shaken bodies not
    /// committed) raises it (Clausewitz, On War IV.4/IV.9: the commander judges the battle lost
    /// by the ratio of fresh reserves left). The scenario-level army_break is ignored. A reserve
    /// must be free to move: not threatened in flank or rear and not touching the enemy.
    /// 1 = lost-or-fleeing men (casualties + fugitives, as bad_frac); 2 = units broken, as the doc
    /// counts them (a routing/broken/gone body by its starting strength, a standing one by the men
    /// who slipped from its ranks; casualties of a body still standing do not count). 0 = old.
    pub army_rule: f32,
    /// (safety_k) 1 = foot that keeps the "safety distance" is struck only in the flurries. Sabin
    /// (JRS 90, 2000, pp. 6-7, 14-15 [V]): formed lines stood a few yards apart and "sporadically
    /// came into contact ... for a brief and localized flurry of hand-to-hand combat", which ended
    /// when one side stepped back "to re-impose the 'safety distance'"; an hour of continuous
    /// contact "would surely produce grossly ahistorical mutual casualties". What removed that
    /// distance turned the stand-off into slaughter: troops "too closely packed together", flank
    /// and rear attacks that "crowded the victims in on one another, removing their ability to
    /// re-establish the 'safety distance'" (p. 15). So the melee rate (melee_mult, the hand-to-hand
    /// rate) acts on a body in full while it cannot step back (fleeing, packed, files broken up,
    /// struck on flank, rear or two faces, breached, no room behind) and for the share
    /// `safety_duty` of the contact time while it can. 0 = old (struck the whole time).
    pub safety_k: f32,
    /// (fire_ranks_k, bug hunt #1-2) 1 = foot in loose order (file_w >= 2) and lobbed missiles
    /// (bows, slings) shoot from every rank, not only the formation's fire_ranks, while the body's
    /// ammunition was always pooled over all its men (so the firing ranks spent everyone's arrows,
    /// at a 5-20x slower rate for 5-20x as long). In loose order each man has his own line; bowmen
    /// in a shield-and-bow block shoot over the front (Hdt 7.61, 9.61-62; Strategikon II.6).
    /// 2 = also: a thrown weapon (non-lobbed missile of <= 60 m) is the thrower's own -- the firing
    /// ranks spend their own javelins, not the rear ranks' too (two pila a man, Polybius 6.23.8-11);
    /// before, the front rank of an 8-deep maniple threw 16 pila each in a duel at ~6 m. 0 = old.
    pub fire_ranks_k: f32,
    /// (evade_once_k, bug hunt #5) 1 = one break-before-contact roll for a horse charge on horse, and
    /// none when javelin horse has just ridden off (`outrun`); 0 = old (a leftover debug roll, then a
    /// second roll that could rout a body that had evaded). Adopted (default 1, with first_volley_k):
    /// adoption_sweep_report.md 6.
    pub evade_once_k: f32,
    /// (first_volley_k, bug hunt #7) 1 = the first volley after a pause of 90 s gets its first-volley
    /// effect on the tick it is fired (first_left was set only after compute_fire had read it). 0 = old.
    /// Adopted (default 1): adoption_sweep_report.md 6.
    pub first_volley_k: f32,
    /// (first_care_k) 1 = the opening volley's premium is only what the engine models elsewhere: the
    /// word of command (controlled-volley aim 1.3 against fire at will 0.75 + 0.25 discipline,
    /// Muir, Nosworthy, Hughes via musket_fire.md 3) and clean air (the smoke field, `vis_smoke`); the
    /// weapon's `first_volley` (2.0 musket, 1.5-1.8 rifles; "loaded, aimed, clear air", no source)
    /// no longer multiplies the hit chance on top of them. The sources name four causes for the first
    /// volley being the most effective: the careful first load (Selesky, Encyclopedia of the American
    /// Revolution [S]), aim under command (Muir [S]), clear air and a clean piece before misfires rise
    /// (Nosworthy pp. 203-204 via Palouse Wargaming Journal [S]); none gives a figure (musket_fire.md 1b,
    /// Hughes, Muir, Nosworthy, Haythornthwaite searched, not found), so the two unmodelled ones
    /// (care of the load, the clean piece) count 1. The hit table is average battle practice (Hughes's
    /// 3-5 per 100 at 100-200 yd, musket_fire.md 1b), not a later-volley floor. 0 = old (x first_volley).
    pub first_care_k: f32,
    /// (flee_round_k) 1 = a fugitive body held up by a formed body and going round it keeps to the
    /// side it took (last tick's heading off its line of flight) until that side is shut: a crowd
    /// streams along an obstacle to its end. 0 = old (the sides tried afresh each tick, which can
    /// leave a body stepping left and right on the spot). Default 1 (pursuit_report.md).
    pub flee_round_k: f32,
    /// (fug_solid_k) 1 = a crowd of fugitives is solid ground to a formed enemy body and a formed
    /// enemy body is solid to the crowd, for every change of footprint and not only for the march
    /// step: a formed body (march, push, turn, change of formation, arrival) stops at contact with
    /// an enemy fugitive crowd and cuts it down there (pursuit_hit, within the 2.5 m contact) instead
    /// of walking through it, and a fugitive crowd's men face about where they stand (an about-face
    /// of more than a right angle sweeps no ground) and turn or spread their crowd further only where
    /// it enters no formed enemy body. Men cannot pass through a body of men standing in its ranks:
    /// the fugitives go round it (flee_round_k), are held against it and cut down, or surrender
    /// (morale.rs: blocked, hemmed). Fugitives jammed against a formed line or an obstacle are
    /// killed or taken where they stand, not run through it: Polyb. 3.116.9-11 (Cannae, the circle
    /// closed and the Romans killed where they stood), Xenophon Hell. 4.4.11-12 (the Long Walls of
    /// Corinth: the Argive fugitives jammed against the wall were cut down and fell in heaps). 0 = old (pursuers marched through routers; a fugitive's box
    /// turned and grew into the enemy; rout_thru_report.md). 2 = also an enemy body not in close
    /// order (skirmishers, open-order horse, elephants, a battery) is solid to a formed body and a
    /// formed enemy body to it, so that no body routs where it stands inside a formed enemy's
    /// ranks. Default 2 (rout_thru_report.md).
    pub fug_solid_k: f32,
    /// (nobay_k) Foot whose firearms carry no bayonet (unit tag `no_bayonet`) against formed enemy
    /// foot with a longer melee reach (bayonets, pikes). 1 = such a body cannot lean on the points: its
    /// weight on that front counts only as far as the bayoneted files are broken (x (1 - files_intact)),
    /// and it is held off as by a hedge (held_off: it gives ground step by step, pedem_k, and is not
    /// pressed into its own ranks). 2 = also: a body under a fire-and-retire order (volleys_then_retire)
    /// that the bayonets reach before its volleys are fired retires as ordered at once instead of
    /// standing to the bayonet. Sources: Tarleton 1787 p. 216 [V] the militia 'after a short contest,
    /// were dislodged'; Morgan to Greene 19 Jan 1781 the militia 'kept up a Fire by Regiments retreating
    /// agreable to their Orders' and Mackenzie, Strictures (1787), they 'gave way on all quarters, and
    /// were pursued to their continentals' (both as quoted in JAR 2025, conduct/cowpens.md [S]);
    /// Bunker Hill, the redoubt's defenders without bayonets left it once the regulars came over with
    /// the bayonet (conduct/bunker_hill_guilford.md A.5-A.6 [S]); Guilford, the NC militia's line
    /// fired and went back into the woods before the British line (B.5 [S]). 0 = old. Default 1
    /// (pod A/B 4 seeds: Cowpens 73.1 -> 72.0, every other scenario identical; inv 0; audit level;
    /// militia-British contact 17-184 -> 9-58 body-min, circ_cowpens_report.md). Default 2 with
    /// retire_face_k, which steps the retiring body back facing the bayonets until clear (alone, 2
    /// faced about in contact and was caught from behind).
    pub nobay_k: f32,
    /// (helpless_k) 1 = foot in melee packed by the press (press_k `packed`, the share of its men with
    /// no room to strike) takes the unanswered-harm drain m_unanswered on that share, as under fire
    /// it cannot answer, counted once with the fire term (the larger). Du Picq, Battle Studies (lines
    /// 7340-7343, 7848-7855 of the Gutenberg text, dupicq_battle_studies.md): exposed 'to injury
    /// without being able to return blow for blow'; 'the instinct of man is not to let himself be
    /// killed without defending himself'. Leuctra: the Spartiates packed against their own line sat
    /// with their blows and shove at zero for 40+ min at morale above 0.8 (circ_leuctra_report.md 6).
    /// 0 = old. Default 1: pod A/B 24 seeds +0.5 (threshold 16; Leuctra +1.8, Cannae -2.3); inv 0 on
    /// 15 battles x seeds 1-4; audit (Leuctra, Cannae, seeds 1-4) face3 2.30 -> 1.76, holes 0.99 ->
    /// 0.85, drift_idle 0.
    pub helpless_k: f32,
    /// (abreast_room_k) 1 = foot driven back is packed by the press (press_k `packed`, and so
    /// helpless_k) only by what stands in the way of its step back: ranks behind it, an obstacle, a
    /// body the step closes on. Not by a friend abreast of it in its line (one not both behind its
    /// rear half-depth and within its frontage, the bend_k test of room_behind), and not by the
    /// enemy it is drawing back from: the companies of a line give ground together, and a neighbour
    /// at the shoulder does not crowd a body's files from front to back; only ranks pressing from
    /// behind do (Polybius 18.30.4; Hdt. 7.223; compression_crush.md). Old: any enemy within 0.5 m
    /// of the moved footprint stopped the step, so the man-to-man distance of a bout (under 0.5 m)
    /// held a body in place while it was shoved, and every shove packed it. Traced at Cannae (s1,
    /// cannae_yield_report.md 6): the Gallic companies, 16 m wide, shoulder to shoulder in the
    /// crescent, were booked as packed in 628 ticks before 08:15, so helpless (0.024 morale/min, no
    /// recovery), and routed at 9-13% loss after 15-35 min of contact with no ground given; with it,
    /// 2 ticks. 0 = old.
    pub abreast_room_k: f32,
    /// (exchange_give_k) 1 = the morale cost of ground given face to face (push_ground_k) is paid
    /// only in the measure the body is losing the killing exchange with the enemy driving it back:
    /// x (cas_l - cas_w) / (cas_l + cas_w), clamped to 0..1, from that pair's casualties this tick.
    /// A formed body that gives ground while it kills as many as it loses steps back in order, the
    /// men 'stepped back gradually while still facing the enemy' (Polybius 2.68-9 via Sabin JRS 2000
    /// p. 7); the Helvetii fell back a mile and fought on (Caesar BG 1.25); the Celts and Iberians at
    /// Cannae gave ground before the legions over the whole depth of the pocket and did not break
    /// (Polybius 3.115.6-9; Livy 22.47.5-7). The breaks push_ground_k was sourced on came with
    /// losing the fight: the Spartans at Leuctra lost the king and the front ranks (Xen. Hell.
    /// 6.4.13-14); at Delium the Athenian left was beaten and then panicked at the cavalry (Thuc.
    /// 4.96.3-6). 0 = old (the cost of ground given whatever the exchange).
    pub exchange_give_k: f32,
    /// (helpless_geo_k) 1 = helpless_k's drain falls on the packed men within reach of the enemy's
    /// blows, not on every packed man: du Picq's helpless man is the one 'exposed ... to injury without
    /// being able to return blow for blow' (lines 7340-7343). The share exposed is geometric: on each
    /// face in contact, the files (front, rear) or ranks (flank) that the enemy frontage covers
    /// (min(enemy width, own face) / file_w or / rank_d), to the depth the body fights hand to hand
    /// (its formation's melee_ranks, the engine's own engaged depth: combat.rs engaged = files x
    /// melee_ranks), over all its men (files x ranks). The ranks between the faces are neither
    /// striking nor struck. Hastings seed 1: Fyrd (eastern shires) 5, 7 ranks, held front and rear,
    /// packed 1.0, took the whole m_unanswered from 10:04 and routed at 10:12 with its front still
    /// fighting (circ_hastings_report.md, phase pass). 0 = old (the whole packed share).
    pub helpless_geo_k: f32,
    /// (respite_k) When a face-to-face body counts as relieved. Under contact_rec_k 3 a body "at close"
    /// (in hand contact, in a bout's lull, or with a formed enemy within 2 x bout_step_m) never
    /// recovers the blow terms (losses, being pushed), so a line that stands through bout after bout
    /// gets nothing back in the pauses: the loss drain runs on through every lull (Hastings seed 1,
    /// fyrd W1: -0.47 morale in 51 min of blows and -0.19 more in 21 min of lulls; lulls are 25-40%
    /// of a fyrd body's contact time). Sabin (JRS 90, 2000, pp. 14-16 [V]): the default state of two
    /// lines is the stand-off at the 'safety distance' of a few yards, broken by brief flurries; it
    /// is stepping back to that distance that lets troops "recover their cohesion and fighting
    /// effectiveness" (p. 16), and what made flank and rear attacks deadly was that they took it
    /// away. Goldsworthy (Roman Army at War, via Sabin p. 12) and Appian BC 3.68: the lines drew
    /// apart "to catch their breath"; du Picq (Battle Studies I.3 [V]): "mutual weariness which brings
    /// about, with tacit accord, falling back for a breathing spell on both sides in order again to
    /// take up the battle". So the respite is the body's own, measured by the blows it takes, not by
    /// how far off the enemy stands: the share of a tick in which no melee pair strikes it
    /// (1 - blow_duty: 0 in hand contact, 1 in a bout's lull or at the safety distance, 1 - the
    /// flurries' share `standoff_duty` under safety_k), and none while it is being pushed back. A
    /// fresh enemy body that takes over the same frontage without a pause gives no respite (no tick
    /// free of blows). In the respite share:
    /// 1 = the ordinary recovery (officers, leader, support, formation; m_recover quartered while
    ///     under fire or in contact) offsets the blow terms as it already does the fear terms;
    /// 2 = the blow terms are recovered only by closing the gap to the target at the face-to-face
    ///     rate of the gap-closing law, k = rec_k0 (0.4 + 0.6 officers)(0.5 + quality)(1 + aura)
    ///     (1 + rec_support [support])(1 + fb) x rec_contact (morale_cohesion.md 7 and 9.1, see
    ///     rec_k0): "a lull lets men breathe, not forget"; the fear terms as before.
    /// No new number. respite_report.md. 0 = old (a body at close is pressed whether or not struck).
    pub respite_k: f32,
    /// (win_rec_k) contact_rec_k 3 makes the blow terms (losses, being pushed) unrecoverable for
    /// every body at close; level 2 withheld recovery only from a body getting the worse of it.
    /// 1 = under contact_rec_k 3 the blow terms are unrecoverable only for a body driven back in the
    /// last 3 x bout_lull_s (beaten_t, the push loser); a body at close that is not being driven
    /// back (it drives a retiring enemy, or holds) recovers as out of contact. Sources: contact_rec_k's
    /// own grounds are men 'cut down and driven back face to face' (Sabin JRS 90, 2000, p. 15;
    /// du Picq); the sourced musket-era break points are 25-40% (morale_cohesion.md 2) and units held
    /// or attacked on at 25-65% (params/morale.md 1: Albuera, the 27th at Waterloo; Bunker Hill),
    /// and at Cowpens the British line went on through the militia's fire with about a fifth of its
    /// infantry and 40% of its officers down (Babits, Encyclopedia of the American Revolution,
    /// 'Cowpens'). Traced case: Cowpens s1, 7th Foot coy 1 driving the retiring militia bn 1
    /// 07:03-07:08 recovered nothing and routed at 16-26% loss. No new number. circ_cowpens_report.md,
    /// Deep pass 3. Candidate (micro test crates/sim/tests/win_rec.rs: equal lines locked
    /// 15 min, bodies not driven back lately 0.623 -> 0.668 morale). 0 = old.
    pub win_rec_k: f32,
    /// (lull_hold_k) 1 = foot in a bout's lull (lull_left > 0) that is not in hand contact stands where
    /// its step back left it, facing the enemy, until the lull ends: it does not march or charge
    /// straight back in. Sabin (JRS 90, 2000, p. 14 [V]): the loser of a flurry steps back "to
    /// re-impose the 'safety distance' while brandishing their weapons to deter immediate enemy
    /// pursuit", and the stand-off at that distance is the default state (pp. 14-16). Without it the
    /// attacker is 'Charging' again inside its own lull (Hastings s1, Breton infantry 2: back 2-3 m,
    /// then forward), so the lines stand 1.5-2.5 m apart through a lull, not bout_step_m. 0 = old.
    pub lull_hold_k: f32,
    /// (engage_k) 1 = a lasting per-pair engagement (World::engagements, keyed by the two bodies'
    /// ids, many to many) with two states. Clash: melee_pair runs as before. Standoff: the two
    /// lines stand at the safety distance (up to 2 x bout_step_m apart, held there as contacts so
    /// neither marches or charges), no blows, no push, and the pair does not count against the
    /// morale `quiet` test (a body whose contacts are all at standoff and that is not under fire
    /// recovers as a quiet one; Sabin JRS 90, 2000, p. 16 [V]: recovery happens at the safety
    /// distance). A pair is created in Clash on first hand contact and dropped once the bodies
    /// are no longer in contact (or either flees, or either is ordered off at standoff). Clash ->
    /// Standoff: a bout lost face to face (the loser steps back bout_step_m) or mutual exhaustion
    /// (both step back bout_step_m / 2). Standoff -> Clash: a surge, hazard per minute
    /// 60/bout_lull_s x max over the two sides of (1 - front fatigue) x (1 with an attack order,
    /// 0.5 without); the surging side closes the gap. Replaces the per-body lull_left gate (a body
    /// resting from one fight can be struck by another). bout_lull_s and the 0.5 are PROVISIONAL
    /// (melee_bouts_lulls.md: no lull length found). 2 = diagnostic: as 1, but standoff is not
    /// quiet for morale. 0 = off (the per-body lull, bit-identical).
    pub engage_k: f32,
    /// (retire_face_k) 1 = a formed foot body falling back under orders (mode withdraw) while an
    /// enemy's points still hold it (pedem, set by combat.rs pedem_referre when a hedge or bayonets
    /// hold it off) steps back facing that enemy at its walk (ut.walk x formation speed x (1 -
    /// fatigue/2), pedem_referre's step) instead of facing about in contact, and faces about only
    /// when that enemy is beyond its charge distance (inf_charge_dist) or no longer an intact hedge.
    /// Morgan to Greene (JAR 2025 [S]): the militia 'kept up a Fire by Regiments retreating';
    /// Livy 8.8.9 'pedem referentes'. Default 1 with nobay_k 2 (pod A/B 24 seeds -2.2, threshold
    /// 16: Cowpens 73.2 -> 71.3, all else identical; inv 0; Cowpens audit face3 2.04 -> 1.19, holes
    /// 0.54 -> 0.39; circ_cowpens_report.md). 0 = old.
    pub retire_face_k: f32,
    /// (pedem_oblique_k) 1 = a body falling back under orders (mode withdraw) and stepping back from
    /// the points (pedem_referre) whose way straight back is shut by a formed friend steps back by the
    /// 45 deg oblique step toward the side of its retirement point, still facing the enemy, and so
    /// works along the friend's front to its end (the drill's oblique, line_dressing.md, as
    /// line_room_k 2). Cowpens: the militia retired around the American left (Wikipedia after Babits
    /// [S]; conduct/cowpens.md 4.3) instead of standing pinned before Howard's line. 0 = old.
    pub pedem_oblique_k: f32,
    /// (retire_round_k) 1 = a formed body falling back under orders (mode withdraw) whose way to its
    /// retirement point is crossed by a formed friendly line with no interval as wide as its own front
    /// goes round the end of that line, not through it: two waypoints beside the line's end, one
    /// before its front and one past its rear, each the body's own extent plus the 3 m dressing
    /// tolerance (line_dressing.md) clear of it, on the end that makes the shorter way to the point.
    /// The line is the friend across the way (friend_across_way) and every formed friend standing
    /// closer to it, or to another of the line, than the retiring body's front. Drill: a first line
    /// passes the second only through openings the second makes for it -- its platoons double their
    /// sections, or 'cause four files ... to fall back', and the first passes by platoons in file
    /// (Reglement 1791, Ecole de bataillon V art. 583-594, Evolutions de ligne art. 548-554 [V];
    /// Dundas 1788, Principles, 'Passage of lines', p. 134 [V]); with no openings made the line is
    /// an obstacle to go round. Cowpens: the militia 'retired around the American left' behind
    /// Howard's Continentals and re-formed behind the hill (Morgan to Greene; Babits 1998 via
    /// conduct/cowpens.md 4.3 [S]), not through Howard's 17 m interval. 0 = old.
    pub retire_round_k: f32,
    /// (impact_rel_k) 1 = a charge's impact is driven by the closing speed, the attacker's velocity
    /// less the target's along the line between them, not by the attacker's ground speed: the
    /// momentum exchanged in a collision is set by the relative velocity (elementary mechanics), so a
    /// body that comes up at 1.7 m/s on a foe stepping back facing at 1 m/s strikes at 0.7 m/s. The
    /// foot's recoil (files x 0.005, a charge into a standing line) is scaled by the same share of its
    /// speed that closes. 0 = old: every re-closing on a foe stepping back after a bout was a fresh
    /// crash at the attacker's own speed (Cowpens s1: the 7th Foot's company 'crashes into' a
    /// retiring militia battalion 25 times in 4 min, 07:04-07:07, each impact costing both sides men
    /// and the attacker a shock; 38-120 impacts a run against ~11 British foot bodies).
    pub impact_rel_k: f32,
    /// (recharge_k) 1 = foot that has struck an enemy body in a charge (impact) does not charge that
    /// body again at the run within a bout's lull (bout_lull_s): it follows it up at its marching
    /// pace and closes at the walk. Each pair that fought hand to hand continues its exchange
    /// until it opens more than 5 m of ground or breaks, even in a lull or after the timer expires.
    /// 1 (default) counts from impact. 2 counts from the last hand
    /// contact of that rush (Sabin, JRS 90, 2000, pp. 14-16). Held pending the lap_open audit
    /// (cynoscephalae_recharge_report.md). Cynoscephalae s4: Legio II triarii 9 struck Right phalanx 4 at
    /// t=1012, still fought it at 1152 and broke it "before contact" at 1154 when the gap opened.
    /// A charge is one rush (du Picq: its effect is moral, at the moment
    /// of the onset); a body giving ground before it is followed, not charged anew each time it steps
    /// back. 0 = old: re-closing on a foe stepping back after a bout was a fresh charge at the run
    /// (Cowpens s1, the 7th Foot's company: 25 impacts on a retiring militia battalion in 4 min).
    pub recharge_k: f32,
    /// (redress_fire_k) 1 = a halted formed body out of hand contact re-dresses its files (cohesion
    /// regen, morale.rs) under fire as well as in quiet: filling vacancies and dressing the ranks and
    /// files was the sergeants' work in action (Spring, With Zeal and with Bayonets Only, via
    /// warhistory.org 2021 [S]; Asclepiodotus xii.11 [V]). Same rate; only a melee stops it. 0 = old
    /// (only with no incoming fire: a line disordered by its own fugitives passing through stayed at
    /// that order for the rest of a firefight and broke at low loss, Cowpens).
    pub redress_fire_k: f32,
    /// (bend_k) 1 = a body losing the shove whose step back is blocked by a formed friend abreast
    /// (beside it, not behind) gives ground along that friend's side, the line bending at the
    /// junction (combat.rs bend_step; never onto a friend's ground), and only a friend behind it pins
    /// it (room_behind: the friend's centre more than half this body's depth behind, within its
    /// frontage, its front toward the enemy; this replaced the earlier pin_behind_k, deleted 2026-12-09). Plut. Aem. 20.4, Livy 44.41.6-7 (parts of a line pushed
    /// back while others press on); Polybius 18.30.4 and Hdt. 7.223 for the pin from behind.
    /// Leuctra: the Spartiates' step back was blocked by the morae beside them 1,190-2,597 times a
    /// run (circ_leuctra_report.md 6). Default 1 with press_wall_k, which removes the Zama seed 1
    /// overlap that blocked it (a loose body marching onto friends in melee): pod A/B 24 seeds -8.4
    /// (threshold 16; Cannae +1.4, Cynoscephalae -2.9); inv 0 on 15 x 1-4; audit (Leuctra, Zama,
    /// Cynoscephalae, Pydna, seeds 1-4) holes 1.47 -> 1.37, idle_off 0.96 -> 0.84, drift_idle 0,
    /// face3 5.41 -> 5.61. 0 = old.
    pub bend_k: f32,
    /// (press_wall_k) 1 = a loose body of men or horse marching (not fleeing) may not pass through
    /// the ranks of a formed friend locked in hand contact (melee or a bout's lull): its files are
    /// closed up on the enemy and have no lanes (movement.rs clear_step_nb). A passage of lines goes
    /// through the intervals before the lines close or in a relief (Polybius 15.9.9, 15.13.1; Livy
    /// 8.8.5-9); phys.rs `transit` already lets a loose body cross a line only on the march, not
    /// stand on it. Root of the Zama seed 1 friend overlap (Numidians 10 marched onto Hastati W 2
    /// and W 4 in melee at t 4074-4080, then stopped to fight on their ground). 0 = old. Default 1 with
    /// bend_k (alone it exposes a give_way/bout overlap in Pydna seed 1, principes 5 / 6, root not
    /// found; the pair is inv-clean on 15 battles x seeds 1-4).
    pub press_wall_k: f32,
    /// (loose_gw_k) 1 = a loose body stepping out of a crowd of friends (phys.rs uncrowd) may not
    /// step onto the ranks of a formed friend it does not already stand among, unless its men find room
    /// there (loose_room, ground_pair's allowance) (movement.rs clear_step_giveway, the
    /// clear_step path with every formed friend solid, as press_wall_k makes a friend in the press).
    /// 0 = old: its room was counted, so a step that freed more ground than it took could carry it
    /// 15-21 m onto a fresh friend (Zama seed 2, Masinissa's Numidians onto Hastati W 10).
    /// Adopted (default 1): pod A/B 24 seeds -0.7 (threshold 16; Pharsalus -0.6, the rest within
    /// 0.1); inv 0 on 15 x seeds 1-4.
    pub loose_gw_k: f32,
    /// (lattice_k) the cell lattice (docs/design/lattice.md). 1 = phase 1: every body is a lattice of
    /// cells (drill sub-units) held to their slots in the body's frame by bonds, kept apart from other
    /// bodies' cells by contact (lines touch but never cross) and off impassable ground; the viewer
    /// draws the men placed by the cells. The engine reads nothing back, so a run is identical with it
    /// on or off. 0 = no lattice (no cost).
    /// 3 (default) = the cells are the body (lattice.md 5a): a formed body moves by its cells, its box
    /// is their fit; loose men stand on their own ground among formed friends' cells; friends' and
    /// enemies' cells are held apart (15 x 24 gate, inv 0, realism audit: lattice.md 6).
    /// 4 also applies contact to the cells within a formed body after the
    /// bonds settle. Does not treat a loose screen or hollow square as a block.
    pub lattice_k: f32,
    /// Pass motion limits from blocked files back to the following ranks
    /// before measuring the achieved advance. Level 2 (default) also
    /// constrains the signed separation of neighbours when dressing in
    /// place. Level 1 only shares the step. Level 0 lets each cell
    /// advance separately, retained for paired comparisons.
    pub march_spacing_k: f32,
    /// (lat_lean_k, lattice_k 3) phase 3, the lean in the push contest by the cells (lattice.md 2.6):
    /// a formed foot friend on the attack whose cells stand within one rank interval of a fighting
    /// body's rear cells, facing the enemy, adds its ranks x cohesion x the share of the rear it
    /// covers to the body's weight in the depth law (lattice.rs lat_lean_ranks; Fruin, the pushes
    /// add down the file; Polybius 18.30.4; Livy 22.47.4), in place of combat.rs press_friend's box
    /// probe. 0 = old.
    pub lat_lean_k: f32,
    /// (lat_mixed_k, lattice_k 3) 1 = a formed body whose cells are its body and a formed friend whose
    /// are not (a square, `lat_mixed`) are judged by cells in the march step (clear_step: the body's
    /// cells moved by the step against the friend's cells, as inv and resolve_friend_overlaps judge
    /// the pair) and in a change of footprint (reshape_to, footprint_room: the new box against the
    /// friend's cells). 0 = old: boxes (a body's cells can stand metres off its box).
    pub lat_mixed_k: f32,
    /// (near_level_k) 1 = the `enemy_level` script condition counts an enemy body only when it
    /// stands level with or past the front of the command's body it is near (Polybius 3.115.8 [V]:
    /// the Libyans wheeled when the Romans 'had the Libyans on both flanks'); 0 = old: any bearing,
    /// as `enemy_near` (Cannae s1: the wheel fired at 07:14 with the legions 73-115 m ahead of the
    /// Libyan front, QUEUE 18).
    pub near_level_k: f32,
    /// (strike_room_k) 1 = the men of a body who can strike along a metre of contact are limited by
    /// the room their weapon needs (UnitTypeDef::strike_w), not only by the file width: striking files
    /// = width / max(file_w, strike_w) (engaged_men, the overlap's wrap). Polybius 18.30.6-8, 3.114.2-3
    /// [V]. Cannae s1 07:10-07:20: Gauls in deep_mass struck 2.5 men a metre (0.8 m file) against the
    /// hastati's 1.1 (1.8 m), and the hastati took ~5x the casualties they gave (BATTLE_TODO Cannae).
    /// 0 = old: file width only.
    /// 2 = also the packing half: a sword body is drawn up at its weapon's room, its formation's file
    /// = max(file_w, strike_w) (Registry::pack_strike_room), so it keeps its strikers by a wider front
    /// (Polybius 18.30.8 [V] 'at least three feet from the man next him ... if they are to be of proper
    /// use'); spawn_fit_k deepens it where its neighbours stand closer than that front.
    /// 3 = also only the front rank of such a body strikes (melee_ranks 1 in its copy of the
    /// formation): 'the rear ranks can be of no help to the front rank ... in the use of the sword'
    /// (Polybius 18.30.10 [V]). Spears and pikes keep theirs (18.29.2-30.2: five pikes reach past the
    /// front rank). Scoped by weapon in the data: only types with `strike_w` (the sword armies:
    /// roman_legionary, gallic_warrior, iberian_scutarius, libyan_heavy) are affected. Level 1 is the candidate
    /// (micro test crates/sim/tests/strike_room.rs: hastati losses to Gauls in a 0.8 m
    /// deep mass x0.73 over 5 min; army_break_report.md, Build-it-right pass 4). Levels 2-3 stay off. Held: see army_break_report.md, Build-it-right pass 5.
    /// On (level 1) since the crescent-yield trace (docs/research/audit/cannae_yield_report.md): at 0 the
    /// Gauls' push counted every 0.8 m file of their mass (41.7 pushing men on 17 m against the hastati's
    /// 18.5), so the 64 ranks of hastati and principes (lat_lean_k) lost the shove 51 to 59 and the
    /// crescent never gave a metre (Cannae s1: zero contests lost by the crescent 07:00-08:15; its front
    /// moved 40 m toward the Romans). Polybius 3.115.5-7 [V]. Micro test tests/crescent_yield.rs.
    pub strike_room_k: f32,
    /// (pack_push_k) 1 = packing (press_k) takes a foot body's arm room, its blows, but not its weight
    /// in the shove: `melee_power`'s push leaves out the crowd factor (1 - packed). The half (b) of
    /// the deleted support_push_k, without its box-probe support ranks (lat_lean_k). Fruin 1993: the
    /// pushes of men packed in a crowd add down the file (compression_crush.md 4); Polybius 3.115.5
    /// [V]: the Celts gave way 'overpowered by the weight of the heavy-armed lines' that were crowded
    /// up behind (3.115.7). Traced case (cannae_exchange_report.md): Cannae s1, Hastati C 6 met the
    /// crescent at 46 against 60 (17 m of front); packed by the principes standing behind it, its push
    /// fell with 1 - packed to 2 in 7 minutes, so it gave ever more ground into its own supports, was
    /// packed to 1 and lost its blows and 96 men (half of them crushed) for 2 of the enemy's.
    /// 0 = old: push x (1 - packed).
    pub pack_push_k: f32,
    /// (sf_locked_k) 1 = under second_front_k a segment locked in hand contact to its front does not
    /// wheel to a flank: only the uncommitted part of the line turns, from each end up to the first
    /// engaged segment (Caesar BG 1.25, the third line faced about while the first two fought on;
    /// Polybius 18.30.4, the files behind 'render it impossible for the front ranks to face about';
    /// Thuc. 5.71-72, Mantinea; params/second_front.md: no source gives a time or an order cost for
    /// an engaged line re-facing, so it is not done, not done at a provisional cost). Traced: Leuctra
    /// s1, the Spartiates' engaged files re-faced to the column's flank stroke (losses 0.45 -> 0.16
    /// of the expected); Pharsalus s1, Pompey's engaged left re-faced to Caesar's fourth line, which
    /// then never struck its rear (Caesar BC 3.93-94). 0 = old (engaged segments turn at
    /// second_front_cost).
    pub sf_locked_k: f32,
    /// (lap_wheel_k) 1 = the overhang of a wider line that wraps an enemy flank (combat.rs
    /// `overhang_wrap`) is carried by its files: the cells of each overhanging wing wheel forward
    /// about the enemy's front corner (the hinge) and stand along that flank, facing it, as far as
    /// the wrap has gone (its angle the wrap's progress x 90 deg, `overhang_wrap`'s own build-up),
    /// instead of the wing only bending straight forward past the flank (`seg` curl) while the flank
    /// blows were dealt by files that never stood there. And a wing wraps only where the ground
    /// beside the flank is passable: cliffs or the sea held against a block's flank leave no room to
    /// wheel into, so the fight there stays frontal. Sources: Thuc. 5.71.1 (each army's right
    /// 'overlapping' the other's left); Xen. Hell. 4.2.20 (the Lacedaemonians, outflanking the
    /// Athenians, wheeled and struck their unshielded side) [from memory]; Asclepiodotus Tact. 10
    /// and Arrian Tact. 21-24 (the wheel, epistrophe, of a block about its end file, the outer
    /// files moving forward round it) [from memory]; Hdt. 7.175-176 and 7.223 (the Greeks chose the
    /// narrows so that numbers could not envelop them; out in the wider part they could be).
    /// Foot only: a horse line's overlap is cav_overlap_k's (Warnery 1798; tests/horse_return.rs
    /// failed with both). Traced: tests/lap_overlap.rs (lap_open: lap 0 of 76 side-minutes engaged at 0; lap_narrows:
    /// flank blows dealt through the cliffs at 0). lap_overlap_report.md. Default 0: at 1 the 15 x 2
    /// smoke is inv 0 (mean 69.8 -> 71.5), but tests/second_front.rs fails (the frontal mass now laps
    /// the legion and breaks it at 804 s with or without second_front_k). 0 = old.
    pub lap_wheel_k: f32,
    /// (rear_hold_k) 1 = depth's staying power as behaviour: a body whose front band's morale is
    /// below the rout threshold does not break while its rear band holds (rear morale above the
    /// threshold, the rear not melted away, cohesion >= 0.1); the front fights on until the rear
    /// goes by the rear-first dissolution. Goldsworthy (War in History 4, 1997): unless the rear
    /// ranks turned, the front could not escape; du Picq: flight begins in the rear; Polybius
    /// 18.30.4. No new constants. Depth acts through the size of the rear band (a deep body's rear
    /// takes longer to dissolve), not through the shove: the sourced crowd forces cap the shove
    /// near 4 kN a file and make a file deeper than ~6 immovable by weight (params/
    /// depth_staying_power.md). 0 = old: the body breaks when its front band does.
    pub rear_hold_k: f32,
    /// (reserve_foe_k) 1 = a body is engaged (`engaged_t`: the army rule's committed line, its
    /// command's `cmd_in`) by the enemy's action only: men trampled by a rampaging beast of their own
    /// side do not commit it (rampage_phase `cas_friend_tick`). A reserve is the troops not yet used
    /// against the enemy (Clausewitz IV.4); at Zama the army of Italy 'remained in its original
    /// position' (Polybius 15.12.7 [V]) while the elephants stampeded back on their own side
    /// (15.12.2-4), and it stood as Hannibal's reserve until the hastati reached it (15.13.9-15.14.5).
    /// Zama s1, defaults: 15 veterans lost under their own elephants 07:12-07:22 committed the whole
    /// third line, the army rule's reserve went to 0 (thr 1.105 -> 0.406 at 07:20) and the army broke
    /// at 09:05 with the beaten first two lines, before the veterans' fight. Traced again on the
    /// news defaults (Zama s1): thr 0.405 from 07:20 at 0; at 1 the veterans stay the reserve and thr
    /// is 0.70 at 07:30-08:00. Adopted (default 1, army_break_report.md, Build-it-right pass 4).
    /// 0 = old: any casualty.
    pub reserve_foe_k: f32,
    /// (last_line_k) the army holds while a fresh reserve stands. Clausewitz, On War IV.9 (Graham,
    /// "The Battle: its decision"): "the final decision is ruled mostly by the relative number of the
    /// fresh reserves remaining at the last"; "From the moment that his reserves begin to become
    /// weaker than his enemy's, the decision may be regarded as settled"; the "burnt-out battalions"
    /// must not be put on a level with fresh ones. A fresh reserve is a body not yet used up: formed
    /// (steady or shaken), with under last_line_fresh of its men gone (a convention, tested at 5% and
    /// 15%: army_break_report.md), close-order foot or horse, not threatened in flank or rear, not in
    /// hand contact, and at hand: an enemy within its walk over the break's 180 s persistence plus a
    /// 50 m charge. Value-weighted as the army rule's count (quality^1.5). 1 = while the chief stands
    /// (alive, not fled, not believed dead) and the side's fresh reserve is at least the enemy's and
    /// at least a quarter of its committed line (c0: a line, not a few stray bodies), the army
    /// rule's break does not build. Zama s1: the army broke at 09:05 (bad_frac .40, thr .403) while
    /// the veterans of Italy (lost 0-13 men) stood before the Roman principes and triarii; Polybius
    /// 15.13.9-15.14.6 has them hold and fight a long, even fight with Scipio's re-formed line.
    /// The at-hand test: Cynoscephalae s1, an earlier form counting any fresh formed body kept
    /// Philip's beaten army in the field on the head of Nicanor's column (mac_left_a), 'formed and
    /// looking on' (Livy 33.9.4 'media acies ... spectatrix'; Polybius 18.25.3), never engaged and
    /// out of reach (army_break_report.md, Build-it-right pass). 0 = old.
    pub last_line_k: f32,
    /// (chief_wing_k) 1 = under army_rule, while the commander-in-chief stands (alive, not fled, not
    /// believed dead) and the division under his own hand (his command and its leaderless
    /// sub-commands) is committed and its own lost-or-fleeing share is below the army threshold, the
    /// army rule's break does not build: the general retreat is the chief's word, judged from what
    /// is round him. Polybius 18.26: Philip, judging from his own wing, thought the victory complete
    /// and gave up only when he saw his own men throw down their arms and the enemy on their rear;
    /// William of Poitiers (Gesta Guillelmi II): the English fled only when the king and his
    /// brothers were dead. Hastings s1 with disorder_k: the army broke at 12:34 (46%) with Harold's
    /// housecarls 147/1059 lost, five hours before his death (cannae_exchange_report.md 23). No
    /// new constant. 0 = old.
    pub chief_wing_k: f32,
    /// (last_line_k) the share of its men a body may have lost and still count as fresh (0.10).
    pub last_line_fresh: f32,
    /// (klisis_k) 1 = a formed foot body deeper than its front, out of contact, wanting a facing
    /// more than half a right angle and at most the about-face's 1.9 rad off its own, faces to the
    /// flank man by man where it stands, 'by spear' or 'by shield' (Asclepiodotus 10.2 klisis [V]:
    /// 'the movement of the individual men'): its files become its ranks on the same ground, so,
    /// as the about-face (front_k), it needs no room; the formation's own spacing is re-taken by
    /// the usual re-dress (reshape_to). The Libyans at Cannae 'faced to the right' from their deep
    /// blocks (Polybius 3.115.9-10). 0 = old: such a body wheels about its centre, which the line's
    /// room (friend_turn_clear) refuses within a block of bodies standing close.
    /// 2 transposes complete rectangular grids on a successful turn in
    /// place, preserving the ground the files already occupy.
    pub klisis_k: f32,
    /// (sq_rect_k, lattice_k 3) 1 = a square's cells stand round the perimeter of its box as it is
    /// (width x depth), not of a square of side = width: a body changing into square keeps a long
    /// rectangular box for minutes and its cells stood far outside it. 0 = old. Default 1
    /// (2026-12-09): micro test sq_rect.rs (87 x 10 m box: cells 0.0 m outside vs 36.5 m at 0); 15 x 2
    /// seeds 78.85 -> 78.45 (Austerlitz -3.4, Waterloo -2.7, the only battles with squares); inv 0
    /// (switch_debug_movement_report.md).
    pub sq_rect_k: f32,
    /// (relief_pass_k) 1 = in a relief by passage of lines the relieving body R is not counted as an
    /// obstacle in the relieved body F's way back (F is already not counted in R's way forward): the
    /// two bodies exchanging places are the passage (Livy 8.8.9-10; Polybius 18.30.6-8). 0 = old (R
    /// standing at F's back, as the commander's relief requires, blocked the relief it was sent to make).
    /// Default 1 (C6, 2026-12-09): a bug fix, R was counted in its own relief's way; 15 x 2 identical on every
    /// battle (no relief decision turned on it at seeds 1-2).
    pub relief_pass_k: f32,
    /// (offmap_pool_k) 1 = fugitives who run off the map can be caught by a local pursuit.
    /// A body following them (flee_off_pursuit) pursues only reachable fugitives
    /// near the same exit, accounting for their head start, at its own pursuit rate
    /// until its pursuit ends (its limit, or dark for the pursuit of a beaten army), each fugitive
    /// body's share caught at the sustained paces over the ground (movement.rs offmap_pursuit).
    /// The beaten army's dead fell in the flight (Krentz, GRBS 26, 1985, p. 18-20: losers 10-20%,
    /// light where pursuit was prevented; Polybius 3.116.5, the Numidians riding down the fugitives;
    /// Caesar BC 3.95-98, the pursuit to the camp and the hills; Arrian 3.15, Alexander's pursuit
    /// to the Lycus till dark; Thucydides 4.96.8, night ends the killing). 0 = old (each pursuer
    /// kills only the body it followed, at the moment it leaves, and the rest of the stream escapes).
    /// Default 1 (pursuit_report.md).
    pub offmap_pool_k: f32,
    /// Share of the contact time spent in flurries by two formed foot bodies at the safety
    /// distance: victor dead over the battle / the engine's continuous hand-to-hand dead over the
    /// same time. Krentz (GRBS 26, 1985, p. 18 [V]) victors average ~5% dead; Sabin p. 4 [V],
    /// Vegetius 3.9: battles of 2-3 hours; the engine's legion-on-legion rate at melee_mult 6 is
    /// 0.0041 dead per engaged man-minute (melee_pursuit_f1_report.md), two fighting ranks of a
    /// 6-8 deep body, i.e. 0.0010-0.0014 of the body per minute, 12-16% over 120 min ->
    /// 5 / 14 = 0.35.
    pub safety_duty: f32,
    /// (army_rule) window, s, within which a body counts as committed: morale_cohesion.md 8 "within
    /// an hour".
    pub army_window_s: f32,
    /// (news_vis) 1 = the news of a disaster (news_shock) reaches a body by what it can see: full
    /// within min(sight radius, fog/light visibility range) of where it happened, r/d beyond, when
    /// the place is in its line of sight (terrain.los, env.vis_range: the same tests perception
    /// uses); a body that cannot see it hears it by word, at the era's courier speed (d / courier
    /// s later; morale_cohesion.md 8: 5-10 min for information to propagate). 0 = fixed radius,
    /// instantaneous (old).
    pub news_vis: f32,
    /// (victor_holds) 1 = no army break is tested for a side once every enemy army has broken: an
    /// army breaks before an enemy that still stands, and the side whose enemy is in flight holds
    /// the field (Clausewitz, On War IV.4: the battle is decided by one side's retreat; the victor
    /// remains master of the field). Its bodies may still rout one by one. 0 = old.
    pub victor_holds: f32,
    /// (retreat_off_k) 1 = a body of a broken army marching off under the general retreat that
    /// reaches the map edge has left the field in order (counted as gone, its men not lost), as a
    /// Leave order does. A beaten army withdraws from the field (Clausewitz, On War IV.10-11, the
    /// retreat after a lost battle); at the edge of the map it is off the field, not halted against
    /// it. 0 = old (it stands at the edge in its marching order until the end). Adopted (default 1):
    /// adoption_sweep_report.md 7.
    pub retreat_off_k: f32,
    /// (fire_cover; needs fire_geo) Overhead shield cover: the ranks behind the front raise their
    /// shields against missiles plunging into the block (Plutarch, Antony 45: "the surest protection
    /// against arrows"; Dio 49.30; Strategikon XII.B.16 phoulkon). The share of the beaten-zone (rear
    /// rank) hits a shield intercepts is a formula of the shield's size and shape (unit data
    /// `protection.shield_w/_h/_shape`), the file and rank interval, the descent angle, and the body's
    /// motion (halted: shields up; walking: drill x (1 - v / run); running, charging, in melee or
    /// fleeing: shields not raised). Rear-rank hits a raised shield misses strike from above and get
    /// no frontal-shield credit (the shield is in one place at a time). sim::firegeo::shield_cover. 0 = old.
    pub fire_cover: f32,
    /// (fire_canopy; needs fire_geo) Pike canopy: the ranks behind those whose pikes project beyond the
    /// front hold them raised and "ward off by their density" missiles passing over the front ranks
    /// (Polybius 18.30.3). Deflected share of rear-rank hits = 1 - exp(-n), n = pikes crossed by the
    /// missile (Beer-Lambert among the raised shafts: shaft + arrow diameter x path among the pikes /
    /// area per file). sim::firegeo::pike_canopy. Missiles only. 0 = old.
    pub fire_canopy: f32,
    /// (fire_sil; needs fire_geo) Silhouette fill: a horse and rider fill ~0.54 of their 1 x 2.5 m
    /// bounding box seen from the front, a standing man ~0.71 of his 0.45 x 1.7 m box; the horse's
    /// width across the ray is scaled by 0.54 / 0.71 (the man's box is the p_hit reference).
    /// sim::firegeo::HORSE_FILL. 0 = old.
    pub fire_sil: f32,

    // ---- combat realism (cmb_*): all default 0 = old behaviour
    /// (cav_strike) 1 = horses that refuse to crash into a steady hedge still carry their riders
    /// up to it: the riders strike over the shields with lance, sword and thrown spear and are
    /// struck back for the 30-90 s the squadron swirls at the hedge (cavalry_charges.md 6: a
    /// melee phase of 30-90 s [E], the range `mill_left` is drawn from), then wheel off. The
    /// exchange is the ordinary melee rate (melee_power x casualty_mult, both ways, over the
    /// overlap of the two fronts) for that time; no impact, no push, no break-before. Hastings:
    /// the horse "came up and fought with swords ... for some time with the utmost violence"
    /// (William of Poitiers, Gesta Guillelmi II.17 [V]); "they shoot, strike, pierce" (II.21-22
    /// [V]); the Bayeux Tapestry shows mounted knights at the shield wall with couched and thrown
    /// spears and swords. Replaces the casualty part of refuse_cost (the same men lost on the
    /// points, counted once). 0 = old: a refusal costs no blows on either side.
    pub cav_strike: f32,
    /// (resupply) 1 = missile men with a supply point (scenario unit field `supply`: the baggage,
    /// the arms cart, the camel train) who have shot their quivers empty under an order to shoot
    /// walk (ride) back to it, take up one fresh load (handle_s, default 60 s [D]) and come on
    /// again, while it holds loads. The quiver is what a man carries (a sheaf of 24 arrows: the
    /// English war sheaf, conduct/agincourt.md 5.2 [L]); the rest of the day's arrows were in the
    /// carts. Sources: the Bayeux Tapestry shows the arms cart hauled to the field, and archers
    /// with full quivers in its lower border in the last phase of Hastings; William of Poitiers
    /// has the Normans shoot in the opening and again at the end ("they shoot, strike, pierce",
    /// Gesta II.21-22 [V]); Wace, Roman de Rou, has the arrows shot high late in the day [S]; the
    /// Parthian camels "laden with arrows" from which the horse archers "took a fresh supply"
    /// (Plutarch, Crassus 25.1). The fire rate over the day becomes the quiver over the cycle
    /// (shooting + the walk back and forth + handling), not a magazine shot off at 6/min.
    /// 0 = old (a body with empty quivers never refills).
    pub resupply: f32,
    /// (rally_recharge) 1 = horse that rallies after routing does not take up again, on its own, the
    /// attack order it broke under: it re-forms and holds where it rallied until a fresh order is
    /// given to its command (one issued after its rout). A broken charge is renewed only by a new
    /// order to re-formed squadrons (a unit is disordered 5-20 min even when not broken, its blown
    /// horses need 30-60 min at the walk before they can charge again: cavalry_charges.md 5-6 [E/K]).
    /// Agincourt: the mounted wings, their horses wounded by the arrows, "galloped on the van
    /// division and threw it into the utmost confusion" and did not come back (Monstrelet I.147
    /// [V]); the rearguard's last charge was a new order by Marle and Fauquembergues (ibid.).
    /// 0 = old (a rallied body rejoins its command's standing order, a charge included).
    pub rally_recharge: f32,
    /// (eleph_flank) 1 = elephants take no flank/rear-threat drain. The term is the dread of a file
    /// of men whose unshielded side or back is turned (flank_attack_break.md); an elephant line is
    /// a few beasts that turn where they stand, and the body's `men` are its crews (3 a beast), so
    /// any enemy company beside a 240 m line of 8 beasts weighs as 40x its strength and drains
    /// m_rear at full weight. What broke elephants in the sources is wounds, missiles and noise:
    /// the trumpets and horns at Zama (Polybius 15.12.2), the wounded beasts at the Hydaspes
    /// (Arrian 5.17.3-6) -- the loss, fire and shock terms, kept. At Cynoscephalae their charge
    /// alone broke the Macedonian left (Polybius 18.25.7; Livy 33.9.3-5). 0 = old.
    pub eleph_flank: f32,
    /// (relief_line_k) 1 = the commander's relief (line_room_k >= 2) is made only by a body of a
    /// line drawn up behind F's (`deployed_ahead`), as the relief by line already requires: the
    /// next line comes up through the intervals (Livy 8.8.9-11; Caesar BC 3.94, the third line
    /// "in place of the exhausted"). Without it a neighbour of F's own line, standing a few paces
    /// back in the dressing and held up against F's corner, "relieved" it: F was sent back 7 m,
    /// faced about, rejoined its attack order at once and stood with its back to the enemy at 9 m
    /// (Pharsalus seed 1, IX/VIII 1st line 3 relieved by 1st line 4 at 07:12; rear-threat drain
    /// 0.18/min, rout at 07:23 with 1 man lost). 0 = old.
    /// >= 2 also (not adopted: neutral on score, -0.9 at 4 seeds, and the passages add friendly
    /// overlaps in the realism audit) lets the line of a sibling command (same parent) relieve, brought
    /// up first to F's back and passing without waiting for a lull of the fight. Default 1 (adopted:
    /// adoption_sweep_report.md 7).
    pub relief_line_k: f32,
    /// (falter_once_k) 1 = a charge that falters short of an enemy (the men halt and open fire,
    /// du Picq) costs its 0.05 of morale once per face-off: a re-tried charge that falters again at
    /// the same body within 30 min (the refuse memory's window, charge_fails) pays nothing more.
    /// The old rule charged every re-roll; three falters in a minute at Pharsalus (seed 1, Centre
    /// 1st line 7, 07:07-07:08) cost 0.15, which the old flat recovery restored at once and the
    /// gap-closing recovery (mor_relax, x0.3 face to face) does not. 0 = old. Adopted (default 1):
    /// adoption_sweep_report.md 7.
    pub falter_once_k: f32,
    /// (unwilling_k) 1 = men who do not want the fight do not press an attack home. A body's will
    /// to close is w = 1 + unwilling_k * min(motivation, 0), clamped to [0, 1], against an enemy
    /// that stands Steady (1 against one already shaken: they join in once their side prevails,
    /// Hdt. 7.233): the share 1 - w of it is absent. In the charge test (resolve_charges) the absent share falters short (foot,
    /// p_falter' = 1 - (1 - p_falter) * w, and p_break' = p_break * w: an enemy is not broken by
    /// a charge that is not pressed) or turns its horses (horse, p_ref' = 1 - (1 - p_ref) * w); and
    /// a body (w < 1) that has halted short of an enemy does not take the charge up again at it
    /// while that enemy stands Steady, for the face-off (falter_once_k's 30 min).
    /// Sources: Hdt. 9.67 (the Greeks on the king's side at Plataea "fought badly on purpose ...
    /// fought no fight to the end nor achieved any feat of arms"), Hdt. 8.85.1 (Ionians at
    /// Salamis), Hdt. 7.223.3 (Persian companies driven on with whips), Hdt. 7.233.1 (the Thebans
    /// fought "under compulsion" and went over when the king's side prevailed), Xen. Hell. 6.4.15
    /// and Paus. 9.13.9 (allies "without heart for fighting"); du Picq, Battle Studies (the effect of
    /// a charge is moral). Willing bodies (motivation >= 0) are unchanged. 0 = old. Default 1
    /// (adopted: docs/research/audit/unwilling_report.md).
    pub unwilling_k: f32,
    /// (unwilling_stick_k) 1 = a body without the will to close (unwilling_k: will_to_close < 1
    /// against a steady enemy) under an attack order on a named enemy takes up no other enemy on its
    /// way unless that enemy is upon it (in hand contact or charging it): men who do not want the
    /// fight go where they are sent and no further (Hdt. 9.67; Xen. Hell. 6.4.15; Paus. 9.13.9).
    /// 0 = old: it attacks whatever enemy comes within its engagement reach (Leuctra: the allies
    /// sent against the refused Boeotian wing turned onto the Theban column's flank).
    pub unwilling_stick_k: f32,
    /// (reserve_will_k) 1 = in the army break (army_rule), an intact body counts toward the reserve
    /// that keeps a beaten line in the field only by its will to fight: its men x value x w, with w
    /// unwilling_k's will to close, 1 + min(motivation, 0) (1 for a `driven` doctrine, driven_k).
    /// The rule's reserve term is the commander judging the battle by the fresh troops he can still
    /// use (Clausewitz IV.4, IV.9); troops that will not fight are not such troops. Xen. Hell. 6.4.15
    /// [V, Brownson]: the polemarchs, seeing ~1,000 Lacedaemonians dead "and that the allies were one
    /// and all without heart for fighting, while some of them were not even displeased at what had
    /// happened", asked for a truce instead of fighting on with them. Only bodies with motivation < 0
    /// change (Leuctra, Thermopylae, Agincourt). 2 = the same w also weighs the committed line's
    /// bodies (their share of the lost-or-fleeing count): an unwilling body neither props up nor
    /// dilutes the judgement on the army's fighting core. 0 = old. Default 1 (with reserve_order_k;
    /// alone it moves no Leuctra seed at 8 seeds, Agincourt +0.1 at 24); mode 2 not gated.
    pub reserve_will_k: f32,
    /// (army_rout_k) 1 = in army_rule 1's lost-or-fleeing count of the committed line, a routing
    /// body counts all its men as fleeing, as a broken one does (the rule's own definition, "lost
    /// or fleeing", morale_cohesion.md 8; army_rule 2 already counts such a body whole). 0 = old:
    /// half its men, a weight with no source. Adopted (default 1): with reserve_will_k and
    /// reserve_order_k 15 x 24 seeds -3.6 (thr 16; this switch's own share -4.7: Agincourt -1.9,
    /// Cynoscephalae -1.1, both armies breaking 1-15 min earlier); inv 0 (circ_leuctra_report.md 10).
    pub army_rout_k: f32,
    /// (reserve_order_k) 1 = in army_rule, a body whose command is under an order to withdraw
    /// (falling back, or halted where it was sent) is not counted in the intact reserve: it has
    /// left the fight, not been held back for it (Clausewitz IV.4: the reserve is the fresh troops
    /// the general can still put in). Xen. Hell. 6.4.14 [V]: the left, seeing the right pushed
    /// back, gave way. 0 = old. Adopted with reserve_will_k (default 1): 15 x 24 seeds +1.1
    /// (Leuctra +1.0, Agincourt +0.1, the other 13 bit-identical), spartan_army_breaks 21 -> 33%;
    /// inv 0 on 15 x 1-4 (circ_leuctra_report.md 10).
    pub reserve_order_k: f32,
    /// (break_news_k) 1 = (with army_news 0) the army's demoralization is news that each body hears
    /// by sight or by word, and that fades. Every rise in the side's level (an elite body broken, the
    /// chief fallen or shown alive, the army's break) reaches a body by sight at once (full within the
    /// era's sight radius cut by fog and darkness, r/d beyond: news_shock's weight) or else by word,
    /// d / courier s later at the same weight (demor_news); each body keeps what it heard, fading over
    /// demor_decay_s (morale_audit.md 1(c): a lasting level must decay, 10-20 min), and
    /// m_army_drain reads that heard level, not the side's. So a wing 4-6 km from the disaster is not
    /// drained by it. The break itself: a one-time shock m_contagion_shock x min(4 S, 2), S the
    /// lost-or-fleeing share that broke it (morale_cohesion.md 5: one-time 0.05-0.10, saturating),
    /// delivered by sight from the fugitives' centre or (break_word_k) by the chief's word, and the
    /// same size heard; it replaces the undecaying, distance-free +0.8 (which m_army_drain turned into
    /// -0.048 morale/min on every body for the rest of the day, in or out of contact) and the
    /// distance-free one-time 0.15 x (1.3 - 0.6q). Sources for the form: formed bodies away from the
    /// fight learnt of the defeat by sight or word and withdrew formed: Xen. Hell. 6.4.14 (the
    /// Spartan left, seeing the right pushed back, gave way, crossed the trench and grounded arms at
    /// the camp) with Paus. 9.13.11 (some allies 'took up no dead at all, as not a man of them had
    /// fallen'); Livy 22.6.8-9 (Trasimene: the 6,000 of the van heard only the shouting, and when the
    /// fog lifted took up their standards and got away 'quam citatissimo poterant agmine'); Livy
    /// 22.50.4-11 (Cannae: the men in the two camps, intact, broke out to Canusium); Xen. Anab.
    /// 2.1.2-3; Stutterheim pp. 115, 118 (Austerlitz: the 1st Column 'informed, when too late').
    /// The sizes are the elite news' [U]. Traced cases (army_break_report.md, Build-it-right pass):
    /// Austerlitz s1, the Allied left 4-6 km from the Pratzen routed in 7-15 min out of contact by the
    /// standing drain (side level ~1.0 from elite routs before the break); Leuctra s9/s15, the allied
    /// hoplites marching to the camp routed 400-1,000 m from any enemy (circ_leuctra_report.md 11.4,
    /// 12). Adopted (default 1) with break_word_k. 0 = old: one side-wide undecaying level.
    pub break_news_k: f32,
    /// (break_word_k) 1 = the army break reaches a body when it learns of it: at once if it can see
    /// where the army is running (sight_weight from the fugitives' centre, the era's sight radius),
    /// otherwise when the chief's word reaches its top command (a depth-1 command): the chief's staff
    /// time and courier ride from his position (era_courier), as send_order times any order. Until
    /// then the break's one-time morale shock (0.15 x (1.3 - 0.6 q)) and the +0.8 of standing
    /// demoralization it adds (m_army_drain) do not act on it, and the general retreat comes to each
    /// depth-1 command by that courier (then its leader's processing time, as any order), not
    /// instantly to all. Sources: Stutterheim, Detailed Account of the Battle of Austerlitz (1806,
    /// tr. 1807) pp. 115, 118 [V]: the first three columns marched 'without thinking of the enemy's
    /// movements'; the 1st was 'informed, when too late, of the attack made by the French upon the
    /// centre'; Buxhowden's report to Kutuzov (RGVIA f. 26 op. 152 sv. 563 d. 1, tr. Mikaberidze)
    /// [S]: at 2:00 p.m. 'I received news from Your Excellency that all other columns were routed',
    /// and he ordered the retreat 'at around 3:00 p.m.'; Xen. Anab. 1.10, 2.1.2-3 (the Greeks on the
    /// far wing ignorant of Cyrus' death). Traced case: Austerlitz s1, the Allied army breaks at
    /// 12:35 on the centre's rout and the 1st-3rd Columns, 4-6 km away and still attacking, get the
    /// retreat order and the shock that tick and are all in flight by 12:50 (the left wing broke
    /// 14:00-16:30, conduct CA-10). With break_news_k the shock is that news' size, whole by the
    /// word, weighted by sight when seen, and goes into each body's heard level when it arrives.
    /// Adopted (default 1) with break_news_k. 0 = old.
    pub break_word_k: f32,
    /// (driven_k) 1 = men driven on by their officers' whips (a doctrine with `driven`) have the
    /// will to close that the lash gives them: will_to_close is 1, so unwilling_k does not hold
    /// them short, while their own low motivation still sets their morale and how soon they break.
    /// Hdt. 7.223.3 [V] (the company leaders "beat everyone with whips from behind, urging them
    /// ever forward"; many were pushed into the sea or trampled), 7.103.4 [V] (Xerxes: men under
    /// one master "might out of fear of him become better than they naturally are, and under
    /// compulsion of the lash they might go against greater numbers"). 0 = off. Default 1
    /// (adopted; only bodies of a `driven` doctrine with motivation < 0 change: Thermopylae's
    /// three assault divisions; docs/research/audit/circ_thermopylae_report.md).
    pub driven_k: f32,
    /// (screen_k) 1 = a body hidden behind its own side's bodies is not seen: an enemy beyond the
    /// always-seen 60 m is not perceived when the sight line from the watcher's eye to the heads of
    /// its men passes through a body of its side standing as high as the line there (eye heights:
    /// foot 1.7 m, horse 2.5 m). Caesar's six cohorts stood behind his horse and the Tenth, told to
    /// keep "quiet and out of the enemy's sight" (Plut. Pomp. 69.3 [V]), "in ambush" (Appian BC
    /// 2.76 [V]), and routed the horse "by an unexpected onset" (Frontinus 2.3.22 [V]). And a body
    /// that comes to hand strokes with an enemy it first saw only inside 60 m is surprised: its
    /// morale drain is x surprise_mult for surprise_s (docs/research/morale_cohesion.md 3:
    /// "Surprise / unexpected fire: x1.5-2.0 for the first 2-3 minutes", Keegan, Holmes; the
    /// midpoints, 1.75 and 150 s). 0 = off. Default 1 (adopted: pod 15 x 24 seeds -0.9, neutral;
    /// circ_pharsalus_report.md 6).
    pub screen_k: f32,
    /// (last_stand_k) 1 = the men of a command whose doctrine sets `last_stand` have resolved to die
    /// where they stand: their bodies neither rout nor give themselves up, but fight on, however low
    /// their morale, until they are cut down. Hdt. 7.220.2, 7.222 [V] (Leonidas: 'for himself, however,
    /// it was not good to leave'; the Thespians 'would not abandon Leonidas ... they would stay and die
    /// with them'), 7.223.4 ('fighting recklessly and desperately'), 7.225.3 ('they defended
    /// themselves with swords, if they still had them, and with hands and teeth'). A scenario sets
    /// it per command from such a source; the exceptions the sources give (the Thebans, 7.233) are
    /// commands without it. 0 = off. Default 0: with it on at Thermopylae the standing Spartans take
    /// almost no loss (4-17% killed, the Persian arms' low lethality against hoplites; masked
    /// mechanism in docs/research/audit/circ_thermopylae_report.md 8).
    /// With arrow_energy_k on (default 1) it is unmasked: pod 15 x 24 seeds +5.7 over arrow_energy_k
    /// alone, all at Thermopylae 78.2 -> 83.9 (circ_thermopylae_report.md 10): to be adopted.
    /// With last_wounded_k, local A/B on 32bffa4 15 x 24 seeds +7.0 (Thermopylae 79.2 -> 86.2), but on
    /// 3e0a4f1 (Thermopylae marsh) Thermopylae 8 seeds -3.2: not flipped, gate candidate
    /// (circ_thermopylae_report.md 14). Candidate with last_wounded_k (micro test
    /// crates/sim/tests/last_stand.rs: morale held at 0 in melee for 5 min, Gone at 0, standing at
    /// 1). On the current main Thermopylae 2 seeds 89.4 -> 90.4 (the -3.2 on 3e0a4f1 no longer
    /// reproduces); spartans_killed stays ~0.33: the standing Spartiates are killed too slowly.
    pub last_stand_k: f32,
    /// (shield_hand_k) 1 = missiles into the flank of a body whose formation carries the shield on one
    /// side meet the shield only from that side: x0.7 of the shield there (was 0.35 either side), none
    /// from the unarmed side. Thuc. 5.71.1 [V]. See `World::protection_from`. 0 = off. Default 1
    /// (adopted: pod 15 x 24 seeds -2.4, neutral, thr 16; circ_thermopylae_report.md 9).
    pub shield_hand_k: f32,
    /// (arrow_energy_k) 1 = a missile whose weapon carries a release energy (`arrow_j`) against a body
    /// whose unit carries metal armour (`armour_mm`) defeats it by energy, not by `pen` against the
    /// `protection` table: hits on the unarmoured share of the man defeat him; hits on the armour
    /// need the energy left at that range (drag) to exceed the metal's (Williams' law scaled to bronze,
    /// on a rounded plate); hits on the shield must pierce it first. See `World::arrow_defeat`;
    /// derivation in docs/research/params/arrow_energy.md. 0 = off. Default 1 (adopted: pod 15 x 24
    /// seeds +2.4, neutral, thr 16; Marathon +4.6, Thermopylae -2.2 alone, +3.5 with last_stand_k;
    /// circ_thermopylae_report.md 10).
    pub arrow_energy_k: f32,
    /// (shield_stop_k) 1 = under arrow_energy_k a shield with no `shield_j` stops the arrows that hit it,
    /// as params/arrow_energy.md 3 derives; 0 = the first landing's arm, which let them all through
    /// (the shield gave nothing). Default 1 (a bug fix: circ_thermopylae_report.md 11).
    pub shield_stop_k: f32,
    pub surprise_mult: f32,
    pub surprise_s: f32,
    /// (flank_harm) 1 = a threat to the flank or rear multiplies the harm the body suffers (the
    /// loss, suppression, push and fear-shock terms) by 1 + weight (flank) or 1 + 2 weight (rear),
    /// morale_cohesion.md 3 ("flank threat x2.0, rear x3.0" on the morale-loss rate; du Picq), instead
    /// of the flat m_flank / m_rear per minute while threatened (a rate applied to a state, the form
    /// fire_harm replaced for unanswered fire, morale audit #6). The flat rate had been balanced by
    /// the old additive recovery; under mor_relax (x0.3 face to face) it alone broke bodies that
    /// suffered nothing: the Spartiates at Thermopylae, seed 3, 300 -> 295 men, morale 0.98 -> 0.19
    /// and rout at 09:40 (flank 73% of the Greek drain); the end cohort of Caesar's line at Pharsalus
    /// against an idle horse body 64 m off. 0 = old.
    pub flank_harm: f32,
    /// (reserve_cmd_k, army_rule) 1 = the intact reserve R of the army rule is the bodies of commands
    /// held back: an idle body of a command that already has a body in the fight is that command's
    /// second echelon, not a reserve at the general's disposal (Clausewitz, On War IV.4: the reserve
    /// is "the troops not yet used"). Without it every idle battalion of an engaged column counted,
    /// R/C reached 1.5-2 at Austerlitz (seed 1) and the threshold theta x resolve x (1 + R/C) rose
    /// above 1, so the Allied army could not break at 85-90% of its committed line lost or fleeing.
    /// 0 = old.
    pub reserve_cmd_k: f32,
    /// (army_commit_k, army_rule) 1 = every body of a command that already has a body in the fight
    /// (engaged within army_window_s, fleeing or out) counts in the committed line C, with its own
    /// losses: the supports, second and third lines of an engaged command are troops already used
    /// (Clausewitz, On War IV.4: the reserve is the troops not yet used; everything else is the
    /// line), so the share lost or fleeing is over the whole engaged formation, as morale_cohesion.md
    /// 8 counts front-line units. Without it those bodies were neither committed nor (under
    /// reserve_cmd_k) reserve: a command's first rank of bodies, or one levy that broke before any
    /// contact (tests/close_interval: share 1.0, the army broke at once), stood for the army. 0 = old.
    pub army_commit_k: f32,
    /// (army_count_k) 1 = the army-break count keeps the bodies the old count dropped (bug hunt,
    /// /tmp/claude-0/bughunt/morale.md 9): horse pursuing off the map (off_until) stays in the army;
    /// fugitives who embarked at a refuge are lost to it, not removed from both sides of the fraction;
    /// a body gone from the field counts as lost whole (its absent men included). Bodies that left
    /// by order are still not counted. 0 = old.
    pub army_count_k: f32,
    /// (noret_all) 1 = a side's sourced `no_retreat` stops the general retreat under the old army rule
    /// too (bug hunt morale.md 5; Thermopylae, Hdt 7.220-225); 0 = only under army_rule (old).
    pub noret_all: f32,
    /// (routed_k) 1 = the script condition `routed {frac}` counts the men in flight (routing or broken,
    /// fled off the map, slipped from the rear ranks), as scenario.rs documents it; 0 = old (one minus
    /// the fighting share: casualties, the wounded and stragglers counted as routed; bug hunt
    /// morale.md 3). The scenario triggers written against the old count carry sourced
    /// re-readings in `sourced_when`, read with sourced_k (compensation_inventory.md 5).
    /// 2 = also: a body that broke stays counted at its full strength while it flees, and when it
    /// is cut down, captured or gone after breaking. At 1 a fugitive body cut down in the pursuit
    /// dropped out of the count, so a beaten force could never reach "half in flight" (Hydaspes:
    /// Porus' son's sortie, two of six bodies destroyed in flight, stayed below 0.5 and Alexander's
    /// attack on the Indian left was never ordered; triggers_report.md item 5). Adopted (default 2)
    /// together with sourced_k, army_count_k and noret_all.
    /// 3 = also: the condition is an event, met once the command has been beaten that far (its
    /// peak beaten share since the start), not a state re-read when the entry's time comes: a
    /// sortie that broke and then rallied has still been routed (Arrian 5.15.2), and the orders
    /// written against its rout are not withheld for the rest of the day (Hydaspes s2).
    pub routed_k: f32,
    /// (sourced_k) 1 = a unit group's `sourced` block replaces the group's hand-set quality,
    /// discipline, experience, motivation, rest, ammo or fatigue with the values its research note
    /// (docs/research/conduct/<battle>.md) gives, where the scenario had stiffened or weakened them
    /// without a source (compensation_inventory.md). 0 = old (scenario values).
    pub sourced_k: f32,
    /// (los_pick_k) 1 = a body whose best-scored fire target is out of its sight (terrain line of
    /// sight < 0.15: behind a crest, in a wood or among buildings) takes the next-best candidate it
    /// can see and (flat fire) has a clear line of fire to, instead of being left with no target
    /// at all. A gun is laid over its sights at what the crew can see -- Napoleonic and earlier
    /// ordnance had no indirect laying (artillery.md; fire_masking.md) -- and a battery that cannot
    /// see its first choice fires at the enemy it can. Bug: the line-of-sight test came after the
    /// choice and only cleared it (bug hunt, tactics.md #1: Waterloo seed 1, 35,776 drops, 15,747 with
    /// 1-15 visible enemies in range and arc; Jerome's battery laid on the hidden Hougoumont
    /// garrison had no target for ~7.8 h of 9 with Allied batteries in view). 0 = old. Default 1
    /// (A/B -6.3 at 4 seeds, threshold 40; audit neutral: tactics_fix_report.md).
    pub los_pick_k: f32,
    /// (pursuit_gate_k) 1 = a pursuit is not begun when the pursuit stop would call it off on the
    /// next tick (a fresh formed enemy within 60 m horse / 90 m foot, men exhausted, horses blown),
    /// nor begun afresh by temptation before a body that ran out its pursuit limit is back on its
    /// station; and a pursuer whose quarry is gone goes on after the next fugitive at hand within
    /// the same pursuit (distance counted from where it set out). Pursuers "check before a fresh,
    /// formed enemy" and blown horses cannot pursue at all (horses.md: Waterloo, the Union and
    /// Household brigades "totally blown"); a pursuit is followed to a limit and then the body
    /// rallies and re-forms (rout_pursuit.md 3: Hasdrubal at Cannae; Xenophon's "but a little
    /// way"). Bug: the two start branches had no counterpart to the stop tests, so a pursuit
    /// started and stopped every 2-10 s for hours, each restart resetting pursue_origin (the 500 m /
    /// 1800 m limit never bound) and each disobedient stop costing 0.15 cohesion (bug hunt,
    /// tactics.md #2: Gaugamela seed 1, 2,499 stops, 2,467 within 100 m of the start; a Companion
    /// ile cycling for 2.4 h at blown 1.00 and cohesion 0). 0 = old. Default 1 (A/B +37.7 at 4
    /// seeds, threshold 40; audit neutral: tactics_fix_report.md).
    pub pursuit_gate_k: f32,
    /// (limber_fix_k) 1 = a battery on the move stays limbered whether or not a fire target is in
    /// its maximum range, and unlimbers when it halts (to fire, or on arrival). Guns were unlimbered
    /// to come into action, not on the march: each change costs minutes (artillery.md: 1-3 min to
    /// limber or unlimber, [M]) and the unlimbered piece moves at the handspike crawl (limber_k).
    /// Bug: limber_choice read a battery with a target beyond its fire range as halted and
    /// unlimbered it while it marched, then limbered it again (bug hunt, tactics.md #3: Waterloo
    /// 19th Division foot battery, 55 formation changes, 51 within 60 s of the last, ~2 m/min over
    /// 30 min). 0 = old. Default 1 (A/B +0.1 at 4 seeds; tests/limber_move -28.4, a timing
    /// artefact: the battery now arrives 15 min sooner and turns to an enemy in range before the
    /// 08:45 facing check: tactics_fix_report.md).
    pub limber_fix_k: f32,
    /// (charge_clear_k) 1 = the charge pointer is cleared when the body it closes with is no longer
    /// the charge's target (Shock and FireThenCharge styles), and in FireThenCharge also once that
    /// target has drawn off beyond twice its charge distance (as Shock already did). A charge is a
    /// rush at one body over the last few tens of metres (charge_nerve.md; horses.md: the gallop
    /// begun within ~50 yd); a body marching on another is not charging the first. Bug: the old
    /// pointer survived with act Moving, and every reader of `charge == Some(i)` (flank threat
    /// immediacy, cavalry threat closing, horse-archer and javelin `charging_me`, FireThenCharge
    /// skipping its volleys) saw a charge that was not happening (bug hunt, tactics.md #4:
    /// Waterloo seed 1, 1,614 snaps, 1,159 more than 150 m from the charge target). 0 = old.
    /// Default 1 (A/B +0.9 at 4 seeds; audit neutral: tactics_fix_report.md).
    pub charge_clear_k: f32,
    /// (nerve_once_k) 1 = one contest of nerve per charge run: a body already Charging that has
    /// passed its test at 25 m and whose nearest enemy changes to the next body of the same line
    /// (a wide taxis before two narrow blocks flips between them every few seconds) keeps its
    /// decision and goes in; 0 = old (every flip re-rolled the falter, ~7 tests per run-in at
    /// Marathon, so most hoplite taxeis faltered short though the Athenians "charged at a run"
    /// and came to grips all together, Hdt. 6.112-113). The decision is the men's at the moment of
    /// closing (du Picq via charge_nerve.md 1), taken once. Default 1 (A/B +10.9 at 24 seeds,
    /// neutral, thr 16; inv 0 on 15 x 1-4: circ_marathon_report.md).
    pub nerve_once_k: f32,
    /// (no_pursue_k) 1 = an order with `"pursue": false` binds as the 'never' pursuit doctrine:
    /// a limited or free army doctrine no longer sends its bodies after the routed, and army-wide
    /// pursuit skips them; only the temptation/obedience roll remains. 0 = old (`pursue: false`
    /// meant the same as no word at all, so a 'limited' doctrine overrode it: Agincourt's archers
    /// followed the French van 450-650 m from the line though ordered not to pursue). Also: an
    /// attack by name on a command now half fled keeps its last stations instead of following the
    /// remnant (command.rs distribute, tactics.rs ordered_target_el). Default 1 (A/B +5.2 at 24
    /// seeds, thr 16; inv 0 on 15 x 1-4: circ_agincourt_report.md).
    pub no_pursue_k: f32,
    /// (move_follow_k) 1 = under a 'limited' pursuit doctrine, a body marching under a move order
    /// (to re-form, change front or take post) follows up only a foe it was itself fighting, as a
    /// body ordered to hold does: the follow-up secures one's own victory, it is not a licence to
    /// leave the march after routers passing by. 0 = old (a move order counted as no order: the
    /// Boeotian horse at Leuctra, sent to re-form on the column's flank, rode on after the beaten
    /// Lacedaemonian horse to the Spartiates' front, was charged there and fled through its own
    /// Sacred Band: circ_leuctra_report.md 10.2). Adopted (default 1): local 15 x 16 seeds -3.0
    /// (thr 20; Agincourt -1.1, Cynoscephalae -1.4, Leuctra -0.4, 10 battles bit-identical); inv 0
    /// on 15 x 1-4. Keyed on the command's order being a move order, not on the body's Move mode
    /// alone (adversarial review, circ_leuctra_report.md 11): relief_iv_k / relief_line_k put a
    /// relieving line under an attack order in Move mode while it comes up to the interval, and the
    /// mode test had also taken the follow-up from the Roman triarii and principes coming up behind
    /// a broken phalanx at Pydna and Cynoscephalae (conduct/pydna.md P6, Livy 44.42; conduct/
    /// cynoscephalae.md P4-P5, Polyb. 18.26 [S]: the Romans followed up the broken phalanx).
    pub move_follow_k: f32,
    /// (plate_blow_k) 1 = a hand blow against a man in plate harness (unit `plate_mm`) defeats it
    /// with the probability that the blow's energy (attacker `blow_j`, default 60-130 J, the
    /// normal sword or axe blow: Williams 2003 9.4) exceeds the energy needed to defeat the plate,
    /// E(t) = 55 J x t^1.67 (t in mm), the power law through Williams' measured 55 J at 1 mm,
    /// 110 J at 1.5 mm and 175 J at 2 mm (Williams, Wratislavia Antiqua p. 172 [V]; Wierzbicki's
    /// exponent 1.6, quoted there). Blow energy and thickness are uniform over their ranges.
    /// Those figures are for a pointed arrowhead on mild steel struck square on: an edge spreads the
    /// blow (Williams: an edged weapon needed more than 130 J to defeat mail an arrow split at
    /// 80-120 J) and good harness was harder steel, so this is an upper bound on a blade's chance.
    /// Replaces the [D] design value melee_pen vs protection.melee (melee_armor.md 7.1-7.2) for
    /// blows against plate only. 0 = old. Default 1 (pod A/B 24 seeds +0.7, thr 16: Agincourt 86.3 ->
    /// 87.0, all else unchanged; inv 0 on Agincourt 1-4: circ_agincourt_report.md).
    pub plate_blow_k: f32,
    /// (blow_fatigue_k) 1 = fatigue takes 5% of a man's killing power at most (World::blow_fatigue:
    /// punch force -4.26% at RPE >= 18, Bioengineering 12:1355, 2025; no decrement over boxing bouts,
    /// Finlay et al. 2023). 0 = old (1 - 0.6 x fatigue, a design value). Default 1 (pod A/B 24 seeds
    /// +12.1, thr 16: Pharsalus +6.6, Leuctra +6.7, Agincourt -2.0, Cynoscephalae -2.0: circ_agincourt_report.md).
    pub blow_fatigue_k: f32,
    /// (stall_hold_k) 1 = shock troops that have stalled ("halt under fire and will not close")
    /// with no missiles to fight a firefight stand where they are, facing the enemy, until they
    /// steady; 0 = old (the stalled body took the Fire style, whose no-missile case walked it on
    /// into contact, arriving without the charge's impulse). The attacker that halts short rather
    /// than close is the common outcome of a charge (charge_nerve.md R3; du Picq, Battle Studies
    /// I.2, dupicq_battle_studies.md: a body that stands halts the attack). Bug hunt, tactics.md #5
    /// (Pharsalus: Pompeian horse 1 stalled at 24 m, still Moving, in melee within 60 s). Default 1
    /// (A/B +22.8 at 4 seeds; audit neutral: tactics_fix_report.md).
    pub stall_hold_k: f32,
    /// (frame_k) 1 = in perception, how far an enemy lies outside a body's frontal corridor (the
    /// `lat_excess` of the front-enemy score and of the fire-target score `d + 1.5 lat_excess`) is
    /// measured across the body's own front (its facing), the frame the `behind` term and the fire
    /// arc already use; 0 = across its order's axis of advance (old: mixed frames). A body engages
    /// what is before its own front (line_dressing.md; musket_fire.md: the line fires to its front
    /// within a narrow cone), and a body that has wheeled (Hold wheel, front_threat, firing at an
    /// oblique target) has a new front. Bug hunt, tactics.md #7, measured here (seed 1, perceive
    /// cycles with an enemy within 300 m): the two frames choose a different front enemy in 12% of
    /// cycles at Waterloo (35,686), 14% at Zama, 8% at Pharsalus, 5% at Austerlitz, and a different
    /// best fire target in 3% at Waterloo (9,207). Not adopted: A/B +1.7 at 4 seeds, but the
    /// realism audit is worse on the facing measures (spread 17.0 -> 18.1, face_pct 23.8 -> 24.3,
    /// xcross 1.25 -> 1.50), likely because a body that picks its foe by its present front keeps
    /// a stale front; the corridor may want the command's front instead (tactics_fix_report.md).
    /// Level 2 (across the command's order facing) deleted 2026-12-09: the rejected alternative frame
    /// (facing_report.md 4: -6.7, more friend overlaps). Default 1 (2026-12-09): micro test frame.rs
    /// (a body wheeled east, axis north: front enemy east, not the one on its flank); 15 x 2 seeds
    /// +0.16 (Leuctra +10.8, Hydaspes +4.3, Waterloo -5.7, Pydna -4.1, Cowpens -3.3), inv 0. The
    /// facing-audit rise recorded above was not re-measured (switch_debug_movement_report.md).
    pub frame_k: f32,
    /// (cof_k) 1 = command-level change of front. A command standing on a Hold order whose line is
    /// threatened off its front (an enemy body, seen and not screened by friends, outside the 60 deg
    /// front sector, and the most urgent threat to the line: it could close on it, at its own run,
    /// sooner than any other enemy and sooner than the line can wheel) changes front as one line:
    /// after the leader's order time (the set_order processing delay) every formed body of the
    /// command takes its place on the new line, wheeled about the end of the line nearest the threat
    /// (the 1791 Règlement's changement de front on a base subdivision, art. 619-620: markers on the
    /// new direction, the subdivisions wheel and march to it; Steuben 1779: the pivot "gains no
    /// ground, but turns on his heel"), at the quick step, the pace of all wheelings (Dundas 1792:
    /// 120 a minute). A rear threat is met by facing about and wheeling the rest (Dundas 1792 no. 16,
    /// change front by the countermarch; Asclepiodotus 10: metabole, epistrophe). The ancients did
    /// the same before contact: the Libyans at Cannae "faced to the right" and to the left onto the
    /// legions' flanks (Polybius 3.115.9); Caesar's fourth line and the cohorts that "wheeled about"
    /// onto Pompey's flank (BC 3.93-94); a Spartan company wheels "so as to front the enemy" (Xen.
    /// Lak. Pol. 11). Not while any of its bodies is in hand contact: a line in the press does not
    /// wheel (Polybius 18.26.4, 18.30.4; line_dressing.md). Every move goes through movement and
    /// World::displace. 0 = old (each
    /// body turns alone: front_threat, change_front).
    pub cof_k: f32,
    /// (charge_screen_k) 1 = a Shock or FireThenCharge body within charge distance of the body it
    /// attacks, with a formed friend standing across the way between them (World::screened), does
    /// not charge: it waits in order behind the friend, Idle and facing the enemy, until the way is
    /// clear. 0 = old: it set Charging and ran into its own men, where displace() stops it, and
    /// stood frozen in a charge (Leuctra s1, 13:04-13:15: the Theban column Charging at velocity 0,
    /// 45 m behind its own horse in melee). A charge is made at an enemy in the open before the
    /// body's front; troops do not charge through their own ranks (charge_nerve.md). While waiting
    /// it keeps its own front and closes up behind the friend (Moving) to its support gap + 3 m,
    /// Idle only once up to it. Not for relief-doctrine lines (covering_friend, relieve_lines).
    /// Not adopted then: audit xcross/drift/idle_off/face3 worse and invariants exposed the movement
    /// stall (Cannae s2) (facing_report.md 5b). Default 1 (2026-12-09): micro test charge_screen.rs (0
    /// ticks Charging into the friend vs 22 at 0); 15 x 2 seeds -0.16 (Hastings +9.7, Marathon +3.4;
    /// Cynoscephalae -5.7, Thermopylae -4.3, Zama -4.1), inv 0 (the Cannae stall no longer occurs).
    pub charge_screen_k: f32,
    /// (relief_beaten_k) 1 = a supporting line of a relief doctrine no longer keeps station behind
    /// a front body of its command that has failed out of hand contact -- Wavering (it will not
    /// close), or stalled short of the enemy -- and not in a bout lull: it comes up and takes over
    /// the fight. The trigger of relief is the front line failing to beat the enemy, "si hastati
    /// profligare hostem non possent" (Livy 8.8.9), not only a melee in progress; change-overs in
    /// the missile phases (Zhmodikov, as summarised in line_relief.md). Relief by passage of lines
    /// (World::relieve_lines) fires only for a body in melee or a lull, and covering_friend held
    /// the support behind any formed friend, so a front body beaten in a firefight or wavering out
    /// of contact was never relieved and the support waited until it routed. Measured here (seed
    /// 1, decide ticks of a support holding behind such a body): Cannae 29,667 (102 episodes, 30
    /// over 10 min, the longest 58 min: Principes L 12 behind its hastati), Cynoscephalae 13,813,
    /// Pydna 7,104. 0 = old. Default 1 (A/B -2.3 at 4 seeds; audit holes 18.0 -> 16.7:
    /// tactics_fix_report.md).
    pub relief_beaten_k: f32,
    /// (melee_burst_k, physio.rs) 1 = the men who fight carry their own physiology. Old (0): the
    /// fighting effort was a mean, "10 W/kg for two-thirds of the time", averaged again over every
    /// rank of the body, so a man fighting without pause stood at 695 W against a critical power
    /// of 813 W (65 kg, 25 kg kit, quality 0.6): W' never drained, the slow store counted melee as
    /// rest, and the lull threshold (lull_fatigue 0.75) was unreachable (Cannae seed 1: median
    /// fatigue of bodies in contact 0.05; no lulls at Cannae or Hastings). With 1:
    /// - Exchanges come in bursts: 2:1 work:pause (judo effort:pause 2:1-3:1, effort 20-30 s, pause
    ///   ~10 s; HEMA duel in armour 90 s : 45 s, Mohammadalizadeh et al., Sensors 24:3443, 2024).
    ///   The Compendium's 10 W/kg (2024 Adult: sparring 9.1, simulated round 10.8, judo 13.1,
    ///   martial arts 12.0 W/kg; combat_exertion.md section 5) is the bout average with the pauses
    ///   in it, so the exchange itself costs (10 - 1.5 standing) / (2/3) = 12.75 W/kg above standing
    ///   per kg of body + half the kit (12-13 W/kg bout average in 35 kg of armour, as before).
    ///   That is above critical power (CP 70-80% of VO2max, Poole et al. 2016, MSSE 48:2320), as
    ///   judo lactate of 8-14 mmol/L and the armoured bout's 4.7 -> 8.2 mmol/L over three 90 s
    ///   rounds (HR to 193, past the predicted max) say it is. W' is drained during the exchanges
    ///   at (P - CP) and refilled only in the pauses (Skiba et al. 2012, MSSE 44:1526, W'bal from a
    ///   60 s severe / 30 s recovery protocol): an unarmoured man fighting without relief is spent
    ///   in ~6-8 min (Poole 2016: exhaustion above CP in 2-15 min).
    /// - Only the fighting ranks fight: the front band (formation melee_ranks) has its own W'; the
    ///   rear stands and recovers. Within a body the bands exchange places only through the
    ///   existing relief by ranks (band_relief_s, off by default: hoplite rear ranks replaced the
    ///   fallen, no rotation, line_relief.md 2); a spent front is refreshed by a lull (Sabin, JRS
    ///   90, 2000, pp. 12-15; Appian BC 3.68: "drew apart ... to take breath") or by line relief
    ///   (relief_k: Livy 8.8.9-13; Caesar BC 1.45 "the unexhausted were always taking the place
    ///   of the exhausted", BC 3.94). The front band's fatigue is what melee power, the lull test
    ///   and the front's morale already read (fatigue_front).
    /// - The slow store is drawn per band (intensity^2 per man, men-weighted) and is not refilled
    ///   ("a halt": food, water, sitting down) while the body is in contact.
    /// The formation's manoeuvre multiplier (FormationDef::fatigue, unsourced) no longer scales the
    /// fighting: it is a cost of manoeuvring dense bodies, not of a man's exchange of blows.
    /// Adopted (default 1): pod A/B neutral (+14.1 at 4 seeds, +1.0 at 8), realism audit no worse
    /// (docs/research/audit/fatigue_report.md). 0 = old.
    pub melee_burst_k: f32,
    /// (recall_k, command2_report.md 1) 1 = the pursuers come back. (a) The pursuit of a beaten army
    /// runs on until dark (army_pursuit_k) only once no enemy body is still fighting on the field;
    /// while one is, pursuers keep their pursuit limit (500 m ordered, 1800 m free) and come back.
    /// (b) A command whose bodies pursued its beaten quarry off is re-formed by its leader, when its
    /// pursuers are back and their horses not blown, and led back to the battle: an attack on the
    /// nearest enemy command still fighting, after the leader's own processing time (skill, caution).
    /// A command whose leader is dead or fled does not come back as a body. Re-forming takes the
    /// leader's processing time divided by his control: skill x the men's discipline x (1 - fatigue)
    /// (Wellington to Hill, 18 June 1812, "galloping at everything"; Muir 1998). Default 1
    /// (command2_report.md). Polybius 15.14.7-8 and
    /// Livy 30.35.1 (Laelius and Masinissa return from the pursuit and fall on Hannibal's rear);
    /// Xenophon Hipparchicus ch. 5 (Dakyns, The Cavalry General, ch. V: "the best safeguard against failure in any attempt to
    /// enforce pursuit or conduct a retreat lies in a thorough knowledge of your horse's powers");
    /// Siborne, The Waterloo Campaign (5th ed. 1900) pp. 421-422: Somerset's brigade regained the
    /// position, Ponsonby's dragoons, "in a state of the utmost confusion and exhaustion", were cut
    /// up by Jacquinot's fresh lancers. 0 = old.
    pub recall_k: f32,
    /// (wing_pursuit_k, pursuit_return_report.md 1) 1 = horse that has driven off the enemy's
    /// horse pursues it as long as its horses last, not to a fixed ordered distance. A mounted body
    /// on an ordered pursuit (`pursue`) of a fleeing mounted body whose command is beaten (half its
    /// men in flight or gone, `cmd_beaten_frac`) has no 500 m limit: it keeps a canter between its
    /// gallops (the army pursuit's gait: canter winds the horses at a quarter of the gallop's rate,
    /// Hoyt & Taylor 1981) and the pursuit ends by the engine's own stops: its quarry gone (rallied,
    /// destroyed, off the field with no one after it), its horses blown (blown 0.95), spent
    /// (fatigue 0.85), a fresh formed enemy ahead, or dark. Followed off the map, it rides the stream
    /// for the wind its horses have left at the canter and walks back. Xenophon Hell. 5.3.1-2 [V]:
    /// Derdas' horse, having turned the Olynthian horse, "did not stop pursuing and killing for
    /// ninety stadia, until he had chased them to the very wall"; Polybius 15.12.6 [V] (Laelius
    /// and Masinissa drive the Carthaginian horse off the field), 15.14.7 [V] ("returning from the
    /// pursuit of the cavalry"); Livy 30.35.1. Micro test crates/sim/tests/horse_return.rs: the
    /// ordered pursuit stops at 503 m at 0, rides 938 m and off the map at 1. Adopted (default 1,
    /// army_break_report.md, Build-it-right pass 3); it was held on the audit's face3 at Gaugamela
    /// (horse riding the beaten wing down past bodies that stand) and Zama, where the horse is back
    /// at 07:41 because the beaten Numidian allies are destroyed on the field, not driven off it
    /// (pursuit_return_report.md 1). 0 = old.
    pub wing_pursuit_k: f32,
    /// (recall_rear_k, pursuit_return_report.md 2) 1 = a mounted command led back from its pursuit
    /// (recall_k) goes against the main fight, not the nearest enemy still fighting: the enemy
    /// command with the most men in hand contact with its own side, and it comes on against that
    /// command's rear (a waypoint behind its line, on the side the horse comes from), where its
    /// men are locked to their front. Polybius 15.14.7-8 [V] (Laelius and Masinissa fall on the rear
    /// of Hannibal's line while it is locked with the Roman infantry); Livy 30.35.1; Polybius
    /// 3.116.7-8 (Hasdrubal at Cannae, from the beaten horse onto the Roman rear). A horse already
    /// behind the line goes straight at it only when it is within the line's length; off to a side
    /// it goes round to the rear point (a horse 3 km off the flank and 175 m behind came in on the
    /// flank: fixed with the adoption). Micro test crates/sim/tests/horse_return.rs: the recalled
    /// horse strikes the locked line in the rear (aspect 2). Adopted (default 1, army_break_report.md,
    /// Build-it-right pass 3); held before on the audit's face3 (Zama 7.5 -> 12.5): a line holding
    /// its ground does not turn on horse riding round behind it that is not coming at it, which is
    /// correct (pursuit_return_report.md 2). 0 = old.
    pub recall_rear_k: f32,
    /// (eleph_open_k, pursuit_return_report.md 3) 1 = a maddened elephant bolts away from the
    /// pain onto open ground: of the bearings within a right angle of `rampage_away`'s direction,
    /// the nearest to it whose 100 m run is clear of formed bodies; straight back through its own
    /// ranks only when there is none. Polybius 15.12.2-4 [V] (at the Roman trumpets the beasts
    /// turned back upon the Numidians of the Carthaginian left; others out to the flank); Livy
    /// 30.33.13-16 (onto the horse of both Carthaginian wings); Arrian 5.17.5-7 (hemmed in, onto
    /// their own men). Adopted (default 1): local A/B +3.1 at 4 seeds on main 286f39f (the four
    /// battles with elephants; the others cannot change), inv 0, audit face3 -4.8. 0 = old.
    pub eleph_open_k: f32,
    /// (eleph_amok_k, elephant_amok_report.md) 1 = a rampaging elephant body disorders only the
    /// files its beasts run through: the share of the front crossed (beasts x the beast's 3 m lane /
    /// the wider front: 0.1 at Arrian's plethron interval, 5.15.5) at the rate the beast runs
    /// through the depth, once per lane, the lane closing up at the body's re-dressing rate. None
    /// for open order (Polybius 15.12.4, Livy 30.33.13-16: the lanes at Zama) or for drilled close
    /// order (drill above the ordinary 1) that sees the beast coming, is not locked in a fight and
    /// has ground to give (Arrian 5.17.6 [V]: the Macedonians "retired whenever they were assailed,
    /// for they rushed at the beasts in a more open space"; 3.13.6 the files opened for the
    /// chariots at Gaugamela). Adopted (default 1): 16 seeds on the four elephant battles Hydaspes
    /// 73.8 -> 71.3, Zama 78.7 -> 79.5, Gaugamela 81.7 -> 81.9, Cynoscephalae 74.8 -> 74.6 (sum
    /// -1.7, threshold 20; the other battles cannot change), inv 0, audit face3 11.1 -> 9.9 summed.
    /// 0 = old: a flat 0.03 a second off any body touched, unsourced.
    pub eleph_amok_k: f32,
    /// (eleph_crew_k) 1 = an elephant body's men are its riders, and the beasts are lost to their
    /// side when the riders are: missiles and blows striking beast and riders put down only the
    /// share falling on the riders (combat.rs crew_share, presented area); the rest wound the beasts,
    /// which fight on (Curtius 8.14.25-30; Arrian 5.17.3); and the body runs amok once most of its
    /// beasts have lost their riders (Arrian 5.17.3, 6 "the drivers shot down"; Diodorus 17.88.3 "no
    /// longer manageable"), in place of the old per-minute hazard on loss rate and fear (tactics.rs,
    /// unsourced); the fright term (low heart, fear: the trumpets at Zama, Polybius 15.12.1-2) still
    /// sets the beasts off (the first form dropped it, a defect found in the adoption pass). Candidate
    /// (micro test crates/sim/tests/eleph_crew.rs: the velites' javelins put down 2.0
    /// riders in 4 min at 0, 0.0 at 1). 0 = old.
    pub eleph_crew_k: f32,
    /// (dry_et_k, drying_report.md) 1 = the ground dries by evaporation from the soil surface at
    /// the FAO-56 rate (Allen, Pereira, Raes & Smith 1998, FAO Irrigation and Drainage Paper 56):
    /// the hourly Penman-Monteith reference evapotranspiration ET0 (eq. 53) from the air temperature,
    /// humidity and wind (`temp_c`, `humidity`, the wind now) and the net radiation of the sun the
    /// physiology already uses (physio.rs: 900 W/m2 x elevation x (1 - 0.75 cloud); Rns = 0.77 Rs,
    /// eq. 38; Rnl eq. 39 with the hourly Stefan-Boltzmann constant; G = 0.1 Rn by day, 0.5 at night,
    /// eqs. 45-46), times the wet-soil evaporation coefficient Ke = Kr x Kc_max (Kc_max 1.2, eq. 72;
    /// Kr = 1 in stage 1 until the readily evaporable water REW is gone, then (TEW - De)/(TEW - REW),
    /// eq. 74), over the total evaporable water TEW of the surface 0.10 m. Silt loam (the loess and
    /// loam of the fields): REW 9.5 mm and TEW 24 mm, the middles of Table 19's 8-11 and 22-26.
    /// Wetness is the evaporable water left: wet = 1 - De/TEW. 0 = old: a flat 1/24 an hour, day
    /// and night, in any weather (unsourced).
    pub dry_et_k: f32,
    /// (edge_ground_k, circ_waterloo_report.md) 1 = a formed body is kept off an impassable wall
    /// (cost >= 99 and closed to horse: masonry, not water or a cliff edge) by its whole footprint,
    /// not its centre alone: a
    /// battalion column cannot stand half inside Hougoumont's garden wall (Siborne 1848 p. 341 [V]:
    /// 'a high brick wall'), and its centre cannot slip through a gap narrower than its frontage. 0 =
    /// old: only the centre is tested.
    pub edge_ground_k: f32,
    /// (sweep_k) 1 = a formed body's step (march, push, bout, give-way) is stopped at the first
    /// contact with a body it may not enter anywhere along its path, found exactly: the
    /// separating-axis gap between two boxes along a straight path is convex in the distance
    /// moved, so its lowest point is searched for and not only sampled. 0 = old: sampled every
    /// quarter of the thinner footprint, which misses a box sliding obliquely across a friend's
    /// corner (Pydna seed 1 under press_wall_k alone: principes 6's 3.7 m bout step went 0.9 m into
    /// principes 5's corner and out again; a stop set by another body left it 0.7 m inside).
    /// Adopted (default 1): pod A/B 24 seeds +1.1 (threshold 16; Cynoscephalae +2.0, Pharsalus -2.1);
    /// inv 0 on 15 x seeds 1-4; audit (Pydna, Zama, Cannae, seeds 1-4) holes 1.91 -> 1.75, idle_off
    /// 0.85 -> 0.71, face3 4.19 -> 4.03, drift_idle 0 -> 0.
    pub sweep_k: f32,
    /// (barred_k) 1 = no body stands within a few metres of an enemy line doing nothing:
    /// (a) foot whose bows or slings are barred at close range (`close_fire_m`) closes to hand
    /// contact if it is line foot with a hand weapon (the Persians' spara, short spear and dagger,
    /// Hdt. 7.61; at Plataea they "dropped their bows" and fought, 9.62; the English archers at
    /// Agincourt, agincourt_review.md), and if it is a skirmisher steps back out to `close_fire_m`
    /// to shoot again; (b) foot whose charge is held up by its own neighbour (not by a friend before
    /// its front, which it presses on) closes on the enemy face before its own frontage, or, with
    /// none there, stands down for a minute after half a minute held up, instead of standing frozen
    /// in the charge (Marathon seed 1: a taxis 25 min 'Charging' 8 m short beside its neighbour;
    /// Persian blocks 'Firing' 3-8 m off with their bows barred). Adopted (default 1): pod A/B 24
    /// seeds +0.4 (threshold 16; Hydaspes +1.5, Cowpens +1.2, Pharsalus -1.1); inv 0 on 15 x seeds
    /// 1-4; stuck body-minutes within 10 m of an enemy (seeds 1-4) Marathon 568 -> 110, Gaugamela
    /// 34 -> 8; drift_idle 0 (circ_marathon_report.md P3). 0 = old.
    pub barred_k: f32,
    /// (throw_close_k) 1 = barred_k's closing (a) also takes line foot whose missiles are thrown
    /// weapons (javelin, pilum: range <= 60 m): within `close_fire_m` of a formed enemy facing it, it
    /// throws as it comes and closes with the sword (Caesar, BG 1.25.2-3: "pilis missis ... gladiis
    /// destrictis in eos impetum fecerunt"; Polybius 3.114.2-3, the Celts' and Iberians' swords at
    /// Cannae), instead of standing a few paces off throwing (Cannae: Gallic companies 'Firing' at
    /// 4-5 m for most of the fight). Skirmishers are left to their own stand-off. Needs barred_k.
    /// Adopted (default 1): pod A/B 24 seeds -5.4 (threshold 16; Zama +1.2, Cannae +0.8,
    /// Cynoscephalae -3.1, Pharsalus -1.6, Hastings -1.5); inv 0 on 15 x seeds 1-4; stuck
    /// body-minutes within 10 m of an enemy (seeds 1-4) Cannae 1715 -> 385, Pharsalus 1732 -> 628,
    /// Zama 743 -> 302; drift_idle 0. 0 = old.
    pub throw_close_k: f32,
    /// (hold_station_k) 1 = throw_close_k's closing is the attacker's: line foot on a hold order whose
    /// missiles are all thrown weapons does not leave its station to close with a formed enemy that is
    /// itself on the attack (mode Attack). It throws from where it stands and receives the enemy
    /// there. William of Poitiers, Gesta Guillelmi II: the English held the higher ground "sine
    /// procursu" (without advancing), answered the Norman foot with javelins, axes and stones from
    /// the wall, and later endured "as though fixed to the earth" (hastings_review.md, grading
    /// hastings.md 136-141). Caesar BG 1.25.2-3 (throw_close_k's source) is the attacker's rush.
    /// Hastings seed 1 before: Fyrd (eastern shires) 5 left its slot at 09:53 for the Franco-Flemish
    /// foot 16 m off, 22 m down the slope, wheeled after it and was taken in the rear
    /// (circ_hastings_report.md, phase pass). 0 = old.
    pub hold_station_k: f32,
    /// (post_stay_k) 1 = a leader who leads from the front stays with the body he is with while it is
    /// still in the fight (of his post, not fleeing, and for a mounted commander posted with horse,
    /// horse): he does not ride over to whichever body of his post is nearest the enemy each time
    /// that changes. A lord fought among his own household (WP II.17-18: William with his own
    /// knights, three horses killed under him), and chief_shield_k's share s = ln(1 - P_w) /
    /// ln(1 - P_f) is calibrated against P_f, the per-battle death chance of one front-rank file
    /// (one body's front band, ~20% dead in a winning army: Krentz, GRBS 26, 1985; leader_risk.md 2-3).
    /// Moving to the body nearest the enemy every tick summed the front-band losses of every body
    /// he passed through: Hastings seed 1, William was with 13 knight bodies by 10:47 and his
    /// unshielded hazard (sum of their front-band loss fractions) reached ~2.2 against the law's
    /// -ln(1 - 0.27) = 0.31 for a whole battle; killed in 8 of 24 seeds, the Norman army breaking
    /// within 35 min each time. He goes to the nearest body again once his is out of the fight
    /// (routing, broken, gone). 0 = old.
    /// Default 1 (gate on 6b2794d, seeds 1-24: 15 x 24 +2.9, thr 16; Hastings 66.8 -> 70.0, William lives
    /// 16 -> 24 of 24; inv 0 on 15 x 1-4; realism and formation audits within noise; circ_hastings_report.md).
    pub post_stay_k: f32,
    /// (router_geo_k) 1 = router_pass_k's share is the part of the friend's ground the fugitives
    /// stand on: the area common to the two footprints over the friend's footprint (Obb overlap_area),
    /// x the same crowd factor. The old share, (router width / friend width) x (overlap depth / friend
    /// depth), assumes fugitives entering through the front or rear across the whole lane of their own
    /// width; a body that breaks beside a friend in a continuous line and swings or drifts a few
    /// metres into its END was counted as if it had crossed every file of the friend to that depth.
    /// Hastings (post_stay_k 1, seed 4): Fyrd (eastern shires) 5 routed 4 m inside the flank of its
    /// neighbour E6 (44.5 m wide, 8 ranks); the old share 0.43 held E6's cohesion at 0.58 from 0.96
    /// in one tick, where the files so entered are 4 m of 44.5 (share ~0.09). Same sources as
    /// router_pass_k: fugitives disorder the files they stand among (Xen. Hell. 6.4.13, Froissart on
    /// Crecy). Over Hastings seeds 1-8 (post_stay_k 1) the old share took 56.7 cohesion units in pass-through
    /// hits, the area share 4.0. Hastings 24 seeds: 66.8 -> 66.0 (post_stay_k 1: 70.0 -> 69.6), within
    /// noise (circ_hastings_report.md, Deep pass 5). 0 = old.
    /// 2 = also the ground newly entered each tick (the router's box swept back over its step, less the
    /// ground it stood on at the start) comes off the friend's cohesion: a crowd on the move breaks up
    /// every file it runs through, not only those it stands among at the end of the tick, so a passage
    /// disorders the files crossed over the whole passage (subtractive; recovery acts between). Leuctra
    /// seed 1: the beaten Lacedaemonian horse (124 x 12 m) ran along through the Spartiates' 52 m front
    /// (Xen. Hell. 6.4.13); level 1 counted only the 12 m slab it stood on each tick (share 0.16-0.19,
    /// cohesion floor 0.81) where the old share had 0.71 (circ_hastings_report.md, Build-it-right pass).
    /// Both steps are measured from their positions at the start of this tick, after both have moved.
    /// Reading a later friend's previous velocity made the loss depend on body order (router_sweep.rs).
    /// The step is the router's motion relative to the friend. A formed body that
    /// walks into its own standing fugitives enters their ground as surely as fugitives running into
    /// it. Agincourt: the French main battle came up into the press of the beaten van, "the living
    /// fell on top of the dead" (Gesta Henrici Quinti, via Curry 2000 p.37 [S]; Monstrelet [V]: the
    /// press so thick that only the front rank could raise their arms). The fugitives there stand held
    /// at their friends' face (clear_step `solid`, step 0 for 15 min, s3), so level 1 charged a
    /// 1-2 m corner (share 0.005-0.02) and router-only sweep nothing (audit/agincourt_geo_report.md).
    /// Default 2 (2026-12-11): Agincourt 8 seeds 75.7 -> 79.8 (English 3 -> 6 of 8), Hastings 68.2 -> 68.5;
    /// 15 x 2 mean 77.0 -> 77.4, inv 0.
    pub router_geo_k: f32,
    /// (cmarch_room_k) 1 = a foot body countermarching by files (face_k: facing about more than a right
    /// angle on the march) takes the new front at once only where its turned box enters no formed body
    /// it is clear of (`turn_room`); where it would, the files reverse exactly (the front + 180 deg: the
    /// same ground, Asclepiodotus 10, the exeligmos turns the files about in their own ground) and the
    /// rest of the turn is the ordinary wheel, which keeps off formed bodies. 0 = old: the box turned to
    /// any bearing at once, sweeping its corners through men standing there. Waterloo s2 (router_geo_k
    /// 1): 25e & 45e Ligne (column), 76.6 m wide, countermarched 163.7 -> -44.6 deg (151.7 deg) beside
    /// the 42nd Black Watch at t 18272 and stood 8.3 m inside it (enemy_in 46, onset lattice+turn).
    pub cmarch_room_k: f32,
    /// (lead_size_k) 1 = a subordinate leader's loss (killed, fled or wounded; not the
    /// commander-in-chief) takes the size morale_cohesion.md 9.1 gives, under the leader_news_k
    /// delivery: "Leader killed or wounded: cohesion drop 0.10, and an immediate morale loss of 0.05"
    /// (to which news_shock applies x (1.3 - 0.6 q) as before). The old size, the caller's shock
    /// (0.15 killed, 0.25 fled, 0.05 wounded) on morale and 0.4 x that on cohesion, carries no source
    /// (leader_lost_shock's own note; BATTLE_TODO). Hastings: Leofwine's death took E6 from morale
    /// 0.76 to 0.60 in one tick (deep pass 4). Hastings 24 seeds: 66.8 -> 64.4 (post_stay_k 1: 70.0 ->
    /// 68.8; with router_geo_k 67.2 and 70.4), within noise (circ_hastings_report.md, Deep pass 5). 0 = old.
    pub lead_size_k: f32,
    /// (lead_harness_k) The leader-risk rule's armour factor (his own armour against the blow that
    /// would wound a man of his body, by the engine's penetration law) is read only when the hit
    /// carries a penetration, and only apply_hit sets one: every hand-to-hand loss (the melee pair,
    /// the press, the impact) reached the rule with none, so a leader in the front rank died at the
    /// rate of his front-rank men whatever his harness.
    /// 1 = those losses carry the melee penetration of the hardest-hitting formed enemy in contact
    /// with the body (the same unit_types melee_pen apply_hit reads).
    /// 2 = also, his own armour is the best protection of any unit type in his army, not only of
    /// the bodies he commands. The rule's own note: "A commander wore the best harness his army
    /// had" (Plut. Alex. 32; Henry V and his lords in the men-at-arms' plate at Agincourt). Read over
    /// his own command, a subordinate leading levy was armoured as his levy: Hastings' earls Gyrth
    /// and Leofwine, commanding only the shire fyrd, stood in the front rank with no mail
    /// (fyrd_shire armour_cover 0), where the mailed English were the household men (Abels [V]:
    /// 'only men of substance would have been able to afford mail shirts'), and the Bayeux Tapestry
    /// shows both brothers in hauberks at their death ('Hic ceciderunt Lewine et Gyrd fratres
    /// Haroldi regis' [S]). Hastings (candidate set, seed 1): Leofwine wounded 10:22 and killed
    /// 10:26, in the first half hour of his wing's contact; the window is 13:00-17:30
    /// (circ_hastings_report.md, Deep pass 6). 0 = old.
    pub lead_harness_k: f32,
    /// (slope_phys_k) 1 = the ground's slope acts on the melee as the physics of a file pushing on a
    /// grade: the shove x max(0, 1 + (65 kg + load) g sin(theta) / 457 N) (Fruin's leaning
    /// push a man, the depth_phys_k figure; horse taken at the man's ratio, no figure), the blows unscaled (no source sizes them). Old: blows and
    /// shove both x (1 + 2 dz/dist) clamped 0.7-1.3, no source (constants_audit X-14). Hastings on the
    /// lidar ground, seed 1: the first contacts on the west wing struck at the clamp, fyrd 1.3 against
    /// Bretons 0.7 (a 1.86 ratio in kills), where a 10% grade moves a 80 kg man's push by 17%
    /// (combat.rs melee_slope; circ_hastings_report.md, Build-it-right pass). 0 = old.
    pub slope_phys_k: f32,
    /// (horse_doctrine_k, circ_waterloo_report.md) 1 = formed cavalry keeps its shock style under
    /// an infantry `fire` or `fire_then_charge` doctrine. At Cowpens the latter held the 17th until
    /// it fired the infantry's volley. An explicit order style still wins. The 1815 British preset's own note is
    /// the infantry's ('two-deep line ... a close volley then the bayonet, squares against cavalry'),
    /// yet it put every Anglo-Allied and Prussian regiment of horse at Waterloo (32 bodies, 12,910
    /// men) into the fire style: the heavies rode up and never charged, the hussars sat at 150 m
    /// firing carbines for an hour. Siborne 1848 [V]: carbines were the skirmishers' and the
    /// receiving side's ('a cloud of Skirmishers ... with their carbines and pistols', p. 466; the
    /// Guard Dragoons 'received them with a tolerably effective carbine fire from their rear ranks;
    /// but the former charged home', p. 551); the Prussian hussars 'moved through the intervals of
    /// the Infantry, and formed up in front ... then advanced ... and drove back the French
    /// Chasseurs. (p. 494). 0 = old: the doctrine's style applies to horse as to foot.
    pub horse_doctrine_k: f32,
    /// (horse_lane_k, circ_waterloo_report.md) 1 = formed foot opens lanes for its own horse going in
    /// to the charge: the horse passes through the foot's ground as in a passage of lines, and does
    /// not wait behind it for the way to clear (charge_screen_k). Siborne 1848 p. 414 [V]: the Union
    /// Brigade 'passed through [Pack's infantry] as well, and as quickly as it could: in some
    /// instances intervals were made for the Dragoons by the wheeling of companies; in others, by
    /// that of subdivisions or of sections'; p. 494, the Prussian hussars 'moved through the
    /// intervals of the Infantry'. 0 = old: friendly foot is solid to its own charging horse.
    pub horse_lane_k: f32,
    /// (line_cover_k) 1 = a `line` map feature (wall, hedge, road, stream) paints every grid cell
    /// its centreline passes through (Amanatides & Woo 1987), as well as the cells whose centres
    /// lie within half its width. 0 = old: only the centre test, so a line narrower than a cell
    /// painted nothing where it ran along a cell boundary (Hougoumont's garden east wall at
    /// x 2890 on the 10 m Waterloo grid, circ_waterloo_report.md) and left gaps on a slant.
    pub line_cover_k: f32,
    /// (loophole_k) 1 = a `loopholed` wall (a terrain type's flag) is fired through by a body whose
    /// centre stands within 15 m of it (a battalion in line2 lining the wall, its centre a few metres
    /// behind the masonry; 1.5 cells of a 10 m map), and the enemy fires back at the loopholes: the
    /// line of sight ignores the wall within that reach of either end, and a target within the reach
    /// takes the wall's cover against fire and artillery. Siborne 1848 [V]: at Hougoumont 'the Garden
    /// Walls were pierced with numerous loopholes; and ... platforms ... raised' (p. 344); 'a deadly
    /// fire bursting forth from the loop holes and platforms along the Garden Wall' (p. 380); French
    /// in the Great Orchard had 'their Left Flank ... exposed to a severe fire from the troops lining
    /// the eastern Garden Wall' (p. 434). 0 = old: a wall that blocks sight blocks it for its
    /// defenders too. The 15 m reach is [U].
    pub loophole_k: f32,
    /// (los_own_k) 1 = the line of sight skips the cover of the viewer's or target's own ground type
    /// only along the run of it next to each end (the wood or village the man stands in); a second
    /// patch of the same type further along the line screens as any other does. 0 = old: the type
    /// was skipped along the whole line, so a man in any wood saw through every other wood (and a
    /// body in a village through every village) of that type: at Waterloo Bulow's men in the Bois de
    /// Paris saw Lobau's through the Frischermont and Smohain woods. The skip exists so that a man at
    /// the edge of a wood sees out of it; nothing in it needs the type skipped beyond his own feature.
    /// Default 1 (los_own_report.md: 15 battles x 24 seeds -0.3, 13 bit-identical; inv 0).
    pub los_own_k: f32,
    /// (footing_k) 1 = the footing of wet soft ground (docs/research/land_cover.md): (a) the map's
    /// `ground` zones set the local wetness (the weather's ground wetness x the zone's factor:
    /// Siborne 1848 p. 492 [V], the Lasne plateau 'comparatively dry and firm'; Houssaye 1900 bk III
    /// ch. IV.i [V], 'the miry and rain-drenched bottoms'), read by the movement cost, the walking
    /// energetics and the ricochet; (b) wet soft ground disorders a moving body as a bog does, its disorder rate
    /// rising to the library marsh's by wetness x mud_sens, as its walking cost rises to the bog's
    /// 1.8 (terrain.rs disorder_at). Standing still on it costs no order (the re-dressing cap is
    /// unchanged). 0 = old: one wetness for the field; wet ground slows but never disorders.
    pub footing_k: f32,
    /// (reached_k) 1 = the scenario condition `reached {command, frac}`: the share of the command's
    /// men whose bodies stand at the destination of its current move or withdraw order. 0 = old: it
    /// reads as `withdrawing` (the share still on the way). Cowpens: Howard's line faced about when it
    /// had retired to the point chosen (Howard, ~100 yd; NPS; Babits, A Devil of a Whipping, 1998).
    /// Default 1 (command2_report.md).
    pub reached_k: f32,
    /// (relief_iv_k) 1 = a relieving body comes up into the interval beside the body it relieves, at
    /// its line, and only then does the beaten body retire straight back through the gap the
    /// reliever left; a reliever standing in the same file side-steps first behind the interval
    /// (via). No passage through each other's file. Livy 8.8.9-12; Polybius 15.9.7 and 18.30.6-8;
    /// Sabin, JRS 90 (2000) p. 15-16 ("up smoothly into the intervals"); Caesar BC 3.93-94. 0 = old.
    /// Default 1 (command2_report.md).
    pub relief_iv_k: f32,
    /// (cutoff_k) 1 = broken men with no way out surrender: a broken body whose every way of flight
    /// is barred by formed enemy bodies within the distance it could cover before they close (cut
    /// off and surrounded) lays down its arms when the enemy comes up, and is taken alive (Caesar BC
    /// 3.97-98; Polybius 3.117.8-11; Herodotus 7.233). Broken foot only. 0 = old (only the body's own line
    /// of flight). Default 1 (command2_report.md).
    pub cutoff_k: f32,
    /// (close_fix_k) bits, two faults of close_k. 1 = a gap whose body has left the field
    /// altogether (routed off the map, destroyed, surrendered, marched off) is closed too: the test
    /// for "a body drawn up in the gap has gone" looked only at bodies still on the field (the
    /// grid), so such a gap stayed open for the rest of the day (Hastings s1-4, Fyrd (western
    /// shires) 4/6). 2 = a body closing its interval keeps closing until it is up (Moving): the
    /// next tick's check called the closing off because the body was not yet at its goal, so it
    /// closed in one-tick hops, Idle every other tick (not adopted: audit holes and overlap no
    /// better at 8 seeds). Sources as close_k. Default 1 (holes_drift_report.md). 0 = old.
    pub close_fix_k: f32,
    /// (sup_hold_k) 1 = a body advancing on its objective with no enemy within reach, held up by a
    /// formed friend of its side standing across its way (a support behind its front line: the
    /// principes behind the hastati, Livy 8.8.9-10; at Zama the principes "brought up their ranks
    /// to assist", Polybius 15.13.7; line_relief.md), halts at its station behind it -- its support
    /// gap, else touching -- and stands (Idle, not marching) until the friend goes on or the way is
    /// clear; it is Moving only while it actually closes up or follows. Its act is Moving only beyond the march's own arrival tolerance (3 m), as a body
    /// on a hold order (hold_march_k). 0 = old ('Moving' at 0 m/s behind the friend for hours:
    /// Zama s1, Principes E 3-12, 16% of fighting body-minutes; Idle while still marching 15 m).
    pub sup_hold_k: f32,
    /// (sup_cycle_k) 1 = a body does not halt behind a friend whose own hold leads, friend behind
    /// friend, back to itself: each body of a ring of three or more, piled where their ways cross,
    /// stood 'behind' the next and the ring stood for good (Austerlitz on the real ground, seed 1:
    /// Azov 2/2 behind Kursk Garrison 1/2 behind Viatka 1/2 behind Azov 2/2, Idle 08:10-09:05
    /// while their column was ordered on to Sokolnitz). A body cannot be behind a body that is
    /// behind it; the first of the ring to look marches on and the rest follow. 0 = old.
    /// 2 = also: a body advancing on its objective held behind a standing friend short of a waypoint
    /// that friend, or one it in turn stands behind, stands on (within its own half-diagonal) passes
    /// the waypoint where it stands and marches on its next leg, as a waypoint held up by friends is
    /// passed within its own half-diagonal (via_reach_k) (Thermopylae s3, obj_done_k 5 + sup pair:
    /// Immortals (flank column) 2 and 3 stood 11:10 to dark short of a waypoint Immortals 4 and 8
    /// stood on at their own goals, 550 m from their own goals, facing away from their line).
    pub sup_cycle_k: f32,
    /// (sup_mutual_k) 1 = a body does not halt behind a friend (sup_hold_k, march_hold_k) when that
    /// friend is itself marching and the body stands across the friend's own way (to the next point
    /// of its route, else its waypoint, else its goal): it is before that friend, not behind it, and
    /// "a body cannot be behind a body that is behind it" (sup_cycle_k) holds for a friend held by
    /// its march as for one held by a halt. It marches on and the march's own side-step and oblique
    /// take it past. 0 = old: the pair stood for good (Marathon s1 with keep_dress_k 1: Athenian
    /// left 1-2 Idle behind the centre's taxis 1 at (2035,915) 08:46-09:58 while that taxis, routed
    /// round the marsh by path_k through (2070,1010), stood 'Moving' blocked by them).
    /// 2 = also: a body halted behind a friend (sup_hold_k, march_hold_k) within half its own diagonal
    /// of its goal, its way there done, is on its station, as a march held there arrives (movement.rs
    /// held_at): it faces as the friend it stands by faces, not along the way it came. 1 = old: it kept
    /// its march axis for good (Hydaspes s3, sup pair: Antigenes' taxis 1, 26 m short of its place
    /// beside taxis 2, faced -11 from 10:20 to dark while its line faced 180; realism idle_off).
    pub sup_mutual_k: f32,
    /// (sup_line_k) 1 = sup_hold_k's halt on the attack march only behind the line it supports: a
    /// formed friend of its own command, or one drawn up ahead of it (deployed_ahead: the line in
    /// front, Livy 8.8.9-10). Any other formed friend standing across its way -- another command's
    /// body at its own post -- is a body to march round, as a marching column does (the oblique and
    /// the side-step, movement.rs), and only once the way round has been tried and found shut for
    /// half a minute does it halt behind it (march_hold_k). 0 = old: it halted at once behind any
    /// friend and stood there while that friend stood (Austerlitz s1, Perm Musketeers 1/2 behind
    /// the Pavlograd Hussars, Idle 08:02-13:16; Waterloo s1, 1er Leger 1/2 behind the 6e Lanciers,
    /// 11:42-14:28; formation_audit_report.md).
    pub sup_line_k: f32,
    /// (sup_pass_k) 1 = with sup_line_k, a body of another command standing at its post under a hold
    /// order is not the line a body on the attack march supports, even when it was drawn up ahead of
    /// it: a line that will not go forward is passed, through its intervals or round its flank, as the
    /// second line passes the first (Règlement concernant l'exercice et les manoeuvres de l'infanterie,
    /// 1 Aug 1791, titre V, 'passage des lignes'; Livy 8.8.9-12, the principes and triarii coming up
    /// through the intervals of the lines before them). The support stands only behind the line that
    /// goes on with it: its own command, or a line ahead that is itself attacking or marching.
    /// Default 1 (idle_target_report.md). 0 = old: it stood behind any friend drawn up ahead of it, for as long as that friend held
    /// (Waterloo s1, 1er Leger 1/2-2/2 behind Pire's 6e Lanciers on hold, 380 m short of its goal,
    /// 479 body-min each; Cynoscephalae s1, Legio I triarii behind the tribune's principes on hold;
    /// idle_target_report.md).
    pub sup_pass_k: f32,
    /// (keep_arr_k) 1 = a command's order with deploy 'keep' (keep the current arrangement, moved and
    /// turned as a whole) keeps the arrangement its bodies stood in when the order was given: each
    /// body's place across and along the order's front is fixed at the first issue and carried to the
    /// new aim point at every retarget of an attack on a named enemy (command.rs distribute), as the
    /// aim offset already is (aim_k). 0 = old: the arrangement was re-read from where the bodies stood
    /// at each retarget (every 90 s), so while part of the command was held in a fight short of the
    /// target the centroid lagged and each free body's station moved on by the whole lag, again at
    /// each retarget, without bound (Leuctra s1: allied hoplites 1 sent against the refused Boeotian
    /// wing marched from y 1022 to 509, 450 m beyond that wing, 13:30-13:46, while allied hoplites
    /// 6-7 were held on the Theban column's flank; circ_leuctra_report.md 13).
    pub keep_arr_k: f32,
    /// (keep_dress_k) 1 = a command's order with deploy 'keep' does not keep a pile: bodies of the
    /// command that stand across one another (their fronts overlapping across the order's front, and
    /// within two of their own depths + 5 m of each other along it: in each other's ranks, not a
    /// second line at a support gap) are dressed out side by side into line, each beside the one
    /// before it at the 3 m dressing tolerance (line_dressing.md), the line's centre kept, before the
    /// arrangement is carried to the aim point (command.rs distribute). Taxeis that have converged on
    /// one enemy in the pursuit and the wheel re-form their line before going on: after the wings won,
    /// the Athenians "drew the two wings together" and then fought the centre (Hdt 6.113 [S],
    /// synagagontes ta kerea); a phalanx re-forms its ranks before it advances again (Xen. Anab.
    /// 1.10.10 [S]: the Greeks re-formed their line, "anaptyxantes", before the second advance). 0 = old:
    /// the pile was carried as the arrangement, so its slots lay within metres of one another and the
    /// bodies queued behind each other in sup_hold (Marathon s1 08:46-09:46: Plataeans and Athenian
    /// left 2-4 Idle behind friends with slots 2567-2588,840-867; formation FAR 0.162).
    /// Only on the order's issue (not at its retargets: a line pressed together in a fight re-dressed
    /// every 90 s turned Cynoscephalae, 4 seeds 81.5 -> 73.7), among bodies not fighting, and only
    /// footprints that overlap along the front as well as across it (a march column is kept).
    pub keep_dress_k: f32,
    /// (refuge_safe_k) 1 = a side's (or command's) refuge that is a camp to hold (not ships to board)
    /// protects those who reach it: fugitives inside it stop there, re-form while the enemy is not
    /// on them, and do not give themselves up as cut off (morale.rs surrender_phase); pursuers,
    /// following up or riding down a broken army, do not go in after them; and a broken army's
    /// general retreat falls back on it instead of 3,000 m along the retreat bearing. Xen. Hell.
    /// 6.4.14 [V]: the Lacedaemonians crossed the trench before their camp and grounded arms at the
    /// spot from which they had set forth, and the Thebans did not attack it (6.4.15: the truce);
    /// Caesar BC 3.94-95 [S]: Pompey's men fled into their camp, taken only when Caesar urged his
    /// men on (a new order). 0 = old: a refuge was only where fugitives ran (Leuctra with the camp
    /// as refuge: column and Band followed into it and twelve bodies surrendered as cut off at
    /// 14:40-14:53, s6; circ_leuctra_report.md 13.4).
    /// Default 1 (2026-12-09): micro test refuge_safe.rs; 15 x 2 seeds +0.17, only Hydaspes moves
    /// (+2.6: the Indian left horse's refuge at its elephants, Arrian 5.17.2), inv 0.
    pub refuge_safe_k: f32,
    /// (obj_taken_k) 1 = a command whose attack on a place is done (every fighting body on its goal,
    /// standing, no enemy within its engagement reach), the plan having nothing more for it, is sent on
    /// by its commander -- when his own order is to attack -- against the nearest enemy still in the
    /// field within the 1500 m the leader's initiative looks, by courier (command.rs leader_ai). An
    /// attack is "advance on target and engage until it breaks" (OrderKind::Attack). 0 = old: it stood
    /// on the empty objective (Austerlitz s1, Valhubert's and Beker's brigades 09:32-14:00 with the
    /// fight 1.5 km off; formation_audit_report.md).
    /// 2 = also when the commander who gave that attack order holds himself: the attack is his
    /// order to engage, not his own posture (Xerxes watched from his seat and sent division after
    /// division in, Hdt 7.212 [S]; the Persian archers' attack on the place 1450,356 at Thermopylae
    /// stood 430-510 m from the Greeks still fighting, 10:12-11:32 s1, because the root command's
    /// own order is Hold; respite_report.md).
    pub obj_taken_k: f32,
    /// (obj_done_k) 1 = obj_taken_k's test of a place taken, for a command whose bodies went on after
    /// the enemy broke: a body gone off from the place (pursuing, or charging or fighting farther than its
    /// engagement reach from its own place) neither holds the rest nor counts among them, and one standing
    /// behind a friend on its way (sup_hold) with no enemy in reach counts as on its goal. 0 = old: one
    /// skirmisher chasing fugitives 1.7 km off, or a maniple halted behind another, kept a whole command on
    /// an empty objective (Pydna s1 with footing_k: Ala dextra and Legio I, 16:20-17:00, every standing body
    /// on its place or behind one, 0.5-1.1 km from the last formed phalanx bodies; formation FAR .025 -> .162).
    /// With obj_taken_k 2, a parent command with no commander of its own (a grouping, as Pydna's
    /// 'rom_main') is commanded by the nearest command above it that has one (there Paullus): 0 = old,
    /// such a command was never sent on (no leader to send it).
    /// 2 = also: an attack on an enemy command none of whose bodies still stands in the field (all
    /// broken, fled or gone) is done as a place taken is: sent on against the nearest enemy within the
    /// commander's 1500 m look, or, with none, holds its ground (Pydna s3, footing_k: Ala dextra Idle
    /// under 'Attack Agema' 16:45 to dark with every Macedonian foot body broken).
    /// 3 = also: an attack on a place with no enemy still fighting within the commander's 1500 m look
    /// ends the same way (taken, it holds its ground); then fugitives and the surrendered within a body's
    /// reach do not veto the place taken, and a body still at blows near its place neither holds the rest
    /// nor counts. At 3 the test counts an Idle body as on its goal within the diagonal of its own
    /// footprint (front by depth), not a fixed 60 m (Pydna s1 with sup_mutual_k + sup_cycle_k: Legio I on
    /// 'Attack 2133,2795' 16:15-17:15, no Macedonian body unbroken from 16:35, every standing maniple
    /// with a surrendered body within its 300 m reach).
    /// 4 = also: the commander sends a command on only against an enemy body no friend is already
    /// fighting (not itself at blows, firing or in a lull, and no friend charging, firing at or fighting
    /// it); with every enemy within his 1500 m look so engaged, the command holds the ground it took.
    /// And any attack on an enemy command goes at the part of it before the attacker: the centre of
    /// that command's fighting bodies within the engagement reach of its body nearest the attacker's
    /// centre, not the centre of the whole command (for one scattered over the field, empty ground
    /// past the fights of others: Austerlitz s1, Valhubert's and Beker's brigades at 10:05).
    /// And with the attack on a place clear, a body halted behind a friend (sup_hold) counts as on its
    /// goal though a waypoint of its way is still ahead (Cannae s1 with the sup pair: Gauls E front 9).
    /// 5 = as 4, but the near-part aim only for a command its commander sent on after it took its
    /// objective, against the enemy he sent it against (a side table of such marks, cleared by any other
    /// order): an attack ordered on a whole enemy command goes at its centre as at 3 (Cynoscephalae,
    /// obj_done_k 4 vs 3, seeds 0-3: 81.5 -> 68.0, mac_breaks .97 -> .44, the Roman army broke in 3 of 4).
    /// 3 = old: the nearest enemy body, engaged or not, so a command sent on marched across the field
    /// past the fights of others to join one (obj_done_k 3, Austerlitz s1-4: face body-snapshots of
    /// commands sent on 990 -> 2239 of a 4008 -> 5429 total vs 0; 'Moving under Attack, nearest enemy
    /// at blows with someone else' 343 -> 676).
    /// 6 = as 5, and a command whose place is taken does not hold (no enemy left before it, the enemy it
    /// was sent against gone, or every enemy near engaged with friends) while a beaten enemy body still
    /// in flight (routing or broken, not surrendered) is within 120 m of one of its bodies (the reach at
    /// which a body is tempted after routers): it takes the fugitives at hand first (Austerlitz s1-4 at 5:
    /// St-Hilaire's brigades held 12:28-13:10 beside the broken 3rd Column and stood to dark).
    pub obj_done_k: f32,
    /// (obj_next_k) 1 = a command whose objective is taken goes on to the next task unless an attested
    /// order holds it there; silence in the sources is not an order (WORKFLOW.md). Three changes to
    /// obj_taken_k / obj_done_k, all in command.rs leader_ai:
    /// (a) with every enemy within the commander's 1500 m look already engaged with friends, he sends it on
    ///     against the nearest of those engaged enemies (near-part aim, obj_done_k 5), to strike that fight's
    ///     flank or feed it, instead of holding it on the taken ground: "march to the guns". Soult's corps,
    ///     having taken the Pratzen, wheeled south onto the flank and rear of the Allied left already
    ///     fighting Davout (Duffy, Austerlitz 1805, 1977, pp. 130-140; Goetz, 1805: Austerlitz, 2005,
    ///     ch. 11; 30th Bulletin of the Grande Armee, 3 Dec 1805).
    /// (b) an order still to come in the scripted plan for it or a superior does not hold it on the taken
    ///     ground. Once sent, a surviving courier or a newer order being passed down the chain takes
    ///     precedence over a follow-up (Morand at 12:38, switch_debug_movement_report.md). The unit
    ///     continues its current task until receipt. plan_waits still governs leaders with no order or a hold.
    /// (c) a command with no commander of its own (a corps' or column's guns) is sent on by the nearest
    ///     commander above it, as obj_done_k does for a grouping parent: Soult "rushed his guns up behind
    ///     the infantry" and they followed it (Duffy p. 130); the batteries stood on their first place 3-5 h.
    /// 0 = old (Austerlitz s1, obj_done_k 6: 8.3k body-min 'at_objective' idle 09:00-13:50 -- Drouet and
    /// Rivaud on Bernadotte's first place 09:36-12:20 waiting for his 12:20 order, Thiebault and Morand on
    /// the Pratzen waiting for a conditional order, eight leaderless batteries never sent on).
    pub obj_next_k: f32,
    /// (march_hold_k) 1 = the sup_hold_k halt extended from the attack march to every formed body
    /// marching under a move, withdraw or hold order (a body led back to its station, a recoil
    /// after a charge): held up by a formed friend standing across its way, it halts behind it and
    /// stands, Idle and dressed on its order's front, until the friend goes on or the way is clear.
    /// A recoil's place is no place on the ground but "back behind the supports" (combat.rs: the
    /// refused charge falls back 300 m): halted behind a friend it is there, and re-forms as on
    /// arriving (recoil_t). 0 = old (Waterloo s6: 2e Cuirassiers and 1er/2e Carabiniers 'Moving' at
    /// 0 m/s, facing the rear, 17:34-19:53 within 80 m of their recoil goal; 2nd Light KGL coys 1/4
    /// side-stepping left and right on the spot for 4 h, 80-120 m short of their station; facing_report.md 8).
    /// 2 = also: the hold is timed by the way the body actually made toward its destination since it was
    /// first held (a tenth of its pace over the hold), not by the step it proposed in a tick, which the
    /// overlap resolve can undo after the move; and halted behind a friend of its own command standing on
    /// its own place, with its own place within the two bodies' half-diagonals of that friend, it takes its
    /// station where it stands and faces as the friend faces (Agincourt s4 with obj_done_k 5 + sup pair: the
    /// right wedge's 1 and 3, sent by a 'keep' move to places 21-31 m behind wedge 2's, pushed 0.54 m a tick
    /// into wedge 2 and were put back each tick, 'Moving' 31-46 m short facing about from 12:40 to dark).
    pub march_hold_k: f32,
    /// (step_room_k) 1 = the march's blocked-step logic uses the step's own room test (phys.rs
    /// displace: collide_len swept along the path, ground_len at the footprint) where clear_step
    /// (the footprint at the step's end) and the centre's look ahead found the way clear: a body
    /// whose last step made no way and is stopped by a formed friend is held up by it (the oblique,
    /// the side-step, sup_hold_k/march_hold_k, barred_k), and one held off a wall by its ranks
    /// slides round it as the centre does round an impassable cell; every way round is checked by
    /// the same test. 0 = old: the step stood at 0 m/s, 'Moving' or 'Charging', every path check
    /// clear (Austerlitz s1 5e Chasseurs 3.6 h against the corner of Walther's dragoons; Waterloo
    /// s6 9e Cuirassiers 3.6 h against La Haye Sainte's buildings, 2/2nd Coldstream at
    /// Hougoumont's wall; stuck_report.md).
    pub step_room_k: f32,
    /// (barred_hold_k) 1 = barred_k's (b) as it was meant, for a charge held up by its own side:
    /// the friend before its front exempts it only when it presses on it (press_friend: close-order
    /// foot behind a friend in hand contact), not a friend that stands or is held up itself; held
    /// counts the way made toward the enemy body over the whole hold (under a tenth of its pace,
    /// sup_hold_k's standing), after the face before its front, the oblique and the side-step were
    /// tried, so a face there no longer keeps it in the charge; and horse is included, whose own
    /// rules (refusal, wall_walk_k, the recoil from a static melee) end only a charge that reaches
    /// the enemy. 0 = old: bodies stood 'Charging' at 0 m/s for hours behind a friend held at
    /// Hougoumont's wall (Waterloo s6, 2e Ligne 2/2 3.7 h, exempted both by friend_ahead and by the
    /// face), and horse behind its own squadrons (Waterloo s2 Guard Lancers 1.9 h; stuck_report.md).
    /// Needs barred_k.
    pub barred_hold_k: f32,
    /// (cav_about_k) 1 = a ranked body of horse at the halt more than a right angle off its front
    /// faces about by threes (each three of each rank wheels about on its middle man within its own
    /// ground: the squadron is told off "Ranks by three's ... calculated for the retreat of the
    /// squadron, by each rank independently wheeling to the right about by three's", p. 3; the word
    /// "Three's about Wheel!", p. 38; "the middle man of each three will turn on his horse's fore
    /// feet, and of the other two, one will rein back, and the other moves forward", p. 52:
    /// Instructions and Regulations for the Formations and Movements of the Cavalry, 3rd ed. 1799
    /// (Horse Guards, 17 June 1796) [V]; the same drill by fours in Cooper, Concise System of
    /// Instructions, Part II [S]; the French an XIII ordonnance's wording not read [U]), as foot
    /// faces about man by man (front_k). A wedge does not (it has no threes). 0 = old: horse at the halt
    /// could only wheel, which friends at its flanks bar (line_room_k), and it kept the facing of its
    /// flight or recoil for hours (Waterloo s6: Royal Horse Guards rallied by 16:30 facing -25 deg,
    /// its front -142, till the end; facing_report.md 8).
    pub cav_about_k: f32,
    /// (line_keep_k) 1 = front_threat ignores an enemy that stands across the front of a formed
    /// friend abutting this body (gap < 5 m) and facing as its standing front: the neighbour in
    /// line meets it (Thuc. 5.71.1; Asclepiodotus 10; Strategikon 12.B.16). 0 = old (a block in a
    /// held line turned 50-70 deg toward the enemy fighting its neighbour and was struck in the
    /// rear by the enemy in front of it: Hastings s1, Fyrd W5, morale 0.90 -> 0.24 in 6 min with
    /// no man lost; early_break_report.md 1a).
    pub line_keep_k: f32,
    /// (press_once_k) 1 = in the push, the body's cohesion counts once on each part of the weight:
    /// the front band's own shove by its fighting order (fighting_order), the rear ranks' weight by
    /// how far the files are still closed (files_intact, in the depth law), added, instead of the
    /// rear ranks' weight being multiplied by both. 0 = old (pressure x fighting_order x
    /// (1 + depth x files_intact): a cramped maniple's pressure fell with the square of its order,
    /// the push magnitude rose and its cohesion ran 1 -> 0 in 6 min, Cannae s1 Hastati L 10).
    pub press_once_k: f32,
    /// (rout_shock_k) 1 = the one-time shock of seeing friends rout is the increment in the share
    /// of what the witness sees that has broken, f(S) = min(4 S, 2) with S fading over
    /// demor_decay_s (the form of reserve_shock and army_news), so a line breaking piece by piece
    /// costs a witness what it would cost broken at once (morale_cohesion.md 5: a one-time hit of
    /// 0.05-0.10, saturating), and it is logged with the contagion drain. 0 = old (each rout a full
    /// fresh shock, summed over neighbours without sharing, and not in the drain tables).
    pub rout_shock_k: f32,
    /// (breach_once_k) 1 = the morale shock of the line being broken through is taken once per
    /// breach: a body whose files are still open (cohesion < 0.35, the breach test's own threshold)
    /// takes no new shock when the same breach is detected again after the 60 s breach state lapses;
    /// the shock re-arms when its files close again (cohesion >= 0.35). While the enemy is inside,
    /// the continuing harm is the flank state the breach sets (flank_harm: x2 on the harm, du
    /// Picq's turned flank, morale_cohesion.md 3), and the fear front-loaded, as for surprise
    /// (morale_cohesion.md 3: x1.5-2 for the first 2-3 minutes only). 2 = once and sized as the
    /// one-time morale hit of the same section (5 and its summary: 0.07, m_contagion_shock) x
    /// (1.3 - 0.6 q) in place of the unsourced 0.12 (rates_audit X28). 0 = old (-0.12 x sens again
    /// every 60 s while the breach condition holds: Cannae s2 maniples broke on four of them at
    /// 1-2% losses, breach 55-66% of their pre-break drain, contagion_report.md).
    /// Adopted (default 2): contagion_report.md 4.
    pub breach_once_k: f32,
    /// (push_order_k) 1 = a body of foot losing the shove while it cannot give ground loses its
    /// order through its compression alone: the ground it cannot give closes up the slack between
    /// its ranks (`packed`, press_k; compression_crush.md 4), which already takes the share of men
    /// able to strike and ward, the wounded's escape and the crush; no further flat cohesion loss
    /// of push_coh 0.3/min x imbalance (unsourced, rates_audit F7 "PROVISIONAL") is taken for the
    /// same compression (modeling_principles 3). Close order held for hours under the shove: lines
    /// stood at a safety distance with brief flurries and stepped back to re-impose it (Sabin, JRS
    /// 90, 2000, pp. 4-7, 14-15); the break came from a breach, a shock or the accumulation of
    /// casualties and fatigue, not from order melting in minutes. Horse keeps the old term.
    /// 0 = old (Cannae s1-2: the maniples' cohesion fell below the breach threshold 0.35 after a
    /// median 7 minutes of melee, push 41% of the loss; cohesion_report.md). Adopted (default 1):
    /// 24 seeds -1.4 (neutral, threshold 16), inv 0; cohesion_report.md 5.
    pub push_order_k: f32,
    /// (router_pass_k) 1 = fugitives inside a formed friend put out of order the files they stand
    /// among, while they are there: the body's cohesion is held at or below 1 - share, share = (the
    /// lane of its files the fugitives cover, min(1, router width / body width)) x (how far in they
    /// are, min(1, penetration / body depth)) x min(1, router men / the men in those files). A full
    /// passage costs the lane's share once, and the files re-dress afterwards (morale.rs regen); a
    /// fugitive standing inside costs no more the longer it stays; passing through the intervals
    /// (no overlap) costs nothing (Livy 8.8.9-12 [V]: the hastati fall back into the intervals of
    /// the principes, who then fight). Polybius 15.13.9-10 [V] (Hannibal "did not allow the
    /// survivors in their flight to mix with his own men", levelling spears to keep them out);
    /// Xenophon Hell. 6.4.13 [V] (the beaten Spartan horse "fell foul of their own hoplites");
    /// Froissart (Berners) on Crecy [V] (the French horse among the fleeing Genoese: "the press was
    /// so thick that one overthrew another"). Adopted (default 1), cohesion_report.md 6. A per-tick
    /// sweep (cost by ground crossed only) was WORSE (-57.4, 4 seeds): it lets fugitives stand in
    /// the files at no cost. 0 = old: 0.3/min per overlapping router for every tick of overlap,
    /// summed over routers (unsourced, rates_audit P15).
    pub router_pass_k: f32,
    /// (breach_coh_k) 1 = a line broken through loses the order of the files the enemy came through,
    /// once per breach (the breach_shk latch of breach_once_k, re-armed when the files close): the
    /// share of its lateral cells the breaching contact covered. The breach test itself needs the
    /// order already gone (cohesion < 0.35; through a pike front, 1 - files_intact opening a gap a
    /// man can enter), so entry through such gaps takes nothing more. 0 = old: -0.2 (unsourced)
    /// each time the 60 s breach state is opened again. Adopted (default 1), cohesion_report.md 6.
    pub breach_coh_k: f32,
    /// (line_threat_k) 1 = (a) an enemy behind a body but before its army's front (on the far side
    /// from the side's line of retreat) is the enemy line it was sent against, not a threat to its
    /// rear: it counts as a flank threat (x2 harm), not a rear one (x3); the dread of the rear is of
    /// being cut off ("isolate; cut off, flank, turn", du Picq, Battle Studies, lines 3867-3868 [D];
    /// Pharsalus, the wing "heard behind them the shouts of attack", 2659-2660), and a company that
    /// has wheeled to follow its foe still has its own army behind it. (b) the weight of a flank
    /// threat is its men against the men of the line it falls on (the body and the friends in order
    /// within a front's width), not one company of it: Tarleton's line of companies advanced on
    /// Howard's as a line (Tarleton 1787 pp. 215-217 [V]); the existing proportional weight
    /// (Leuctra: 400 wheeling onto 3,700, morale.rs) applied to the line. Adopted (default 1):
    /// 24 seeds -1.4 (neutral), Cowpens +2.3; cohesion_report.md 7. 0 = old.
    pub line_threat_k: f32,
    /// (axis_keep_k) 1 = a formed body of close-order foot attacking does not follow a foe that has
    /// drawn more than 45 deg off its ordered axis of advance (past the front onto the flank, where
    /// the engine's own aspects divide): it drops that charge, faces its axis again and comes on
    /// along it. Turning the front to a flank is a change of front made by word of command for the
    /// whole unit (Asclepiodotus 10.1-4, Arrian Tactica 21 [S]). Only a foe giving ground (drawing
    /// away faster than 0.2 m/s) is let go; one standing or coming on is met. A line follows the guide and
    /// dresses on the colours along its point of direction (line_dressing.md); a formation that
    /// follows a giving foe breaks up and leaves the rest of the army behind (Polybius 18.32.3-4
    /// [V]). Not against a foe charging it or in contact with it. 0 = old. Not adopted: neutral
    /// (16 seeds -0.5) but face3 at Cowpens 20 -> 25% and Howard reached too early (cohesion_report.md 8).
    /// Default 1 (2026-12-09, with reshape_occ_k): micro test axis_keep.rs; Cowpens face3 22.9/28.2 ->
    /// 23.3/22.6 on today's engine (the old rise is gone); 15 x 2 seeds with reshape_occ_k -0.56, inv 0
    /// (switch_debug_movement_report.md).
    pub axis_keep_k: f32,
    /// (turn_commit_k) 1 = a holding body's change of front is a drill movement, not a per-tick
    /// re-aim. (a) The threats it may turn to are ranked from its standing front: the time to turn
    /// toward one is reckoned from that front, not from where the body happens to face this tick
    /// (else of two threats on either side the one it is turned away from always looked the more
    /// urgent, and the body swung between them every tick: Pharsalus s1, the Pompeian 2nd line,
    /// goal facing +24/-24 deg on alternate ticks). (b) Once it turns, it keeps the new front for
    /// the time the wheel takes at its wheeling pace plus TURN_DRESS_S to halt and dress on it
    /// before it may turn again: "if once the operation is begun, the line must be completely
    /// formed before any other movement can commence" (Dundas 1788, drill_manuals_1791_1792.md D4;
    /// wheeling pace 120 steps/min, Dundas 1792). (c) A formed body adjusting to a place within
    /// STEP_KEEP_M of it steps there keeping its front (the side and back steps of the drill
    /// books) instead of wheeling toward each step and facing about for a step to the rear.
    /// 0 = old (facing_jitter_report.md).
    pub turn_commit_k: f32,
    /// (fug_interval_k) 1 = fugitives make for the interval beside a formed friend across their line
    /// of flight, round its nearer flank, instead of running into its ranks (World::interval_heading;
    /// Polybius 15.13.9-10, Livy 8.8.9-12 [V]). 0 = old. Adopted (default 1): 24 seeds -2.2 (neutral),
    /// audit face3 18.7 -> 17.8%, inv 0; cohesion_report.md 9.
    pub fug_interval_k: f32,
    /// (flee_clear_k) 1 = fugitives choose their heading among 16 bearings round their line of safety
    /// (the refuge, else the side's rear), scored by how far the way runs clear of formed enemy
    /// bodies (each box widened by the fugitives' half-frontage and 10 m) within 300 m, by how well
    /// it keeps to the line of safety, and by how far it leads away from the nearest enemy: they run
    /// for the open ground and do not run onto a formed enemy standing across their rear
    /// (World::clear_flight). Men in flight make for wherever no enemy is (Polybius 15.13.9-10 [V]:
    /// at Zama the beaten first line, refused by its own second, fell back to the wings and the open
    /// plain; Hdt 6.113 [V]: the Persian centre broke and fled inland, their wings beaten, and the
    /// Athenians followed them to the sea). Only where every way is shut do they press on into the
    /// enemy, and are cut down (Polybius 3.116 [V], Cannae). Before it the flight heading was the
    /// mean of the refuge/rear direction and the direction away from the nearest enemy, which cancels
    /// to nothing when the enemy stands between the fugitives and safety (Marathon 13% of moving
    /// fugitive-minutes onto a formed enemy; flee_offmap_report.md). 0 = old.
    /// 2 also lets overlapping groups of routed close-order horse draw apart
    /// when there is room, keeping their escape route clear of the enemy.
    /// At Cannae 1,225 allied horse shared one squadron's ground. The lateral
    /// split is a model estimate (flee_offmap_report.md §8).
    /// 3 also lets close-order infantry in flight separate from other foot
    /// when clear of melee and friendly ranks, with no refuge. Default stays 1.
    pub flee_clear_k: f32,
    /// (map_edge_k) 1 = (a) a body of a broken army marching off under the general retreat
    /// (retreat_off_k) may step past the map edge (the off-map probe cost 999 slid it along the edge,
    /// where it was caught and stood fighting, so retreat_off_k never fired); (b) any other formed body
    /// is not displaced past the map edge by push, recoil or pursuit: the march already stops at the
    /// edge (movement.rs), and the other causes now do too (phys.rs displace). Traced: Pharsalus
    /// Pompeian cohorts on the general retreat held at y 0 and shoved to y -18 (flee_offmap_report.md).
    /// 0 = old.
    pub map_edge_k: f32,

    /// (order_face_k) 1 = a command's own facing, which an order with no facing of its own takes as the
    /// front to hold on (a Hold or Rally where it stands, a Withdraw or Feint going off at its front,
    /// the stretch of its front an attack aims at), is the men-weighted mean facing of its fighting,
    /// unrouted bodies, as its centroid (World::cmd_centroid) and the scorer's disposition
    /// (Sim::cmd_disposition) already count it; all active bodies only when none is formed. 0 = old (an
    /// unweighted mean over every active body, fugitives running to the rear included). Traced case:
    /// Waterloo s1 16:15, Wathier halts the costly attack with two of four regiments in flight
    /// (facing 180): the Hold took facing 103 (east) instead of the formed regiments' 19, and the
    /// rallied cuirassiers stood the rest of the afternoon side-on to the Allied line 620 m north
    /// (disposition_audit_report.md).
    pub order_face_k: f32,
    /// (nerve_state_k) 1 = an infantry charge's break before contact and falter are decided by the
    /// moral state at the closing (du Picq, charge_nerve.md 1, 3, 6): a steady body charged in front
    /// stands to receive it; a body already shaken, or struck in flank or rear, breaks with the
    /// attacker's share r = a/(a+d) of the contest; a steady attacker presses home, a shaken one
    /// falters with 1 - r. 0 = old: p_break = 2 (r - 0.45), p_falter = 2 (0.55 - r), capped 0.9,
    /// unsourced (fudge_inventory.md B, the law era_k 0.35 had patched; disposition and Leuctra
    /// traces in fudge_inventory.md).
    pub nerve_state_k: f32,
    /// (disorder_k) 1 = under nerve_state_k, 'steady' that stands a frontal charge is steady men in
    /// their ranks: of a steady body charged in front, the share out of order (1 - cohesion) breaks
    /// with the attacker's share r, p_break = r (1 - cohesion); a body in good order still stands
    /// (Hanson), one caught disordered by its own march or evolution does not. Plut. Pel. 23.2: the
    /// Spartans, caught before they had closed their line, were 'moving confusedly among each
    /// other'; charge_nerve.md 3 (Leuctra verdict: 'allow a pre-contact morale penalty from a
    /// disordered or flanked defender'); du Picq on cohesion. No new constant. 0 = old (a steady
    /// front never breaks before contact, whatever its order).
    pub disorder_k: f32,

    /// (press_order_k) 1 = a friend body behind a held front presses into it in full while it is under
    /// an attack order, and not at all while held at its station: the rear presses because it was
    /// sent forward and cannot see the front halt (Agincourt: the French battles 'pressed forward by
    /// eager soldiers behind them', compression_crush.md 1; Scipio's second line held back out of
    /// the fight, Polyb. 15.13-14). 0 = old: the pressing share is 1 - discipline, so the crush came
    /// from a nation's discipline stat (fudge_inventory.md removal 5).
    pub press_order_k: f32,

    /// (sep_out_k) 1 = a body already overlapping an enemy (or a solid friend) may take a step that does
    /// not deepen the overlap: it draws out of it or slides along it. 0 = old: the step is cut to the
    /// present gap less 0.5 m, i.e. to zero in every direction once inside, so a fugitive caught inside
    /// a formed enemy stays there (Cynoscephalae s1 t 7436 under nerve_state_k: routed light infantry 8
    /// min inside Legio I hastati 7 at the north map edge, 249 fug_in ticks). Friends already had this.
    pub sep_out_k: f32,

    /// (return_fix_k) 1 = a body riding back onto the field from off the map (a pursuit that went off
    /// it) comes on wholly inside the map, as an arriving reinforcement does (arrive_inside_k), and a
    /// body's step check (clear_step) sees the bodies that came on this tick, which the neighbour grid
    /// (built at the tick's start) does not hold (collide_len already added them). 0 = old: it came
    /// back where it rode off, straddling the edge; its cells were held on the field while its box was
    /// not, and two such bodies' cells closed on each other (Austerlitz s2 t 35194, 21e Ligne 1/3 and
    /// 13e Legere 3/3 at x ~13,190 of 13,200: box gap +2.4 m, cell gap -1.4 m).
    pub return_fix_k: f32,

    // ---- misc
    pub perceive_every: u32,
    pub cell_m: f32,
}

impl Default for Tuning {
    fn default() -> Self {
        Tuning {
            fire_mult: 1.0,
            art_mult: 1.0,
            fire_q_lo: 0.6,
            fire_q_span: 0.8,
            fire_cone: 0.58,
            fire_arc_deg: 60.0,
            smoke_k: 0.6,
            smoke_half_life_s: 150.0,
            ricochet_wet_k: 0.6,
            roundshot_max_files: 20.0,

            // (melee_rate_report.md) Unit conversion of the unit `melee` blow values to casualties per
            // engaged man (files x 2 fighting ranks) per minute of contact. 0.1 was set by matching the
            // instrumented casualties to 0.0003-0.0006 (melee_dynamics.md 9), which is Sabin's and
            // Krentz's ~5% victor dead spread over 1.5-3 hours per man of the army, read as casualties
            // per engaged man: it leaves out the engaged share (x 4) and the kill share (x 9), and puts
            // formed melee ~20x below the sources. The sourced conversion: victors ~5% dead over a
            // battle (Krentz, GRBS 26, 1985, p. 18: typical 3-10%) of two to three hours (Vegetius 3.9;
            // Sabin JRS 2000 p. 4), stand-off and flurries included; 2 of 8 ranks fight -> 0.05 / (150
            // min x 2/8) = 0.00133 dead, = 0.0121 casualties per engaged man-minute at melee_kill 0.11;
            // the engine's hoplite-on-hoplite rate (greek_hoplite, hoplite_phalanx, fresh, steady,
            // front) is 0.0060-0.0063 at 1.0 -> 1.95, with steel_k 0.05 and standoff_k 1 (the
            // per-matchup terms the single fitted constant had absorbed). Not yet the default: the
            // physical invariants rose (a loose-body give_way + turn overlap exposed at Cannae seed 3).
            // BSIM_TUNE='{"melee_mult":1.95,"steel_k":0.05,"standoff_k":1}'
            melee_mult: 1.95,
            flank_mult: 2.0,
            rear_mult: 3.0,
            reach_gap_m: 2.0,
            reach_penalty: 0.4,
            pursuit_mult: 1.0,
            capture_frac: 0.35,
            lull_fatigue: 0.75,
            bout_end_k: 1.0,
            bout_step_m: 8.0,
            bout_lull_s: 90.0,
            foot_pursuit_k: 1.0,
            last_wounded_k: 0.0,
            own_melee_k: 1.0,
            chief_leaves: 1.0,
            support_lateral: 1.0,
            plan_waits: 2.0,
            plan_transit: 1.0,
            retreat_imm: 2.0,
            cascade_k: 1.0,
            succ_k: 1.0,
            near_gap: 1.0,
            fat_front_k: 1.0,
            rally_k: 1.0,
            withdraw_slot_k: 0.0,
            contag_gap: 1.0,
            chief_k: 1.0,
            leader_follows: 1.0,
            flank_closing: 0.0,
            flank_interval: 1.0,
            ha_standoff: 1.0,
            flank_free: 27.0,
            ha_evade: 1.0,
            ha_shot: 1.0,
            ha_flank: 1.0,
            los_perceive: 0.0,
            loose_max_w: 250.0,
            los_memory_s: 600.0,
            loose_turn_clear: 2.0,
            ha_evade_cav: 1.0,
            leader_post_clear: 0.0,
            swarm_front_m: 200.0,
            feint_shoot: 1.0,
            ha_disengage: 1.0,
            skirm_retire_k: 1.0,
            skirm_advance_k: 0.0,
            ha_bow_only: 1.0,
            jav_horse: 1.0,
            ha_band: 1.0,
            ltc_pivot: 1.0,
            push_share_k: 1.0,
            push_sum_k: 1.0,
            push_bal_k: 1.0,
            close_fire_m: 15.0,
            traj_k: 1.0,
            mask_exact: 1.0,
            mask_missile: 0.0,
            art_husband_k: 1.0,
            art_resupply_k: 1.0,
            art_objective_k: 1.0,
            sq_gap_k: 1.0,
            hollow_sq_k: 1.0,
            graze_k: 1.0,
            prone_k: 1.0,
            contact_rec_k: 3.0,
            close_dress_k: 1.0,
            hold_wheel_k: 1.0,
            give_ground_disorder: 0.0,
            push_speed: 0.35,
            depth_k: 0.5,
            depth_n0: 4.0,
            depth_phys_k: 0.0,
            push_ground_k: 0.005,
            push_ground_m: 100.0,
            push_ground_coh: 0.0,
            order_stick: 0.0,
            order_stick_mode: 1.0,
            collapse_file_k: 1.0,
            collapse_file_dead: 0.72,
            push_ground_regain: 1.0,
            push_ground_room: 1.0,
            breach_m: 6.0,

            refuse_k: 1.0,
            refuse_mem: 0.0,
            refuse_cost: 0.0,
            refuse_max: 0.0,
            break_before_k: 1.0,
            impact_k: 1.0,
            gallop_cohesion_per_100m: 0.04,
            gallop_blow_s: 150.0,
            blown_recover_s: 2400.0,
            flight_wind_k: 0.0,
            cav_charge_dist: 250.0,
            inf_charge_dist: 70.0,

            m_loss_k: 0.03,
            m_loss_ref: 0.01,
            m_supp_k: 0.015,
            m_flank: 0.10,
            m_rear: 0.18,
            m_contagion: 0.02, // per min while neighbours rout (morale_cohesion.md 5)
            m_contagion_shock: 0.07,
            m_contagion_r: 200.0,
            m_unanswered: 0.03,
            m_fatigue: 0.02,
            m_recover: 0.04,
            m_leader: 0.03,
            m_support: 0.012,
            m_army_drain: 0.06,
            th_shaken: 0.5,
            th_waver: 0.38,
            th_rout: 0.25,
            rally_base: 0.03,
            broken_after_min: 15.0,
            broken_strength: 0.25,
            rally_min_s: 300.0,
            m_shock: 0.35,
            m_push: 0.0, // (rout_attrition_report.md) unsourced rate replaced by push_ground_k
            rally_clear_m: 400.0,

            // depth bands NEUTRAL. Briefly switched on (f4f3a1f) on a +10.4 suite sum that was carried
            // by the bands' own micro test (rear_dissolves +29.3): over the 12 real training battles
            // bands-on is about -20 (Gaugamela -12, Austerlitz -10, Agincourt -10, Thermopylae -7;
            // Hydaspes and Pharsalus +12). Held-out run 4: small positive with gunpowder, neutral
            // ancient. Kept off until the losses are understood.
            // Bands on: BSIM_TUNE='{"band_fear_k":2.0,"band_step_s":4.0,"band_relief_s":240.0}'
            band_fear_k: 1.0,
            band_step_s: 0.0,
            band_relief_s: 0.0,
            band_leave_k: 0.5,

            // lateral cells merged NEUTRAL (0 = identical to the single-morale body)
            seg_diffuse: 0.0,
            seg_breach_shock: 0.0,
            second_front_k: 0.0,
            second_front_cost: 0.1,
            embark_s: 600.0,
            stake_plant_s: 180.0,
            barrier_k: 1.0,
            press_k: 1.0,
            press_force_n: 200.0,
            press_tol_n: 623.0,
            press_tol_push_n: 800.0,
            press_fatal_n: 1112.0,
            press_fatal_min: 5.0,
            press_acute_n: 6227.0,
            press_acute_min: 0.25,
            press_vent: 0.10,
            press_harness_kg: 35.0,
            bout_luck: 0.0,
            relief_k: 1.0,

            // terrain_movement.md 7.2: ~0.04/h normal march, ~0.10/h forced/quick march
            f_fire: 0.002,

            staff_min: 1.0,
            courier_mps: 0.0,
            order_loss: 1.0,
            succession_min: 1.0,
            leader_exposure: 1.0,
            x_contact_cap: 0.0,
            x_hold_anchor: 0.0,
            x_a: 0.0,
            x_b: 0.0,
            x_c: 0.0,
            x_chief: 0.0,
            x_evade: 0.0,
            cav_era_k: 1.0,
            leader_one_el: 0.0,
            leader_risk_k: 1.4,
            leader_stay_k: 1.0,
            leader_ride_k: 1.0,
            leader_kill_k: 1.0,
            horse_fear_k: 1.0,
            rampage_away: 1.0,
            elite_demor_cap: 0.3,
            elite_cap_mode: 1.0,
            cav_shun_eleph: 100.0,
            elite_rally_k: 1.0,
            refuse_fire_fix: 1.0,
            mor_cap_fix: 1.0,
            mor_relax: 0.0,
            rec_k0: 0.02,
            rec_contact: 0.3,
            rec_support: 0.3,
            army_news: 0.0,
            demor_decay_s: 900.0,
            flank_union: 0.0,
            melee_kill: 0.11,
            steel_k: 0.05,
            standoff_k: 1.0,
            rush_k: 0.0,
            standard_k: 1.0,
            push_rank_min: 0.45,
            cav_cav_k: 1.0,
            pursuit_rate: 10.0,
            push_coh: 0.3,
            fire_geo: 0.0,
            fire_sigma: 0.0,
            fire_mdef: 0.0,
            line_face_k: 0.0,
            deploy_k: 1.0,
            face_k: 1.0,
            arrive_inside_k: 1.0,
            spawn_fit_k: 1.0,
            square_side_k: 1.0,
            slot_width_k: 1.0,
            line_charge_k: 0.0,
            line_room_k: 2.0,
            line_change_k: 1.0,
            reserve_shock: 0.0,
            front_k: 1.0,
            hold_march_k: 1.0,
            aim_k: 1.0,
            dress_abreast_k: 0.0,
            dress_line_k: 1.0,
            path_k: 1.0,
            unjam_k: 1.0,
            seize_k: 1.0,
            limber_k: 1.0,
            retire_k: 1.0,
            army_pursuit_k: 1.0,
            form_ground_k: 1.0,
            pike_gap_k: 1.0,
            pedem_k: 1.0,
            cleft_k: 0.0,
            cav_decide_k: 1.0,
            wheel_room_k: 1.0,
            cav_melee_s: 60.0,
            cav_overlap_k: 1.0,
            reshape_occ_k: 1.0,
            eleph_horse_k: 1.0,
            occ_k: 1.0,
            push_files_k: 1.0,
            ground_dress_k: 1.0,
            pursuit_anchor_k: 0.0,
            remnant_k: 1.0,
            via_reach_k: 1.0,
            route_march_k: 1.0,
            flee_off_k: 1.0,
            close_k: 1.0,
            fire_harm: 0.0,
            fat_target: 2.0,
            reshape_edge_k: 1.0,
            wedge_depth_k: 1.0,
            ground_rest_k: 1.0,
            dust_k: 1.0,
            first_break_k: 1.0,
            chariot_wheel_k: 1.0,
            wall_walk_k: 1.0,
            halt_feed_k: 1.0,
            screen_pass_k: 1.0,
            chief_rally_k: 0.0,
            chief_shield_k: 1.0,
            chief_rumour_k: 1.0,
            chief_post_k: 1.0,
            repulse_k: 1.0,
            leader_news_k: 1.0,
            mail_k: 1.0,
            army_rule: 1.0,
            safety_k: 0.0,
            fire_ranks_k: 0.0,
            evade_once_k: 1.0,
            first_volley_k: 1.0,
            first_care_k: 1.0,
            flee_round_k: 1.0,
            relief_pass_k: 1.0,
            offmap_pool_k: 1.0,
            safety_duty: 0.35,
            army_window_s: 3600.0,
            news_vis: 0.0,
            victor_holds: 0.0,
            retreat_off_k: 1.0,
            fire_cover: 0.0,
            fire_canopy: 0.0,
            fire_sil: 0.0,
            cav_strike: 1.0,
            resupply: 1.0,
            rally_recharge: 1.0,
            eleph_flank: 1.0,
            relief_line_k: 1.0,
            falter_once_k: 1.0,
            unwilling_k: 1.0,
            unwilling_stick_k: 0.0,
            reserve_will_k: 1.0,
            army_rout_k: 1.0,
            reserve_order_k: 1.0,
            break_news_k: 1.0,
            break_word_k: 1.0,
            driven_k: 1.0,
            screen_k: 1.0,
            last_stand_k: 0.0,
            shield_hand_k: 1.0,
            arrow_energy_k: 1.0,
            shield_stop_k: 1.0,
            surprise_mult: 1.75,
            surprise_s: 150.0,
            flank_harm: 1.0,
            reserve_cmd_k: 1.0,
            army_commit_k: 1.0,
            army_count_k: 1.0,
            noret_all: 1.0,
            routed_k: 3.0,
            sourced_k: 1.0,
            los_pick_k: 1.0,
            pursuit_gate_k: 1.0,
            limber_fix_k: 1.0,
            charge_clear_k: 1.0,
            nerve_once_k: 1.0,
            no_pursue_k: 1.0,
            move_follow_k: 1.0,
            plate_blow_k: 1.0,
            blow_fatigue_k: 1.0,
            stall_hold_k: 1.0,
            frame_k: 1.0,
            cof_k: 0.0,
            charge_screen_k: 1.0,
            relief_beaten_k: 1.0,
            melee_burst_k: 1.0,
            recall_k: 1.0,
            wing_pursuit_k: 1.0,
            recall_rear_k: 1.0,
            eleph_open_k: 1.0,
            eleph_amok_k: 1.0,
            eleph_crew_k: 0.0,
            dry_et_k: 1.0,
            edge_ground_k: 1.0,
            sweep_k: 1.0,
            barred_k: 1.0,
            throw_close_k: 1.0,
            helpless_geo_k: 0.0,
            respite_k: 0.0,
            win_rec_k: 0.0,
            lull_hold_k: 0.0,
            engage_k: 0.0,
            hold_station_k: 0.0,
            post_stay_k: 1.0,
            router_geo_k: 2.0,
            cmarch_room_k: 1.0,
            lead_size_k: 0.0,
            lead_harness_k: 0.0,
            slope_phys_k: 1.0,
            horse_doctrine_k: 1.0,
            horse_lane_k: 1.0,
            line_cover_k: 1.0,
            loophole_k: 1.0,
            los_own_k: 1.0,
            footing_k: 1.0,
            reached_k: 1.0,
            relief_iv_k: 1.0,
            cutoff_k: 1.0,
            close_fix_k: 1.0,
            sup_hold_k: 1.0,
            sup_cycle_k: 2.0,
            sup_mutual_k: 2.0,
            sup_line_k: 1.0,
            sup_pass_k: 1.0,
            keep_arr_k: 0.0,
            keep_dress_k: 0.0,
            refuge_safe_k: 1.0,
            obj_taken_k: 2.0,
            obj_done_k: 6.0,
            obj_next_k: 1.0,
            march_hold_k: 1.0,
            step_room_k: 1.0,
            barred_hold_k: 1.0,
            cav_about_k: 1.0,
            line_keep_k: 1.0,
            press_once_k: 1.0,
            rout_shock_k: 1.0,
            breach_once_k: 2.0,
            push_order_k: 1.0,
            router_pass_k: 1.0,
            breach_coh_k: 1.0,
            line_threat_k: 1.0,
            axis_keep_k: 1.0,
            turn_commit_k: 1.0,
            fug_interval_k: 1.0,
            flee_clear_k: 1.0,
            map_edge_k: 1.0,
            cv_evade_k: 1.0,
            cv_halt_k: 1.0,
            fug_solid_k: 2.0,
            nobay_k: 2.0,
            helpless_k: 1.0,
            abreast_room_k: 0.0,
            exchange_give_k: 0.0,
            retire_face_k: 1.0,
            pedem_oblique_k: 1.0,
            retire_round_k: 1.0,
            impact_rel_k: 1.0,
            recharge_k: 1.0,
            redress_fire_k: 1.0,
            bend_k: 1.0,
            press_wall_k: 1.0,
            loose_gw_k: 1.0,
            lattice_k: 3.0,
            march_spacing_k: 2.0,
            lat_lean_k: 1.0,
            lat_mixed_k: 1.0,
            klisis_k: 1.0,
            near_level_k: 1.0,
            strike_room_k: 1.0,
            pack_push_k: 1.0,
            sf_locked_k: 0.0,
            lap_wheel_k: 0.0,
            rear_hold_k: 1.0,
            reserve_foe_k: 1.0,
            last_line_k: 1.0,
            chief_wing_k: 1.0,
            last_line_fresh: 0.10,
            sq_rect_k: 1.0,
            order_face_k: 0.0,
            nerve_state_k: 1.0,
            disorder_k: 1.0,
            press_order_k: 0.0,
            sep_out_k: 1.0,
            return_fix_k: 1.0,

            perceive_every: 3,
            cell_m: 120.0,
        }
    }
}
