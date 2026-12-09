# Where the fidelity points go (2026-12-09)

Question (user): the changes of the last week are not moving fidelity. Why?

Data: the g1ft gate run (current defaults, 70fa4d7), 15 battles x 24 seeds in six 4-seed chunks, the eval's own
per-aspect "costs N pts" lines and its WORST CHECKPOINTS lists, averaged over the chunks.

## Trend

| Date | Mean fidelity | Seeds | Source |
|---|---|---|---|
| 2026-12-01 | 72.8 | 8 | README efdb87d |
| 2026-12-02 | 78.3 | 16 | README 8050d09 |
| 2026-12-04 | 78.6 | 16 | README 5687903 |
| 2026-12-09 (before) | 78.6 | 24 | combined_switches_report.md |
| 2026-12-09 (g1ft) | 79.5 | 24 | combined_switches_report.md |

+1.2 in a week, against a large amount of engine work (cell lattice, push, crush, army break, recovery, ~40 switches).

## Points lost per battle, by aspect (mean over the 15 battles)

| Aspect | Points lost / battle | Share |
|---|---|---|
| disposition (where commands stand and face at documented moments) | 7.6 | 37% |
| contact (who meets whom, when) | 6.0 | 29% |
| losses | 2.5 | 12% |
| objective (army break, field held) | 1.3 | 6% |
| leaders | 1.2 | 6% |
| physical (invariants, facing share) | 1.0 | 5% |
| event | 0.8 | 4% |

Per battle (points lost; fidelity = 100 minus roughly this):

| Battle | dispo | contact | losses | objective | leaders | physical | event | total |
|---|---|---|---|---|---|---|---|---|
| Hastings | 8.9 | 5.4 | 1.2 | 7.3 | 7.4 | 1.3 | 0.0 | 31.5 |
| Cowpens | 13.3 | 7.6 | 4.3 | 1.7 | 0.0 | 1.2 | 2.0 | 30.1 |
| Austerlitz | 8.5 | 10.4 | 3.4 | 1.0 | 0.0 | 1.3 | 0.7 | 25.4 |
| Cannae | 11.9 | 8.0 | 3.6 | 0.2 | 0.2 | 0.4 | 0.1 | 24.5 |
| Hydaspes | 8.0 | 12.4 | 1.4 | 0.0 | 0.2 | 1.2 | 0.7 | 24.4 |
| Leuctra | 6.5 | 4.7 | 4.7 | 0.7 | 2.7 | 1.2 | 0.5 | 20.9 |
| Cynoscephalae | 8.3 | 3.5 | 2.1 | 2.4 | 0.2 | 1.2 | 0.5 | 20.6 |
| Zama | 10.0 | 5.5 | 2.0 | 0.5 | 0.0 | 0.5 | 0.4 | 19.1 |
| Pharsalus | 4.5 | 7.2 | 2.1 | 2.0 | 0.8 | 0.7 | 1.6 | 18.9 |
| Waterloo | 9.2 | 4.4 | 0.6 | 1.0 | 1.3 | 1.2 | 0.8 | 18.6 |
| Pydna | 8.8 | 2.4 | 3.0 | 0.0 | 0.0 | 1.1 | 1.4 | 17.1 |
| Gaugamela | 4.8 | 8.0 | 1.0 | 0.2 | 0.1 | 1.3 | 1.2 | 16.5 |
| Agincourt | 5.1 | 4.8 | 3.0 | 0.4 | 1.6 | 0.5 | 0.3 | 15.7 |
| Marathon | 4.6 | 2.7 | 2.5 | 0.0 | 1.4 | 0.9 | 1.7 | 13.9 |
| Thermopylae | 2.2 | 2.5 | 2.1 | 1.5 | 2.4 | 0.2 | 0.0 | 11.0 |

## Diagnosis

1. **Two thirds of the lost points are disposition and contact: manoeuvre, not combat.** Most of the last week went into
   how a fight resolves once bodies meet (push, crush, packing, recovery in contact, army-break drain). That moves
   losses, objective and some leader checks, about a quarter of the lost points, and only indirectly.
2. **Within the worst checkpoints, error by kind** (points attributed where that z-term is present): contact timing
   73, disposition position 69, disposition facing 47, physical facing share 11, everything else < 5.
3. **Contact timing fails two ways:**
   - **Contact comes too early.** First contacts arrive 25-90 min ahead of the sources: Hydaspes k_alex_left 08:06
     vs 08:50, k_horsearch 07:48 vs 08:40; Cannae k_hasdrubal_rear 06:59 vs 08:30; Pharsalus k_fourth_horse 07:17 vs
     07:40. Approach, deployment and skirmish phases run too fast.
   - **The second-phase blow never lands.** The reserve or flank stroke never makes contact: Austerlitz k_rguard,
     Hydaspes k_coenus_rear, Gaugamela k_second_baggage, Pharsalus k_fourth_left_rear, Agincourt k_rear_charge,
     Cynoscephalae k_tribune_rear (late). These are the detached manoeuvres that decide battles.
4. **Facing errors are large and often near 180 deg:** Cynoscephalae mac_right 6 vs 180, tribune 315 vs 180; Cowpens
   71st 180 vs 20; Agincourt rear 73 vs 180. Some bodies are fugitives or stragglers sampled as "the command", some
   may be engine facing (march facing kept at the halt), some may be grading-frame errors (S6 found two at Hydaspes).
   Any of the three is a general fix worth tens of points across the suite.
5. **The gate measures what it should, but single switches aimed at combat details move a battle 1-3 points.** That
   is inside 4-8 seed noise, so most fail or are held, and the ones that pass add +0.5 to +1 to the mean.

## What changes

Re-point the free sessions at the biggest buckets, with suite-wide general mechanisms:
- **A. Disposition facing and position audit, suite-wide.** For every disposition check with facing z > 2 or position
  z > 2, classify the cause:
  - sampling, i.e. fugitives or remnants counted as the command;
  - engine facing at the halt or in contact;
  - a grading-frame error. Correct a frame error only with sources.

  Then fix each class generally.
- **B. Approach tempo.** Why first contact comes 25-90 min early: deployment time, dressing halts, skirmish screens
  and march rates in battle order (sourced). This is one mechanism for the whole suite.
- **C. Detached manoeuvres.** Reserve and flank strokes that never land or land early: what holds them back, what
  releases them (the scripted order's trigger), their route and speed.

Hastings (31.5 lost, S2) and Cowpens (30.1) stay battle-specific deep passes because their losses are spread across
every aspect.
