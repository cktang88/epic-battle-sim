
## Fifth landing: P7 and P4, the horse charges (engine, `horse_doctrine_k`)

**Trace (seed 1, before).**
- P7: Prince William's Prussian cavalry, ordered to attack Domon at 16:30, came within ~150 m of his line at 16:40
  and then sat there until 17:40 with its bodies `Firing`. Domon's chasseurs did the same. No charge was made.
- P4: the Union and Household Brigades rode up to d'Erlon's columns at a walk and closed by `Moving`, never
  `Charging`, so there was no impact and no break before contact.

**Root cause (general).**
- The Allied side's doctrine preset `british_line_1815` carries `attack_style: fire`. Its own note describes the
  infantry ("two-deep line sheltered behind the crest, a close volley then the bayonet, squares against
  cavalry").
- `command.rs::apply_to_element` gives every body of the side that doctrine's style, horse included.
- At Waterloo that is all 32 Anglo-Allied and Prussian bodies of horse (12,910 men).
  - Horse with carbines (light_cav, dragoon) halted at fire range and shot.
  - Horse with no missiles (br_heavy_cav) took the `Fire` branch's fallback: they walked up to the enemy and never
    charged.
- A survey of all scenarios, including tests/, finds no other battle where formed horse inherits a `fire`
  doctrine. Cowpens, Cynoscephalae and Pydna give their horse `fire_then_charge`, which still charges, so they are
  left alone.

**Sources** (Siborne, The Waterloo Campaign, 1848 [V, archive.org waterloocampaign00sibouoft]):
- Carbines belong to skirmishers and to the side receiving a charge:
  - "a cloud of Skirmishers ... did considerable mischief to the Gunners with their carbines and pistols"
    (p. 466).
  - The Guard Dragoons "received them with a tolerably effective carbine fire from their rear ranks; but the former
    charged home" (p. 551).
  - The French dragoons "met it with a volley from their carbines, but were overthrown" (p. 637).
- P7 (p. 494): "Domon now sent forward a Regiment of Chasseurs a Cheval to attack the Prussian Column ... Hereupon
  the 2nd Silesian Hussars and the 2nd Neumark Landwehr Cavalry moved through the intervals of the Infantry, and
  formed up in front ... They then advanced ... and drove back the French Chasseurs; but becoming menaced in flank,
  and observing Domon's whole Line advancing, they were, in their turn, compelled to retire."

**Engine: `horse_doctrine_k`** (tuning.rs; command.rs `apply_to_element`).
- At 1, a command doctrine's `fire` style does not apply to a formed body of horse (Kind::Cavalry that is not a
  skirmisher). It keeps its type's shock style and charges.
- An order's explicit `style` still applies. So do `skirmish` and `fire_then_charge` doctrines.
- At 0, the old behaviour.

**Seed 1 with the switch on.**
- Prince William's regiments charge at 16:40 and are thrown back by 17:00. That is Siborne's p. 494: they charge,
  then "were, in their turn, compelled to retire".
- The Union Brigade is `Charging` at 14:40.

**Results.**

| Waterloo, 16 seeds on d2054e7 | fidelity | prussians_arrive | k_heavies | k_cav_squares | k_plancenoit | blucher_casualties | hougoumont_held |
|---|---|---|---|---|---|---|---|
| k = 0 | 77.6 | 0.39 (0%) | 0.23 | 0.59 | 0.81 | 0.95 (44%) | 0.56 |
| k = 1 | **78.3** | **1.00 (100%)** | **0.33** | 0.51 | 0.67 | 0.98 (75%) | 0.56 |

- Pod A/B, whole suite: +1.9 at 4 seeds and +1.2 at 8 seeds (thresholds 40 and 28, neutral). Every battle but
  Waterloo is +0.0 to the decimal, so the switch changes nothing elsewhere. The A/B was stopped at 8 seeds and the
  16 local Waterloo seeds above stand for the rest. Adopted (default 1).
- inv 0 on Waterloo seeds 1-4 with the switch on (the only scenario it changes).
- Realism audit on Waterloo, seeds 1 and 2, k 0 -> 1:
  - drift_idle 0.0 -> 0.0 and 0.01 -> 0.0.
  - face3 11.46 -> 10.44 and 10.26 -> 10.92.
  - holes 2.66 -> 3.40 and 3.10 -> 2.74.
  - Mixed, no worse overall.

**Still open.**
- P4: the heavies now charge, but they still meet Kempt's and Pack's foot in the way (passage of lines), and
  k_heavies stays low.
- k_plancenoit falls from 0.81 to 0.67 and k_cav_squares from 0.59 to 0.51 (both above 0.5). The Prussian horse is
  now spent against Domon early instead of standing in reserve.

## Austerlitz P7 (Rapp) and P8 (ice): findings, not landed

- **Rapp's trigger is sourced.** Rapp, Memoirs (1823) pp. 61-62 [V, archive.org memoirsofgeneral00rapp]:
  - The Russian Guard advanced "without the movement being perceived by Napoleon ... A discharge of musketry was
    soon heard: a brigade, commanded by General Schinner, had been penetrated by the Russians. Napoleon ordered me
    to take the Mamelukes, two squadrons of chasseurs, and one of grenadiers".
  - When he arrived, "the enemy's cavalry was in the midst of our square".
  - Stutterheim pp. 110-111 agrees: the Horse Guards took the eagle of a battalion of the 4th before Rapp's
    grenadiers arrived.
- **Trial.** `routed {schiner, 0.16}` (one battalion of six) in place of `any {vandamme 0.2 routed, rguard_cav
  engaged}`.
  - 8 seeds: 73.9 -> 73.8, k_rapp 0.41 -> 0.25.
  - Not adopted. In the sim, Schiner's brigade has gone east to x 8400-9500 by 12:00, past the Russian Guard, and
    is never broken, so Rapp is not sent.
  - The earlier phase, where Vandamme's left stands when the Guard attacks, has to be fixed first. The trigger
    patch is kept for then.
- **The Satschan ice.**
  - Stutterheim p. 122 [V]: "Many of the fugitives betook themselves to the lake, which was frozen over, but not
    sufficiently so to prevent many from perishing in it. The enemy, who in the mean time had received his
    artillery, vigorously plied the fugitives with it".
  - So the source has ice that does not bear a crowd, with artillery firing on the fugitives. It does not say that
    roundshot broke the ice.
  - The map has no Satschan pond: the ponds are drawn as marsh lines. The grading has no check on it.
  - Needed: a pond feature, an ice terrain that bears a body only up to a load, and drowning losses. Recorded as
    open.
