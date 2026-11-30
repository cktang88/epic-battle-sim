# leth: melee lethality that concentrates on the driven front

Patch: /tmp/claude-0/leth.diff (against 59ba0ca). All switches default off. With defaults the code paths are unchanged: Leuctra seed 1 is identical, Boeotians lost 144 and Spartans 433.
The worktree has been removed.

## Problem, measured
- **Melee kills almost nothing.** The engine's melee rate is about 0.0005-0.0009 casualties per engaged man per minute. `battlesim run` prints this as "melee lethality". Leuctra seed 1 gives 0.00066 and 0.00069.
- **Most dead come from pursuit.** Leuctra seed 1, E + stick5:
  - Spartan casualties: 14 melee against 1,206 pursuit.
  - The Spartiates/column pair's base casualty power is 0.1 per minute across 52 m. That is about 0.002 casualties per 2 s tick, or about 6 an hour.
- **Kill fraction.** Melee wounds are 11% killed (Ilerda, Caesar BC 1.46).

## Mechanism (combat.rs `leth_mult`, `lead_fight`, block at the end of `melee_pair`)
For each melee pair, a foot body takes extra casualties of base × (M − 1), where:
- M = min(1 + leth_k·drive, leth_cap) × (1 + leth_lead_k if there is a fight about a commander).
- drive = s·(1 + leth_ground·min(G/100 m, 3)) + leth_dis·disorder + leth_trap·(faces hit − 1).

The terms:
- **s**: the pair's push imbalance against the body.
  - It is reduced ×(1 − 0.8·held) before an intact pike hedge. Pydna: "not more than 100" Romans fell (Livy 44.42.8; Plut. Aem. 20).
  - It is scaled by `leth_free` when the body has room behind it. Ground given with room behind is given in order: Polyb. 2.68-9 via Sabin p. 7; BG 1.25; Polyb. 3.115.
- **G**: ground the body has given recently, tracked by the existing `give_ground` (decays with tau 10 min).
- **disorder**: 1 − cohesion. It only counts while the body is losing or trapped. Mode 1 uses 1 − files_intact instead.
- **trap**: being struck on two or more faces. Cannae: "killed where they stood" (Polyb. 3.116.5).

Other rules:
- **Kill fraction.** Extra casualties are killed at `leth_kill` (0.5). The fallen are left under an advancing enemy; the Lacedaemonians got their dead back only by truce (Xen. Hell. 6.4.15; Paus. 9.13.11).
- **The winner's rate is unchanged.** du Picq: "the conquered alone loses men"; Krentz GRBS 1985, victors about 5% and losers about 14%. Those Krentz figures have not been verified (melee_dynamics.md §3.3).
- **Horse is exempt.** A beaten horse rides out of the press (the recoil rule).
- **Fight about a commander (`leth_lead_k`).**
  - Mode 1 (default): a leader of the body's command chain was wounded or killed with it within `leth_lead_s` (600 s). Sources: Xen. 6.4.13; Diod. 15.55.5-56.1; Paus. 9.13.10; Plut. Ages. 28.5.
  - Mode 0: any leader who fights in the front rank and is present.
  - Leaders now carry `wounded_t`.
- **Calibration.**
  - Stable melee 0.0003-0.0006 and collapse 0.005-0.03 per engaged man per minute (melee_dynamics.md §9, a judgment call [J]). This puts the top of the documented range at about 30× the engine's base, so `leth_cap` is 30.
  - `leth_k` is 15. A hoplite line driven at s about 0.3 over 50 m reaches about 10×. Over half an hour that is about 1 man per file of 8, near Krentz's loser share of 14%, before the collapse and pursuit.
- **Debug.** `BSIM_DEBUG_LETH="<name>"` or `"*"`.

New Tuning fields: `leth_k` (0), `leth_ground` 1, `leth_dis` 1, `leth_dis_mode` 0, `leth_trap` 1, `leth_cap` 20, `leth_free` 1, `leth_kill` 0.5, `leth_lead_k` 0, `leth_lead_s` 600, `leth_lead_mode` 1.
The measured setting is F = {"leth_k":15,"leth_cap":30,"leth_free":0.25}.

## A/B (pod, whole suite, real battles)
Real-battle sums (4 seeds unless noted):
| variant | real-battle sum Δ |
|---|---|
| F alone vs base (podab; stages 4/8/16/24 seeds) | -8.6 / -15.5 / -4.8 / **+5.4 at 24 seeds, UNCLEAR (±10), i.e. neutral** |
| F, but leth_free 1 (k15 cap30, "a") | -35.2 (WORSE) |
| a + lead_k 2 (mode 0) | -20.9 |
| k30 cap30 lead 2 kill .75 | -22.5 |
| F + lead_k 2 (mode 0) | -34.4 |
| E + stick5 vs base | -60.1 |
| **E + stick5 + F vs E + stick5** (podab) | **+29.9, BETTER at 4 seeds** |
| E + stick5 + F vs base | -30.2 |
| E + stick5 + F + lead2 (mode 0) vs E + stick5 | +53.5 (vs base -6.6) |
| E (no stick) vs base | -30.1 |
| E + F + lead2 (mode 0) vs E | +8.2 (vs base -21.9) |

Per battle, F alone at 24 seeds (podab; base, then F, then Δ):
- pydna 72.8 → 84.6 (+11.8)
- pharsalus 60.7 → 63.9 (+3.3)
- austerlitz 81.1 → 83.2 (+2.2)
- hastings 72.2 → 73.2 (+1.0)
- waterloo, zama, cowpens, agincourt: +0.1 to +0.4
- hydaspes -0.3, marathon -0.3
- leuctra 54.3 → 53.7 (-0.6). Without order_stick the column does not meet the Spartiates squarely, so there is no driven front to kill on.
- gaugamela -0.8
- cynoscephalae 81.6 → 78.3 (-3.4)
- thermopylae 76.7 → 72.9 (-3.8)
- cannae 71.3 → 66.8 (-4.5)

Per battle, seeds 1-4:
| scn | base | F | E+stick | E+stick+F | E+stick+F+lead2(m0) |
|---|---|---|---|---|---|
| agincourt | 79.8 | 78.3 | 72.8 | 77.7 | 70.9 |
| austerlitz | 88.7 | 84.4 | 80.7 | 84.4 | 84.4 |
| cannae | 72.4 | 63.4 | 60.9 | 61.0 | 72.8 |
| cowpens | 79.3 | 77.7 | 79.8 | 81.3 | 81.4 |
| cynoscephalae | 87.6 | 79.9 | 76.6 | 68.1 | 80.4 |
| gaugamela | 76.3 | 75.8 | 74.5 | 70.8 | 67.7 |
| hastings | 70.4 | 74.2 | 70.3 | 76.1 | 72.6 |
| hydaspes | 83.1 | 76.3 | 78.9 | 79.8 | 86.3 |
| leuctra | 53.6 | 58.5 | 58.1 | 65.5 | 66.7 |
| marathon | 73.5 | 74.5 | 73.7 | 73.2 | 73.2 |
| pharsalus | 56.7 | 65.8 | 55.8 | 56.1 | 56.1 |
| pydna | 79.0 | 83.0 | 62.2 | 84.7 | 85.1 |
| thermopylae | 74.7 | 78.5 | 74.7 | 68.9 | 74.6 |
| waterloo | 74.7 | 71.3 | 73.2 | 74.1 | 73.1 |
| zama | 87.1 | 86.7 | 84.6 | 85.0 | 85.0 |
(4 seeds, seeds 1-4; ±24 is the 4-seed noise band on the sum)

### What the A/B shows
- **Pydna.** The mechanism repairs E's Pydna loss: 62.2 → 84.7. The disordered phalanx is cut down while the Romans before the hedge are spared, which is the Livy 44.42 ratio. Romans lost 3-13% (base 8-20%), local seeds 1-3.
- **Leuctra.** Gains every time: +5 alone, +7.4 on E + stick.
- **Hastings and Pharsalus** gain alone.
- **Losers.**
  - Cannae (-9 to -11): the legions drive Hannibal's Gauls back. With room-behind gating, the Gauls still bleed through the disorder term (local seed 2: Gaul bodies m 4-13). Carthaginian losses rise from 0.21 to 0.28-0.5 against the band, and the crescent breaks. `leth_dis_mode 1` did not fix it locally (8 runs: 62.7 vs 67.6).
  - Cynoscephalae (-8 to -19): mac_breaks 75% → 25%, tribune_rear 75% → 0%.
  - Austerlitz (-4 to -6).
  - The leader term in mode 0 hurts Cannae and Cynoscephalae when used alone, because Hannibal, Paullus and Philip fight in front.
- **Mode 1 rarely fires.** It needs the leader to be struck first. Cleombrotus fell in 0 of 8 local runs.
- **Calibration, local seeds 1-3, F.**
  - Marathon: Athenians 0.7-1.7% lost (Hdt. 6.117: 192, about 2%). Persians 29-36% lost, 12.5-15.8% killed; Persian melee casualties 240-286 (base 79-117).
  - Waterloo: melee is about 1% of French losses (180-380 of about 30k).
  - Austerlitz: French melee casualties are 950-1,440 (base about 510), 6-9% of French losses. "Rarely went to steel" holds at Waterloo. At Austerlitz the bayonet fights are about 2× bloodier, which is a possible cause of its -4.

## Leuctra: does the column win its frontal fight? (E + stick5, local, seeds 1-8, BSIM_DEBUG_MELEE)
- **It wins the shove.** The column wins it against the Spartiates in all 8 seeds, with mean imbalance +0.06 to +0.26 in its favour.
  - Pressure: column 498-722 against Spartiates 365-487, about 1.2-1.5 : 1.
  - By factors: depth_f 3.13 vs 1.84 (×1.70); quality term 1.17 vs about 1.35 (×0.87); armour 1.275 vs 1.325 (×0.96). The net is about 1.42.
- **It does not finish the fight.** The Spartiates rout in only 4 of 8 runs, at 14:11-15:58, 60-180 min after contact. Boeotians win in 2 of 8.
- **Why.**
  1. **The win is spread across four bodies.** The column's 67 m front ends up in frontal contact with the inner mora (from t≈360 s), the Spartiates, allied block 7 (from ≈800 s) and the outer right mora (wheeling in, 1,200-4,500 s).
     - In seed 1 it receives about 1,700 pressure in total, so its push-balance edge per pair stays modest.
     - It holds for 110 min, then is breached at 14:52 and routs at 14:57. Its drain before the rout is flank 35% and army 37%.
  2. **Losing the shove costs the Spartiates almost nothing.** They are quality 0.97 (morale sensitivity about 0.3), so push and ground drain is small. Before this patch they bled about 10 men an hour.
  3. **The Sacred Band is not the cause.** Its quality (0.95, drill 1.5) is source-correct (Plut. Pel. 18-19). It is 300 men on 22 m of contact, roughly even with the Spartiates (207 vs 189), and too small to change the shove.

  Depth is not the problem with E.
- **Even with this mechanism, 400 Spartiate dead out of reach.** The Spartiates have about 58 files, 116 engaged.
  - At the top of the documented collapse rate (0.03 per engaged man per minute) they lose 3.5 men a minute. 400 dead at kill 0.5 needs about 230 min of driven contact.
  - Locally, Spartiates dead stays at a 1-8% median. Xenophon's figure needs most of the killing to happen at and after the break (collapse_k, pursuit), or a commander fight that fires.
  - Cleombrotus is rarely struck: the leader-risk is about frac × 1.5 per hit.

## Recommendation
- **F alone is neutral, so do not make it a default yet.** At 24 seeds it scores +5.4, inside the ±10 band. It is a large, consistent win at Pydna (+11.8), paid for by Cannae (-4.5), Thermopylae (-3.8) and Cynoscephalae (-3.4).
- **If E + order_stick is adopted, turn F on with it.** At 4 seeds it scores +29.9 against E + stick, which is BETTER. It recovers Pydna (+22.5) and lifts Leuctra (+7.4). The bundle is still -30 against base, because E + stick costs -60.
- **Next.**
  - Make the disorder term exempt loose-order and warband troops whose normal cohesion is below a closed phalanx's, or gate it by `files_intact` with a per-formation reference. Cannae's Gauls are the main cost.
  - Look at the -4 to -6 at Austerlitz with bayonet-era melee, possibly by scaling `leth_k` by the share of men holding shock weapons.
- **Sources.** No new primary sources were fetched; the citations come from docs/research. No subagent or Haiku tool was available in this session.
