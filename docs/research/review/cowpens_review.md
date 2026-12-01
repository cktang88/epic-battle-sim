# Cowpens realism review (17 January 1781)

Reviewer group rvN, 2026-12-01. Scenario `scenarios/cowpens.json`; keyframe derivation in `docs/research/grading/cowpens.md` section 8.
Tags: [V] read in the source text; [S] secondary source read this session; [U] unverified. Babits (*A Devil of a Whipping*) was still not reachable; his figures come through NPS, Wikipedia and JAR.

## 1. Documented timeline
| Time | What the sources say | Source |
|---|---|---|
| ~06:45-06:55 | Tarleton's vanguard emerges "a few minutes before sunrise"; dragoons drive in the sharpshooters; the infantry forms "in single Line of Battle 400 yds in Front of our advanced Corps" with 50 dragoons on each flank, the guns in the centre, the 71st and 200 Legion horse in reserve. 7th Foot on the left, Legion infantry, light infantry on the right. | Wikipedia [S]; NPS brochure [V]; Morgan to Greene [S]; Walker [S] |
| deployment | Three lines astride the Green River road: sharpshooters in small groups; Pickens's militia 90 yd behind them; ~600 men under Howard "about 150 yards behind Pickens, stretching along the forward crest"; Washington's ~150 horse "behind that crest". | NPS brochure [V] |
| ~07:00-07:20 | The militia give their volleys at killing range and go "around the American left to the rear as planned" to re-form behind the third line; the dragoons on the British right pursue them and are "driven back in a fierce charge by Washington's cavalry". | Wikipedia [S]; NPS brochure [V] |
| ~07:20-07:45 | "The British surged onto the third line, and the fighting became pitched." The 71st is sent round the British left to outflank the American right. | NPS brochure [V]; Wikipedia [S] |
| ~07:45 | Howard's order to the right-flank company to refuse is misread; the whole line faces about and retires in good order (~50 paces / 100 yd); Morgan rides up; the line turns and fires at ~30 yd, then charges with the bayonet. | Wikipedia [S]; JAR 2025 [S] |
| ~07:50-08:00 | Washington comes round "from behind the opposite American left" onto the British right and rear; Pickens's militia "charged out from behind the hill" onto the 71st on the British left; the Legion horse never engages; surrender ~08:00. | Wikipedia [S]; NPS brochure [V] |

## 2. Discrepancies
| Moment | Sources | Sim (seed 1-3, before) | Cause | Fix |
|---|---|---|---|---|
| Militia withdrawal | Round the American **left** (east) to the rear | `retire_to` (760,760): behind the American **right** (west); the 17th LD had to cross the whole front to pursue | (a) scenario data | `retire_to` (1460,690), behind the left of Howard's line |
| Howard's frontage | ~600 men, two ranks, on the crest: ~300 m | 590 m with 50-120 m gaps between bodies | (a) scenario data | Re-spaced: 300 m, Steuben intervals, centred on the road |
| Old checkpoint `cp_militia_through_intervals` | militia retire behind the left | tested a point behind the **right** | (a) grading data | Replaced by `dp_militia_retired_left` |
| British line at the militia | Militia fire and give way; the British go on to fight Howard for ~25 min | British charge into the militia by 07:03 and lose the melee: 7th Foot routs at 07:07 after 2 casualties (morale 0.60 to 0.25 in 4 min); line broken by ~07:15, never reaches Howard (`dp_brline_on_howard` z 4-10) | (b) engine: a `volleys_then_retire` body that is charged before its last volley stands to melee instead of giving way; militia then win the melee against regulars | Reported (repro below) |
| Militia break ranks to pursue | They retired and re-formed | "Militia bn 1 breaks ranks to pursue!" 07:09 | (b) engine: pursuit applies to a body that has just been ordered to retire | Reported |
| Rifle screen | Fires and falls back to the militia, then to the flanks | Ends 150 m behind Howard's line at scattered angles (skirmish order) | (c) acceptable | none |
| Battle length | ~1 h (07:45 "nearly an hour") | British army breaks 07:42-08:27 | (c) | none |
| British doctrine | Line fired, then came on ("solid flame of fire", Brandon) | `brline` has no doctrine; tested `british_awi_rush` (fire_then_charge): output byte-identical | (c) no effect | not changed |

## 3. Fixes (scenario)
- `militia.initial.retire_to` (760,760) to (1460,690), with source note.
- Howard's units re-spaced to a ~300 m front centred on the road (Continentals 1140-1276, Virginia right 1033-1124, left 1314), with source note.
- Five position checkpoints replaced by 12 disposition keyframes (5 deployment, 7 later moments).

## 4. Evidence
Before | after, seed 1 (viewer, labels on):

| 06:45 | 07:30 |
|---|---|
| ![](../../img/review/cowpens_0645_before.png) | ![](../../img/review/cowpens_0730_before.png) |
| ![](../../img/review/cowpens_0645_after.png) | ![](../../img/review/cowpens_0730_after.png) |

At 07:30 after: Howard's line is one compact front on the crest, and the retired militia battalions are behind its left. Before: the militia are still in the second line in melee, the British line is already broken, and Howard's line is spread over 600 m.

Realism audit (mean per snapshot, 8 seeds, snaps every 60 s), before then after:
overlap 0.079 / 0.081, xcross 0.043 / 0.013, face_pct 17.4 / 17.7, rout_thru 0.174 / 0.171, drift 0.205 / 0.161. All within seed noise, so no metric is worse.

Fidelity with the new keyframes on both versions (same checkpoints): local 8 seeds 76.5 to 77.9; pod seeds 1-4 76.6 to 80.3, seeds 5-8 76.4 to 75.5. The deployment keyframes now pass (`dp_howard_deployed` z 1.85 to 0.03). The later keyframes fail mostly because of the engine item above (the British never reach Howard).

## 5. Engine repro (for central handling)
`battlesim run scenarios/cowpens.json --seed 1 --snap s.jsonl --snap-every 60`; `battlesim timeline scenarios/cowpens.json --seed 1 --trace "7th Foot (Royal Fusiliers) 1" --every 30`:
7th Foot charges Militia bn 1 at 07:02-07:03 (melee 07:03-07:07, 2 casualties), morale 0.60 to 0.25, routs at 07:07. "Militia bn 1 fires its volleys and retires as ordered" only at 07:07, after the melee. Expected: a `volleys_then_retire` body retires when a charge closes on it, whatever its volley count, and does not pursue.
