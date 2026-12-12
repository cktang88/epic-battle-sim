# Which historical losses limit each battle score?

Each of the 15 [battle scenarios](../../../scenarios) names one or two existing
end-of-battle loss checks in `grading.outcome_checks`. These 25 checks set an
upper limit on each run's fidelity. A replay can reproduce the deployment and
winner yet miss the scale of the defeat.

At **Cannae**, the lower bound for Roman deaths is 60% of 64,110, or 38,466.
With 9,000 Roman deaths the score can reach at most **23.4 out of 100**
(100 × 9,000 / 38,466). Capturing enough men to meet the separate combined
loss band cannot lift that limit.

## Reading the limits

Inside a selected band the checkpoint allows the full 100 points. Below the
band the ceiling is 100 times the observed count divided by the lower bound.
Above the band it is 100 times the upper bound divided by the observed count.
The [judge](../../../crates/sim/src/fidelity.rs) computes the lowest ceiling.
The [CLI](../../../crates/cli/src/main.rs) limits each run’s weighted score to
that ceiling before averaging the scores across runs. A missing selected observation gives zero credit.
No extra checkpoint weight is added.

Percentages use the scenario's starting strength for the specified side or
command. **Casualties** combine killed, wounded and captured. Prisoners include
accepted surrenders. Men dispersed or withdrawn from the map count in none of
those categories. The bands are modelling choices. The links below give the
source notes and limitations for each choice.

## Selections

| Battle | Selected checks and bands | Historical basis and limits |
|---|---|---|
| [Agincourt](../grading/agincourt.md) | `fr_killed_total` French dead 30–50% | Estimates of roughly 4,000–6,500 deaths among 13,200 French include prisoners killed later. The simulation omits that later killing. Adding the initial prisoner count to those estimates could count some men twice. |
| [Austerlitz](../grading/austerlitz.md) | `loss_allies` Allied casualties 24,000–40,000 and `loss_french` French casualties 6,500–11,000 | Roughly 16,000 Allied dead and wounded plus 11,000–12,000 prisoners compare with about 9,000 French casualties. The sources reviewed give no comparable Allied death count alone. |
| [Cannae](../grading/cannae.md) | `rom_killed_livy` Roman dead 60–85% and `rom_losses` Roman dead or captured 55–95% | Livy 22.49 gives 42,700 or 48,200 deaths across editions. The combined check includes field prisoners and can constrain excessive captures. Its lower bound is redundant when the death check passes. The limits overlap and never add together. The garrison in [Polybius 3.117](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/3*.html#117) and later camp surrenders fall outside the field army. |
| [Cowpens](../grading/cowpens.md) | `cp_br_captured` British prisoners 45–60% and `cp_br_killed` British dead 8–11% | Much of Tarleton's force became prisoners. The accounts range from 531 to 712 prisoners and converge near 110 dead. The rounded prisoner band admits 532–709 whole men of 1,182. It includes captures during pursuit. One battalion's surrender cannot establish the army total. |
| [Cynoscephalae](../grading/cynoscephalae.md) | `cyn_mac_killed` Macedonian dead 25–36% and `cyn_rom_killed` Roman dead 1.9–3.2% | [Polybius 18.27.5–6](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/18*.html#27) gives about 8,000 and 700 respectively. He describes collecting prisoners the following day. Livy 33.10 draws on Polybius, so agreement gives little independent confirmation. |
| [Gaugamela](../grading/gaugamela.md) | `per_losses` Persian casualties 20–70% and `mac_losses_abs` Macedonian casualties 100–3,500 | These broad bands test the disparity in losses. Confidence in their endpoints is low. [Diodorus 17.61](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Diodorus_Siculus/17C*.html#61) reports more than 90,000 Persian dead against 52,960 modelled men. The Persian bounds are scenario estimates. The Macedonian allowance includes wounded and excludes horses. |
| [Hastings](../grading/hastings.md) | `en_losses` English dead 38–70% and `nm_losses` Norman dead 10–30% | Secondary estimates put English deaths near 4,000 and Norman deaths near 2,000. Both sides suffered heavy losses. The figures have weak support for precise limits, especially for the Normans. No early estimate for a single wing limits the score. |
| [Hydaspes](../grading/hydaspes.md) | `hyd_ind_killed` Indian dead 32–68% | [Diodorus 17.89](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Diodorus_Siculus/17E*.html#89) reports over 12,000 deaths. Arrian 5.18 implies nearly 23,000. The band covers both on a strength of 35,500. Arrian's Macedonian infantry count covers only the first attack. |
| [Leuctra](../grading/leuctra.md) | `lacedaemonian_wing_dead` Lacedaemonian wing dead 36–50% | Xenophon, *Hellenica* 6.4.15, reports nearly 1,000 Lacedaemonian deaths. The 2,300 men under `spartan_army` represent this wing. The 700 Spartiates are part of it. An army-wide percentage could conceal losses falling on the much larger allied contingent instead. |
| [Marathon](../grading/marathon.md) | `mar_greek_killed` Greek dead 1.2–3% | [Herodotus 6.117](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Herodotus/6C*.html#117) specifies 192 Athenians. The 120–300 band allows for the other Greeks represented. Herodotus gives 6,400 Persian deaths. The [alternative estimates](../crosscheck/marathon.md) of 1,000–2,000 lie well below the existing band. Persian losses still affect the weighted score. |
| [Pharsalus](../grading/pharsalus.md) | `pom_killed` Pompeian dead 6,000–15,000 and `cae_killed` Caesarian dead 200–1,200 | The wide bands span Pollio, Caesar (*Civil War* 3.99) and [Appian 2.82](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Appian/Civil_Wars/2*.html#82). Appian explicitly lacks auxiliary counts, so comparison to whole sides is approximate. Caesar's prisoners include the next morning's surrender. |
| [Pydna](../grading/pydna.md) | `pyd_mac_killed` Macedonian dead 55–85% | Livy 44.42 and [Plutarch, *Aemilius* 21](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Plutarch/Lives/Aemilius*.html#21) give about 20,000 to over 25,000 deaths. Both accounts favour Rome. The 11,000 prisoners include fugitives who reached Pydna. The tiny Roman death estimates are especially uncertain. |
| [Thermopylae](../grading/thermopylae.md) | `spartans_killed` Spartan dead 90–100% and `thespians_killed` Thespian dead 85–100% | [Herodotus 7.202, 222–225](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Herodotus/7D*.html#222) describes the fate of two distinct contingents, 300 Spartans and 700 Thespians. Whole-battle totals cover earlier days. The simulation covers the final day. |
| [Waterloo](../grading/waterloo.md) | `fr_casualties` French casualties 36–56% and `wellington_casualties` Wellington's casualties 22–34% | French estimates vary in their treatment of prisoners. Wellington's roughly 17,000 losses include about 3,300 missing. The model fields smaller forces and excludes deserters from casualties. Wellington's command excludes Blücher, whose losses are scored separately. |
| [Zama](../grading/zama.md) | `zm_car_killed` Carthaginian dead 37–60% and `zm_rom_killed` Roman dead 2–8% | [Polybius 15.14.9](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/15*.html#14) gives 20,000 Carthaginian and over 1,500 Roman deaths. The reported near-equal number of Carthaginian prisoners leaves little room for survivors in a force of 40,500. The [strength discrepancy](../crosscheck/zama.md) limits that comparison. |
