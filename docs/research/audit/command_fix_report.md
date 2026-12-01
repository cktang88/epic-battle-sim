# Command and morale fixes (bug hunt: morale.md)

Base: origin/main 2f40035 (rebased from a222c85 during the work). Source: /tmp/claude-0/bughunt/morale.md and morale_2.patch.
The bug hunt numbers its findings differently; the brief's numbering is used here.

## What changed

| Switch | Bug | Fix |
|---|---|---|
| `retreat_imm` (2) | Brief #2 (hunt #1): the general retreat is re-issued down the tree as a delayed order. A broken army kept attacking for up to 39 min (Hydaspes, Alexander dead). | When the side is broken, an immediate order stays immediate down the tree (command.rs `distribute`). |
| `cascade_k` | Brief #4 (hunt #2): a parent's older order overwrote a sub-command's newer scripted order. Gaugamela: the chariots' "hold on the levelled ground" was wiped 74 s later. | Orders carry an issue number (`origin`). A parent does not overwrite a child's own order that was issued later. |
| `succ_k` | Brief #5 (hunt #6): a dead leader was never replaced. Aura, leadership, initiative and the chief's `resolve` were lost for good. | See "Succession" below. |
| `plan_transit` | Brief #7 (hunt #7): a leader took the initiative while his planned order was with the courier. | `plan_waits` also counts a non-lost message in the inbox of the command or of a command under it. |
| `near_gap` | `enemy_near` measured the command centroid to enemy body centres, so `enemy_near 70` at Cowpens could never fire. | The nearest rectangle-to-rectangle gap between the command's fighting bodies and any fighting enemy body. |
| `rally_k` | Rallied bodies were set to Shaken whatever their morale, and sent straight back in on the old Attack order (Austerlitz: 197 of 371 routs were re-routs). | Confirmed. See "Rally" below. |
| `contag_gap` | Contagion used centre-to-centre distance: wide adjacent bodies 200 m or more apart could not see each other. | Confirmed. The contagion survey and the rout shock use the gap from the witness's rectangle to the router's (`Obb::gap`). The support check keeps centre distance. |
| `chief_k` + `chief` data | `chief_of` took the first command found breadth-first that had a leader. At Hastings it made Earl Gyrth the English chief. | See "Commander-in-chief" below. |

`routed_k` and `noret_all` from morale_2.patch were dropped here: main already carries them (2f40035, compensation agent).

### Succession (`succ_k`)
- Sources: command_control.md section 3 (scripted successor 0-5 min [E], unscripted 30-120 min) and section 5 ("the successor is the scripted name or the senior surviving subordinate, activated after the succession delay").
- Who succeeds a killed leader:
  - the scenario's `successor`, if he is on the field, on the same side and not over the dead leader; the delay is then 5 min, the upper end of 0-5;
  - otherwise the senior subordinate: the leader of the largest sub-command at the shallowest level below. The delay is the existing era delay (40 min ancient and medieval, 25 min later eras);
  - otherwise the command's senior officer, unnamed, with skill 0.3 (the engine's existing leaderless value in `set_order`) and the scenario format's default qualities.
- A subordinate who moves up hands his own command at once to its next man (senior subordinate or senior officer). The scripted successor is not used for that vacancy.
- The successor commands with his own quality: aura (`leader_aura`), leadership, order processing, initiative and flight (`leader_ai`), position (`update_leaders`, `leader_toward`), and, for the chief, the army's `resolve`.
- The appointed leader's record (`Command.leader`) is untouched, so checkpoints (`leader_killed`) and `leader_lost` read his fate as before. The man in command is `Command.acting`, read through `World::lead(c)`. Event: `leader_succeeds`.
- Fled leaders are not replaced, so a leader's flight keeps its historical effect (Darius).
- Limitation: an acting leader is not exposed to leader risk, because combat.rs belongs to the casualty agent.
- Data fix: Porus's `successor` "Taxiles" was removed. Taxiles was Alexander's ally, sent by him to Porus (Arrian 5.18.6-7).

### Rally (`rally_k`)
- Confirmed: in Rallying, no rout test was made. After 2-5 min the state was set to Shaken whatever the morale, and `rejoin_order` put the body back under its old Attack order.
- Sources:
  - du Picq: men run "until sufficient distance ... or supporting troops, permits of a rally" (dupicq_battle_studies.md, lines 5991-5993);
  - Monstrelet I.147: the French wings did not come back of themselves;
  - Waterloo: d'Erlon's corps re-formed and went in again on a new order (script_audit.md, waterloo 23).
- Fix:
  - a rally that fails (front morale below the rout threshold while re-forming) is flight again. The rout clock is not restarted, and there is no fresh rout shock;
  - once re-formed, the body's state is read from its morale;
  - foot hold where they re-formed until they are Steady again, or until a fresh order comes, and then go back under the standing order. Horse keep `rally_recharge`: a fresh order only.
- A first version held foot until a fresh order only. It left the Norman foot idle at Hastings from 10:45 to dark and stacked rallied bodies on one spot (audit overlap +3.2, z 2.4; holes +2.7, z 3.4). It was revised.
- Effect, seed 1: Austerlitz routs 371 -> 308, Cynoscephalae 361 -> 176, Hastings 38 -> 45.

### Commander-in-chief (`chief_k`)
- `SideSpec.chief` names the command whose leader is commander-in-chief. An unknown id, a command of the other side, or a command without a leader is a load error.
- `chief_of` uses it under `chief_k` and falls back to the old rule when it is absent.
- All 15 battles now carry `chief` and `chief_note` with a source, on both sides. The micro tests are unaffected: they have no multi-leader chief question.
- The chief changes on seven sides:

| Battle | Old rule | Now |
|---|---|---|
| Hastings, English | Gyrth | Harold (Gesta Guillelmi II.15-25; ASC D) |
| Agincourt, English | Erpingham's captains | Henry V (Gesta Henrici Quinti 12-13) |
| Agincourt, French | Clignet de Brebant | d'Albret, the Constable (Monstrelet I.147) |
| Cynoscephalae, Romans | legate of the left | Flamininus (Polybius 18.25) |
| Gaugamela, Macedonians | Parmenion | Alexander (Arrian 3.13-14) |
| Hydaspes, Indians | Porus' son | Porus (Arrian 5.15-18) |
| Thermopylae, Greeks | the council | Leonidas (Hdt 7.204) |

- Cannae stays with Varro, who held the day's command (Polybius 3.110.4, 3.113.1).

**Hastings, separately (chief_k alone, seeds 1-8):**
- Seed 3: Gyrth falls at 10:07. The English no longer break at 10:54 on 51% lost or fleeing; they break at 12:29 on 80%, and Harold falls at 12:38.
- Seed 7: Harold falls at 12:32 and the English break at 12:35, when the king fell (Gesta Guillelmi II.25), instead of at 13:33.
- Seed 1: the Norman break at 13:15 is gone.
- The other seeds are unchanged.
- Fidelity: Hastings 61.7 -> 62.3 (4 seeds).

## A/B (pod, podab thresholds 2.5 x 32 / sqrt(n): +-40 at 4 seeds, +-28 at 8)

| Switch | Base | Seeds | Real-battle sum delta | Verdict | Largest per-battle moves (8 seeds) |
|---|---|---|---|---|---|
| retreat_imm 2 | a222c85 | 8 | -2.2 | UNCLEAR | none above 3 |
| cascade_k | a222c85 | 8 | -1.4 | UNCLEAR | none |
| succ_k | a222c85 | 8 | -0.0 | UNCLEAR | none |
| plan_transit | a222c85 | 8 | +0.3 | UNCLEAR | none |
| near_gap | a222c85 | 8 | +6.5 | UNCLEAR | Hydaspes +4.5 |
| contag_gap | a222c85 | 8 | +15.2 | UNCLEAR | Cynoscephalae +7.0, Hydaspes +7.2, Thermopylae +4.8 |
| rally_k (first version) | a222c85 | 8 | -0.9 | UNCLEAR | Cynoscephalae +7.3, Hydaspes +4.3, Agincourt -4.2 |
| rally_k (revised) | 2f40035 | 8 | -6.1 | UNCLEAR | |
| chief_k | 2f40035 | 8 | -3.2 | UNCLEAR | (4 seeds) Agincourt +2.8, Hastings +0.6 |
| all 7 + near_gap | 2f40035 | 4 | -5.4 | UNCLEAR | |
| adopted set (all but near_gap) | 2f40035 | 8 | -18.8 | UNCLEAR | Hydaspes -7.2 (bimodal battle, per the bug hunt), Waterloo -3.4, Thermopylae -3.1, Austerlitz +2.0 |

No switch is WORSE. The single-switch runs were stopped at 8 seeds on a congested pod, since adoption needs only "not WORSE".

## Realism audit (scripts/analysis/realism_audit.py, seeds 1-4, 15 battles, snap every 60 s)

- Method: summed over battles and averaged over seeds; per-seed paired deltas, with z = mean / (sd / 2).
- Baseline 2f40035: overlap 6.00, xcross 1.07, rout_thru 3.09, face 108.1, holes 17.7, spread 262.9, idle_off 7.37.

| Variant | Metrics beyond 2 se | Notes |
|---|---|---|
| retreat_imm, cascade_k, succ_k, plan_transit (a222c85) | none | |
| near_gap | none beyond 2 se; on the means overlap 6.0 -> 7.9, xcross 1.1 -> 2.6 | Gaugamela spread +45 over 4 seeds. Its enemy_near triggers fire much earlier: Greek mercenaries at 4,200 s instead of 9,040 s; Parmenion's hold, which never fired, now fires. |
| contag_gap | none | Cannae spread +31 over 4 seeds. |
| rally_k, revised | spread -10.4 (z -2.1, better); drift +0.07 (z 2.1) | overlap, xcross and rout_thru lower on the means |
| chief_k | spread +12.8 (z 16) | Confined to the five battles whose chief changed. The armies there no longer break at the wrong leader's death and fight on longer. That exposes the missing command-level change of front (README, "being built"), a masked mechanism, not a new error. |
| adopted set | none | Better on the means: face -7.2, overlap -0.65, xcross -0.14, rout_thru -0.27. Worse on the means: idle_off +2.5, holes +1.3, edge +0.24. |

## Not adopted (beyond the stall below)
- `near_gap` stays 0. It is a correct definition, but every `enemy_near` threshold in the scenarios was authored against the centroid measure, so switching it moves the scripted manoeuvres (Gaugamela above). It is left for the agent re-authoring scenario triggers.

## Physical-invariant test (crates/sim/tests/physical_invariants.rs, zero friendly-overlap tolerance)
Counts are friendly-overlap pair-ticks (`battlesim inv`, 15 battles, seeds 1-4, on 2f40035):
- main: 2 (Pydna s3, Waterloo s4, 1 tick each);
- the adopted set: 2359;
- the adopted set without rally_k: 173.

The large counts are a latent movement stall, which any change of trajectory can expose. Repros:
- **Cannae s1, full set** (BSIM_TUNE below): Libyans W 3 and W 7 are both Steady and "Attack Moving", facing -34 and 60 deg. They stand still at a -0.1 m gap from t~25,100 for 2,347 ticks (78 min). Neither ever routed or rallied.
- **Waterloo s4, set without rally_k** (`"rally_k":0`): the same kind of stall, 171 pair-ticks.
- **Thermopylae s2, set without rally_k**: a 1-tick overlap.

Since then main itself fails the test (Hastings s2 and Waterloo s2: bcd84ce, "a 0.1-0.2 m friend overlap the movement code does not separate").

**Landed with every switch at 0**, by the coordinator's decision. The code and the `chief` data are bit-identical to main at the defaults: 15 battles seed 1, 44 micro tests seed 2, and the invariant test fails exactly as main does. The stall has been passed to the movement agent.

**Flip set, once the stall is fixed:** `retreat_imm` 2, `cascade_k` 1, `succ_k` 1, `plan_transit` 1, `rally_k` 1, `contag_gap` 1, `chief_k` 1 (`near_gap` stays 0):

    BSIM_TUNE='{"retreat_imm":2,"cascade_k":1,"succ_k":1,"plan_transit":1,"rally_k":1,"contag_gap":1,"chief_k":1}'
