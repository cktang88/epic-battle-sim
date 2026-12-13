# Leuctra guard and camp replay

At `aba6061`, **seed 1** reproduces the early allied withdrawal in the [older seed 3 review](combat_review.md#leuctra). The inner mora broke at 13:10:56, the allies received a camp order four seconds later and the first formed allied body reached camp at 13:19:18. At 14:30 there were 7,000 allies, 499 cavalry and no formed men of the king’s wing there. The army broke at 14:44, replacing the allied destination with an off-map goal. The Boeotians took camp at 14:56. The guard fled at 14:58:04.

## Approach and command

| Seed | Extension order | Turning seconds | Reversal pairs | First Band contact | Outer cohesion | Guard vs column seconds | King risk ticks with printed p > 0 |
|---|---|---:|---:|---|---:|---:|---:|
| 1 | 13:05:00 | 156 | 0 | 13:08:30 | 1.00 | 5,134 | 118 |
| 2 | 13:05:40 | 66 | 0 | 13:07:30 | 1.00 | 9,698 | 106 |
| 3 | 13:06:30 | 6 | 1 | 13:07:44 | 0.99 | 9,050 | 109 |
| 4 | 13:05:10 | 0 | 1 | 13:06:52 | 1.00 | 3,224 | 64 |

Turning counts two-second ticks with a heading change strictly between 0° and 90° from the extension order until first standing Band contact. A reversal pair turns over 90° twice in consecutive ticks and returns to within 30° of the initial bearing. These are motion diagnostics. In seed 3 the outer right turned from −0.1° to 179.9° at 13:06:30 to march toward (1760, 1720), then back to 7.8° two seconds later to face the Band closing at 2.2 m/s, 172 m away. Net displacement was 0.8 m. It waited until the attack order at 13:07:30. Seed 4 also reversed twice over 0.8 m.

The king was inside the guard’s nominal rectangle at every standing column contact before first guard flight in all four runs. Seed 3 recorded 2,818 risk evaluations on 2,808 ticks. Only 109 ticks had a positive probability at the log’s four-decimal precision. Multiple evaluations on one tick can share a random draw. Neither the king nor Deinon took a hit in that run. In seeds 1 and 2 Deinon died and a successor took command 40 minutes later. The snapshot leader position tracks the appointed man, so the audit uses death or departure and the matching succession event to bound an interruption. A wound alone cannot show evacuation.

## Camp versus fallback

Seed 3’s fleeing horse first entered camp at 13:07:14. Formed horse were there from the first observed rally in camp at 13:16:12. Only 498 horse stood there at 14:30. The guard never fled, and the allies received no camp order. The scenario defines a camp zone and an allied withdrawal target. It assigns no refuge to the side.

Two additional cases were selected for observed collapse, so they give no prevalence estimate. In seed 15 the king died on the guard’s rout tick at 13:42. The risk log shows the guard already routing on the fatal roll. The first post-flight stand at 13:54:48 was a formed withdrawal **through** camp toward (1671, 4971) off map. It lapsed at 14:01:08. In seed 24 the guard rallied inside camp at 14:04:44 and the stand lapsed at 14:11:04. Neither case shows retention. An appointed refuge after defeat would need a separate test from the early horse fallback.

## Combined trial

The trial CLI (SHA-256 prefix `bac1247573b6`) included the approaching-front check in `4f73079` alongside other combat and command changes. These are paired results for the same scenario and public seeds. They cannot isolate the effect of one rule.

| Seed | Turning seconds | Reversal pairs | First Band contact | Outer cohesion | Guard vs column seconds | King risk ticks with printed p > 0 |
|---|---:|---:|---|---:|---:|---:|
| 1 | 156 | 0 | 13:08:30 | 1.00 | 8,802 | 83 |
| 2 | 66 | 0 | 13:07:30 | 1.00 | 10,332 | 63 |
| 3 | 14 | 0 | 13:07:44 | 0.99 | 8,722 | 114 |
| 4 | 0 | 0 | 13:06:48 | 1.00 | 8,050 | 18 |

Both reversal pairs disappeared. In seed 3 the outer right held its ground for all 60 seconds of the extension order. First Band contact and cohesion were unchanged. The first fleeing horse still reached camp at 13:07:14. No trial recorded a guard rout, a Spartan army break or a hard violation. All four ended in Spartan victories. The baseline’s seed 1 collapse disappeared. In trial seed 2 the king died at 14:44:06, the allies received a camp order four seconds later and a successor took command at 15:24:06. The allies reached camp while the guard still fought.

**Seed 4 regressed.** First column contact with the guard moved from 13:08:42 to 13:45:00. At 13:06:42 guard #10 dropped its charge against the column when the Band became the front enemy. It stayed idle under Attack through 13:38:06. In all 943 preceding tick positions, outer right #11 crossed the line from the guard’s centre to the Band, while no friendly rectangle crossed the line to the column. The column had contact with the inner mora on 939 of the 943 idle ticks. This is consistent with `decide_attack` selecting the closer enemy before `screening_friend` halts the charge. A clear centre line alone cannot establish room for the entire formation.

**Three ways through camp.** In the same build the Spartan army broke in only seeds 16 and 79 of 1–80. In seed 16, 665 steady guards crossed camp under an orderly withdrawal from 13:44:04 through 13:52:14. Their destination was (1608, 4689), beyond the southern map edge. They left the field at 13:57:18 without routing, so the post-flight audit correctly reports `no flight`. In seed 79 the guard fled through camp and had left the field by 13:25:22, before the army broke at 13:30. In seed 39 the army never broke. The guard fled, rallied in camp at 15:48:20 and resumed its old attack at 15:53:22. It left camp at 15:58:12. Only the allies had a scripted order to retire to camp. None of these guard movements ended in a sustained defence there.

## Follow-up trial

The follow-up CLI (SHA-256 prefix `5ec13712411e`) kept an open charge when a nearer opponent was screened by a friend. It also included contact changes, so the comparison covers the combined build.

| Seed | First column contact with guard | Standing contact seconds before flight or end | Guard flight | Spartan army break | Winner |
|---|---|---:|---|---|---|
| 1 | 13:10:04 | 2,744 | 14:28:44 | 14:31:30 | Boeotian |
| 2 | 13:06:28 | 6,752 | — | — | Spartan |
| 3 | 13:07:20 | 9,976 | — | — | Spartan |
| 4 | 13:13:16 | 9,614 | — | — | Spartan |

Neither reversal pair returned. In seed 4 at 13:06:42 the guard kept charging the column despite the nearer Band. In the same 943 ticks previously spent idle, it now spent 60 charging, 821 in melee, 45 in a lull and 17 idle. The Band reached the guard before the column did.

In seed 1 the king’s wound coincided with guard flight, leaving the order of those events unresolved. At 14:30 only 7,000 allies and 499 horse stood in camp. The inner mora rallied there at 14:33:50, then 542 guards rallied at 14:35:02. They withdrew toward (1484, 5041), ending the stand at 14:45:34. The Boeotians took camp at 15:06.

## Intermediate ranks build (`67c9e1c`)

This CLI (SHA-256 prefix `dc922ceadb7e`) matched all four first column contact times above. In seed 4 the guard kept charging at 13:06:42 and was idle for only 17 of the same 943 ticks. In seed 1 the wavering guard stayed idle under Attack from 15:26:28 to 16:00.

Only seed 3 ended in a Boeotian victory. The king was wounded at 15:48:10. The army broke at 15:51, diverting the allies from camp. The guard began moving toward an off-map goal at 15:53:06 and routed at 15:57:38. Camp was empty of formed troops at 16:00. The guard never entered camp in any of the four runs.

## Final build

The seed 4 snapshot files were identical for `dress` (SHA-256 prefix `688ab3676605`) and `grid` (`bdbbf5ed508f`). The guard’s **99-minute wait** under Attack began at 13:06:06. Outer right #11 blocked the lines to both the column and the Band before the guard could charge the column. The line between the guard and column centres opened around 14:04:16, but the column stayed 114–192 m away during that opening. The first clear line within the 70 m charge limit came at 14:45:20. The guard charged two seconds later, made contact with the column at 14:45:54 and first exchanged blows with it at 14:46:08.

## Reproduction

Use the matching CLI and scenario. The [supplement](../../../scripts/analysis/guard_retreat.py) prints one JSON object per file with times in seconds from 13:00. It requires every tick from deployment. Missing event fields indicate no observation. Camp totals count formed body centres, with zero groups omitted. The [independent audit](../../../scripts/analysis/leuctra_audit.py) supplies the flight and retention rules. Both leave historical scoring unchanged.

```sh
for seed in 1 2 3 4 15 24; do
  BSIM_DEBUG_LEADER='King Cleombrotus' BSIM_DEBUG_EL='Lacedaemonian mora (outer right)' \
    target/fastrel/battlesim run scenarios/leuctra.json --seed "$seed" \
    --snap "$seed.snap" --snap-every 2 > "$seed.log" 2> "$seed.err"
  awk '/^leader_risk / && !/ p=0.0000 / {ticks[$2]=1} END {print length(ticks)}' "$seed.err"
done
python3 -B scripts/analysis/guard_retreat.py 1.snap 2.snap 3.snap 4.snap 15.snap 24.snap
python3 -B scripts/analysis/leuctra_audit.py 1.snap 2.snap 3.snap 4.snap 15.snap 24.snap
python3 -B -m unittest scripts.analysis.test_guard_retreat scripts.analysis.test_leuctra_audit
```
