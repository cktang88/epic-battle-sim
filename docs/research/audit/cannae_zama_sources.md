# Cannae and Zama deployment and orders

The passages below use W. R. Paton's translation of Polybius and Canon Roberts' translation of Livy. Coordinates are metres in each scenario's map frame. Neither author supplies clock times for these movements.

## Cannae

[Polybius 3.116.5–8](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/3*.html#116.5) distinguishes the two mounted wings. The Numidians hold the Roman allied horse in play until Hasdrubal comes from the river side. When the allies flee, he leaves the pursuit to the Numidians and takes his own squadrons against the legions. [Livy 22.48, last paragraph](https://en.wikisource.org/wiki/From_the_Founding_of_the_City/Book_22#48) sends **some** Numidians after the fugitives and the Spanish and Gallic horse to aid the Africans. The scenario models the Numidians as one command. It cannot recover the size of the detachment from these accounts.

The Numidians and their opponents both span x 3205–3745. The 06:45 attack by `car_cav_r` on `rom_cav_l` now permits pursuit. The former 07:00 conditional order redirected them to `rom_inf_l`. Removing it leaves just one scripted order to that wing. Hasdrubal's separate crossing and rear attack remain conditional on the respective cavalry defeats.

Reissuing the cavalry target at the old gate could interrupt a chase. With default `routed_k = 3`, the 0.5 gate remembers peak beaten strength, including bodies gone after breaking. The enemy may have no fighting centroid left, and a fresh order clears the current quarry (`command.rs`, `resolve_target` and `apply_to_element`). The standing order leaves local pursuit to the existing free doctrine. Extended wing pursuit requires a fleeing mounted target with at least half its command currently beaten (`tactics.rs`, `wing_pursuit`). Subsequent recall remains possible once the quarry has left. This does not guarantee that Hasdrubal arrives before the allied horse break.

[Polybius 3.115.6–9](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/3*.html#115) describes earlier contact in the centre. Facing decreasing y, the Gallic apex at y 2000 projects 120 m beyond the Libyan blocks at y 2120. That estimate already allows earlier contact despite simultaneous Roman advance orders. The account gives no separate wing delay.

## Zama

[Polybius 15.11.1–3](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/15*.html#11) puts the elephants in front of the entire force and lists the Balearic Islanders among the mercenaries behind them. [Livy 30.33](https://en.wikisource.org/wiki/From_the_Founding_of_the_City/Book_30#33) gives the same sequence. The sources allow intermingling with the other mercenaries. The scenario keeps the separate open-order slinger command to avoid superimposing two formations.

Facing decreasing y, the elephants stand at y 1750 and the other mercenaries at y 1810. Moving the slingers from y 1720 to the midpoint y 1780 preserves the estimated 30 m interval on the correct side. Nominal depths from `crates/sim/data/common.json` are 8, 24 and 7.2 m respectively in front-to-back order, leaving 14 and 14.4 m clear at deployment. The map is featureless grass. The slinger slots span x 1950–3650, between cavalry wings ending at 1870 and starting at 3740. There is no artillery.

[Polybius 15.12.1–6](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/15*.html#12) has the Numidians already skirmishing before the elephant advance. Masinissa exploits disorder on the Carthaginian left, then Laelius charges on the opposite wing. The common 07:02 cavalry orders compress that sequence. Neither a precise delay nor an inevitable elephant panic follows from the account. These orders and the slingers' subsequent skirmish order remain modelling assumptions.
