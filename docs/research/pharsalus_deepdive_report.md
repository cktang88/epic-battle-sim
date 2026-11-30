# Pharsalus deep dive (worktree on main 938d577)

## Result
Turn on the new switch **`chief_leaves: 1`** (Tuning, default 0). It only acts on a `leave_field` order marked
`"with_chief": true`, and the patch sets that flag on Pompey's escort order in scenarios/pharsalus.json.

| eval (pod, seeds 1..N) | Pharsalus | other real battles |
|---|---|---|
| base, 8 seeds | 56.7 (Pompey wins 8/8) | - |
| chief_leaves, podab 4 seeds | 95.5 | all 14 bit-identical (+0.0 each) |
| chief_leaves, 8 seeds | 89.0 (Caesar wins 7/8) | - |

Summed real-battle delta at 4 seeds: **+38.8**, all of it from Pharsalus (podab verdict BETTER, threshold 24).
Checkpoints at 8 seeds, base -> chief_leaves: cae_wins 0 -> 88%, pom_army_breaks 0 -> 88%, pom_left_routs 50 -> 88%,
pom_left_turned 0 -> 88%, pom_right_breaks 0 -> 88%, fourth_line_holds 0 -> 50%, cae_killed 0 -> 50% (median 3,800 -> 1,235),
pom_killed 0 -> 38% (median 2,060 -> 7,410). The Pompeian army breaks at a median of 08:11, after the left wing (08:14
median rout event) and centre.

## Where the sim first left history (seed 1 traces, snap + BSIM_DEBUG_*)
1. **07:09-07:15, the pila exchange.** Caesar's first line halts at about 10 m and stands "Firing" for about 5 minutes. Its
   charge falters (p_falter 0.72-0.88). attacker_era_k exempts only heavy foot *without* missiles, and the pilum counts as a
   missile, so the charge starts from a standstill (impetus 0.34) against a standing defender (d = 0.84). The two-deep
   Pompeian overlap means a Caesarian cohort takes pila from two cohorts, and cae_c1 loses men about 4 times as fast as
   pom_c1 in those minutes.
2. **Flank threats on both end cohorts.** On Caesar's left, the 600 Pontic horse stands idle 66 m off the left cohort and
   drains it (flank 1.09 integrated; it routs at 07:24). On Caesar's right, Pompey's left overhangs it by about 66 m, and
   the end cohort wheels onto VII/X 8 (flank 0.58; it routs at 07:15). Cohort overlap within Pompey's line is only 1-2 m,
   which is negligible.
3. **The fourth line chases the horse to the map edge.** It routs the horse on schedule, but then follows rallying
   squadrons 2 km north (one cohort surrendered at y = 169) instead of wheeling on Pompey's left (doc gap 9).
4. **Decisive: Pompey's reserve lines never break.** Pompey's 2nd and 3rd lines (27,000 men) stand fresh at morale 0.91.
   Contagion is 0.003-0.011/min against recovery of 0.032/min. Pompey's escort leaves, but the army commander stays "on the
   field" for the engine, so the army-break threshold stays 0.5 x (0.85 + 0.3 x courage) = 0.53. Caesar's army grinds down
   first, and Pompey wins every run. Historically, Pompey quit the field when his horse broke and "all fled" (BC 3.94-95;
   Plut. Caes. 45.7, Pomp. 72.1; Appian BC 2.81). The research doc lists this as engine gap 3.

## Fix: chief_leaves (command.rs distribute; scenario.rs OrderSpec.with_chief; tuning.rs)
When such an order is distributed, the side's chief (chief_of(root)) is marked fled. This uses the engine's existing
response to a commander-in-chief's flight (Darius): leader_lost_shock(0.25) and army resolve 0.6. Pompey's departure is
still triggered by the same conditional order as before (pom_cav 50% routed), so no outcome or time is hard-coded. Other
scenarios are unaffected unless they set `with_chief`.

## Tried and rejected (removed from the patch)
- **falter_thrown_m = 40**: heavy foot whose only missiles are thrown weapons of at most 40 m counts as missile-less for
  attacker_era_k (Caesar BC 3.93: "threw their javelins and drew swords"). Suite: -4.6 at 4 seeds, -5.5 at 8, with Cannae
  -9.2 and -12.1 both times. Pharsalus +0.3 / +5.4 (noise). With chief_leaves, Pharsalus 89.0 -> 94.3 at 8 seeds (noise).
- **foot_shun_horse**: foot ordered against a named enemy ignores horse beyond 30 m that is not closing, and does not pursue
  routed horse. It fixes trace finding 3, but the suite scored WORSE at 4 seeds (-42.7; Cynoscephalae -20, Leuctra -4.8,
  Pydna -4.6, Pharsalus -3.5).
- **Scenario frontage variants** (8 seeds, no switch): Pontic horse moved behind the right wing 54.7 -> 62.0; Pompey's line
  shifted 60 m west plus horse moved 61.1; shift only 57.7. All within noise, and Frontinus 2.3.22 does place 600 horse by
  the river, so the deployment was left alone.

## Remaining gaps (Pharsalus with chief_leaves, 8 seeds)
fourth_line_holds 50% (finding 3: the cohorts chase rallied horse), pom_light_cut_down 62%, pom_captured 0% (next-day
surrender, by construction), domitius_killed 0%. Finding 1 (stalled pila firefight) and finding 2 (idle Pontic horse as a
flank threat) are real engine behaviours with no general fix yet. Wavering cohorts also sit idle within 16 m of a holding
enemy and never recover (contact_rec_k = 3 blow_only), which freezes half of Caesar's first line in the base runs.
