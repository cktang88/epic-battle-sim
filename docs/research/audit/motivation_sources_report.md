# Negative motivation values: a source check (mv_, 2026-12-02)

Base: origin/main 6f430aa (unwilling_k adopted). Data only: no engine change.

## Why

unwilling_report.md made `motivation` < 0 lower a body's will to close (w = 1 + min(motivation, 0) against a
steady enemy). Before that, a negative value only shaded starting morale and the rout threshold. Now it changes
whether a body presses a charge home. That report flagged two sets of negative values as unsourced design values:
Zama's mercenaries and Austerlitz's Austrians. This pass checks them against the sources and scans the other 13
scenarios.

[V] = read in this pass: Polybius 15 (Paton, LacusCurtius), Livy 30.33-34 (Roberts, Wikisource), Appian Pun. 44
(White, livius.org), Stutterheim, *A Detailed Account of the Battle of Austerlitz* (1806, Pine Coffin transl. 1807,
Project Gutenberg 66641, full text). [S] = secondary.

## 1. Zama

| Body | Before | After | Source | Derivation |
|---|---|---|---|---|
| Ligurians & Celts W, E (24 bodies of 360) | -0.2 (design: conduct/zama.md "mercenaries are low quality") | **0.05** | Polybius 15.13.1 [V]: "the mercenaries at first prevailed by their courage and skill, wounding many of the Romans". Livy 30.33.8-9 [V]: the auxiliaries were promised pay and "the far greater inducement of the booty"; the Gauls were stirred by "their instinctive and peculiar hatred of the Romans"; the Ligurians were told to "look upon the fruitful plains of Italy as the rewards of victory". Appian Pun. 44 [V]: on Octavius' wing, "where the hostile Celts and Ligurians were stationed, a doubtful battle was going on". Polybius 15.11.4 [V]: their officers were to promise them victory, relying on Hannibal's presence. | No source makes them unwilling at the start. They were paid men with booty in view and no home at stake, so not the positive end of the scale either. The value comes from precedent: the same peoples in the same paymaster's line at Cannae (`cannae.json` Gauls, 0.05). |
| Balearic slingers (6 bodies of 500) | -0.1 (design) | **0.1** | Polybius 15.11.1 [V]: Balearic Islanders among the 12,000 mercenaries; Livy 30.33.8 [V]: pay and booty | Precedent: Hannibal's Balearic slingers at Cannae (`cannae.json`, 0.1). |

**Not encoded: the betrayal.** The second line "behaved like cowards, never coming near their mercenaries nor
attempting to back them up" (Polybius 15.13.3 [V]). Livy 30.34.5-7 [V] has them fall back, and the auxiliaries
"suddenly broke and turned tail". This is something that happened during the battle, not a starting input, so
no trigger was written for it. The second line's refusal is already scripted as a hold. Livy's "much more agility
and nimbleness of foot than actual fighting strength" (30.34.3) reads as skill, not will, and experience was left
at 0.3 (as circ_zama_report.md item 5 decided).

## 2. Austerlitz

The 26 bodies at -0.2 were in three commands: Kienmayer's advance guard (9 unit groups, of which 3 are Russian: the
Mariupol and Pavlograd hussars and a jager regiment), Kollowrath's two Austrian brigades (12), and Liechtenstein's
Austrian cuirassiers and dragoons (5). The Russian line was at 0.1 and the Russian Guard at 0.4.

What the source says. Stutterheim wrote the official Austrian account and commanded a brigade in Kienmayer's
advance guard [V]:

- **Kienmayer.** His corps was "the remains of his corps" (campaign veterans). At Tellnitz the Szekler
  battalions "attacked with spirit", "were fighting with great courage", "fought with the greatest obstinacy;
  above two-thirds of them being killed or wounded", and "Twice the Austrians were repulsed; and twice they again
  advanced". O'Reilly's light horse, cut up by guard artillery, went on covering the retreat "with the greatest
  intrepidity".
- **Kollowrath.** His infantry was "composed of the 6th Battalion, recruited, armed, and organized about a month
  before". On the Pratzen "the first Austrian Battalions made their attack on the enemy with coolness and
  intrepidity, although they were entirely composed of new levies", and "the regiment of Saltzbourg, and the
  Battalion of Auersperg, fought with much courage". The Austrians "conducted themselves every where with
  constancy and animation". Only the 6th battalions of Wurtemberg and Reuss-Graitz "were in confusion at the
  time when the fourth column was defeated", which happened in the rout and is a battle event. napoleon.org
  (Sigler 2011) [S] agrees: "formed mostly of unhealthy soldiers or untrained recruits from the 6th (depot)
  battalions".
- **Liechtenstein.** Caramelli "made a charge with the Cuirassiers of the regiment of Lorraine upon the enemy's
  infantry", checking the French. The Nassau regiment attacked the French infantry. The horse covered the 4th
  column's retreat.
- **The whole army.** At Olmutz it was "almost destitute of provisions", with plundering and slack discipline. That
  hardship fell on the Russians as much as the Austrians, so it belongs in `rest` (Allied 0.5-0.6 already), not in
  a difference of will.
- **Kutuzov's reluctance.** This was the commander's caution, already encoded as leader caution 0.95. It is not
  the men's will.

Is a uniform -0.2 defensible? No. No source gives any of these bodies less will to close than the Russian line,
and the Austrian account describes all three commands closing with spirit. What Kollowrath's men lacked was
training, which is `experience`.

| Command (bodies) | Before | After | Derivation |
|---|---|---|---|
| Kienmayer's cavalry and infantry (9) | motivation -0.2 | **motivation 0.1** (`sourced` blocks) | The Allied line's value: no difference in will is sourced. Experience 0.35 is unchanged (no source gives a value). |
| Kollowrath's brigades, Jurczik and Rottermund (12) | motivation -0.2, experience 0.35 | **motivation 0.1, experience 0** | Motivation is the Allied line's value. Experience 0: "recruited, armed, and organized about a month before", "entirely composed of new levies" put them at the schema's raw-recruit end (`experience`: raw recruits 0), the value used for Leuctra's horse raised on the day and Zama's hastily collected elephants. |
| Liechtenstein's Austrian horse (5) | motivation -0.2 | **motivation 0.1** | The Allied line's value. |

Caveat: Stutterheim is partisan. The Russian accounts that blame the Austrians (Langeron, Mikhailovsky-Danilevsky)
were not read in this pass [U]. Duffy and Goetz were not available online. The Russian line's own 0.1 and the
Guard's 0.4 are design values, but they are not negative and were not in scope.

## 3. Other scenarios: every remaining negative motivation

| Battle | Body | Value | Source status | Action |
|---|---|---|---|---|
| Leuctra | Peloponnesian allies (`sourced` -0.5; command -0.3) | -0.5 | Xen. Hell. 6.4.15, Paus. 9.13.9 [V, circ_leuctra]. The command's -0.3 is overridden on every unit | none |
| Leuctra | Lacedaemonian horse | -0.2 | Xen. Hell. 6.4.11 [V, circ_leuctra]: riders "least strong of body and least ambitious". Sourced in sign; the magnitude is design | none (sign sourced, no source for a value) |
| Thermopylae | Thebans | -0.5 | Hdt. 7.222 [S]: held as hostages against their will | none |
| Agincourt | French rearguard foot, both bodies | -0.1 | conduct/agincourt.md 317: an assumption for a leaderless group (Barker pp. 281-282) [S]. Monstrelet [V, conduct doc] has the rearguard fly on seeing the defeat (a battle event), while the 600 "with some difficulty retained" made "a gallant charge" | not changed: the sources pull both ways and give no value. Neither body charges in the sim, so unwilling_k leaves them byte-identical |

The other 9 scenarios (Cannae, Cowpens, Cynoscephalae, Gaugamela, Hastings, Hydaspes, Marathon, Pharsalus, Pydna,
Waterloo) have no negative motivation.

## 4. Results (`battlesim eval`, battle fidelity, 2 x 16 seeds)

| Battle | Seeds | Before | After | Winners before -> after |
|---|---|---|---|---|
| Zama | 0-15 | 76.8 | 75.9 | rom 16 -> rom 15, car 1 |
| Zama | 16-31 | 76.3 | 78.9 | rom 16 -> rom 16 |
| **Zama** | **32** | **76.6** | **77.4** | |
| Austerlitz | 0-15 | 73.8 | 73.0 (motivation only: 73.0) | fr 16 -> fr 16 |
| Austerlitz | 16-31 | 72.7 | 72.5 | fr 15, al 1 -> fr 15, al 1 |
| **Austerlitz** | **32** | **73.3** | **72.8** | |

After rebasing onto 29a5fb7 (eleph_amok_k, which changes Zama), Zama at seeds 0-15 went 77.9 -> 77.6 and
winners stayed rom 16 -> rom 16. Austerlitz has no elephants.

Both changes are within single-battle seed noise and neither is WORSE (16-seed threshold: 20 on the summed delta).
No other battle reads these files.

Key checkpoints (pass rate over 32 seeds):

- **Zama.** `mercs_break` 100% -> 100% (the willing mercenaries are still beaten by the hastati in the window).
  `zm_rom_killed` 25% -> 47%: Roman losses p50 4.0% -> 4.5% (seeds 0-15), closer to Polybius' 1,500 of 35,460
  (4.2%). The mercenaries now cost the hastati what Polybius 15.13.1 says ("wounding many of the Romans").
  `zd0830_car_vets` 53% -> 84%, `k_vets_clash` 25% -> 38%, `k_cav_rear` 3% -> 9%. `zd0730_rom_hast` 94% -> 84%.
  Carthaginian loss p10 79.7% -> 24% on seeds 0-15: one seed in which the Carthaginians held.
- **Austerlitz.** `k_col4_surprised` 100% -> 100% and `dp_col4_plateau` unchanged. `col4_counter` (the 4th
  column routed by 11:30) 38% -> 19%: the willing new levies now hold the Pratzen longer than Stutterheim's "about
  two hours". `dp_friant_goldbach` 53% -> 22%, `k_telnitz` 28% -> 0%. First contact is unchanged at 07:33; the
  fail is in another part of that check. `telnitz_french` 0% -> 9%, `k_rapp` 3% -> 13%, `k_vandamme` 3% -> 9%.
  The mix moves both ways, as noise would.

## 5. Gate

- `battlesim inv` on Zama and Austerlitz, seeds 1-4: every count is 0 (Zama checked again after the rebase) (friend_ovl, friend_xcross, enemy_in, fug_in,
  cap_viol, disp_viol, leader_viol, initial_ovl, friend_stuck).
- Data only. No engine code changed, so the realism audit inputs are unchanged apart from these two scenarios.

## 6. What remains

- **The 4th column holds too long.** With the Austrians willing and raw, the column still holds the Pratzen past
  11:30 in most seeds. Experience 0 does not make raw men break sooner here. The early collapse in the sources
  came from being caught in column, in the act of forming, and outnumbered two to one (Stutterheim: "12,000 men
  were attacked by 24,000"). That is the geometry and timing of the surprise, not a missing input.
- **Russian accounts.** Langeron's memoir and the Russian official history, which blame the Austrians, are not
  checked. If they give a sourced reluctance for named Austrian bodies, it would be a per-body input.
- **Allied line values.** The Russian line's 0.1, the Guard's 0.4, and Kienmayer's and Liechtenstein's
  experience 0.35 are design values. They are not negative, so they were out of scope.
- **Zama's betrayal.** The mercenaries turning on the second line (Polybius 15.13.4-5) is a battle event that
  only an engine mechanism could carry (being refused passage by one's own reserve). It is not a starting value.
