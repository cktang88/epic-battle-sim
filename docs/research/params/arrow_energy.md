# Arrows against the bronze panoply: energy, metal, coverage (`arrow_energy_k`)

This replaces, for Persian arrows against hoplites, the unsourced `protection.missile` 0.8 (Spartiates) and 0.75
(allied and Athenian hoplites), plus `shield` 0.25, with a derivation. It uses the same energy rule as
`plate_blow_k` (melee_armor.md 7.2a), generalised to a metal factor, a rounded plate and the energy lost with range.

Grades: [V] verified in the source text; [S] secondary report of the source, not seen; [D] derived here.

## 1. Energy to defeat bronze

- **Steel.** Williams' mild-steel law, E(t) = 55 t^1.67 J, from 55, 110 and 175 J at 1, 1.5 and 2 mm (melee_armor.md
  7.2a [V]).
- **Bronze, Matthew.** C. Matthew, *A Storm of Spears* (2012) 137, 139, as quoted by Lanphier, "The bronze hoplite
  panoply and the othismos", *Greece & Rome* (2025), n. 14 [V]:
  - armour of 1 mm stops 28 ft-lb (38 J), and 1.5 mm stops 53 ft-lb (72 J), struck straight on;
  - a 20 deg strike needs 10% more energy, and a 60 deg strike 200% more.
- **Bronze, Blyth.** P. H. Blyth, *The Effectiveness of Greek Armour against Arrows in the Persian War* (PhD,
  Reading, 1977): 31.4-41.2 J to perforate the Greeks' curved bronze (Fink 2014: 184, as cited by the Greek Fire
  substack [S]).
- **Factor against steel.** 38 / 55 = 0.69 at 1 mm and 72 / 108 = 0.67 at 1.5 mm, so k = 0.67. The midpoint of
  Blyth's range, 36.3 J, against 0.67 x 55 = 36.9 J at 1 mm agrees [D].
  - Hardness alone would not show this: work-hardened bronze runs 140-200 Brinell (Born 2009, via Lanphier n. 17
    [V]).
  - The energy figures are what the rule needs.
- **Rounded plate.** A cuirass is curved, so a strike lands at some angle from the normal [D]:
  - The sine of that angle is uniform across a cylinder.
  - The energy needed is cos(angle)^-1.585, which passes through both of Matthew's points (x1.10 at 20 deg, x3.0
    at 60 deg).
  - Past 70 deg the point glances off (Williams, via acoup.blog 2019; missiles_ancient_medieval.md).
- **Thickness, 0.8-1.5 mm, uniform.**
  - Lanphier (n. 14 [V]): about 1 mm is what is needed to stop weapons. Some bell cuirasses were thicker (Courbin
    1957; Ognenova 1961; Jarva 1995: 20-25). The Olympia cuirasses are still unpublished (Graells i Fabregat,
    forthcoming).
  - A reconstruction gives 0.8-1.4 mm (thegreekphalanx.org [S]).
  - Thracian fragments run 1-3 mm (Ivanov 2022 [S]).
  - Helmets: no measured thickness was found. The ROM's Marathon helmet varies in thickness from point to point
    (Lanphier fig. 4).
- **Linen (linothorax), Aldrete, Bartell & Aldrete 2013**, as reported by Spiegel Online and quoted on
  romanarmytalk [S]; the book's chapter 6 tables were not seen:
  - 25 lb bows at 7.5 m went about 1 cm into 11-, 15- and 20-layer linen;
  - 45 lb bows went 2 cm;
  - only 60 lb bows at 15 m went deeper than 2 cm;
  - at 30 m the arrows "barely scraped the surface";
  - White 2019: 31 n. 68 [V], citing Aldrete et al. 2013: 98: Persian bows may have pierced armour only inside
    about 50 m.
  - So linen stops Persian arrows as the bronze does, beyond close range. The cuirass's material does not change the
    result, and the bronze law stands for both [D].

## 2. Energy of the Persian arrow

- **At release: 24-52 J, uniform.**
  - Krentz, *The Battle of Marathon* (2010), after Blyth, gives 24-52 J for the Persian bow and 18-36 J for the
    Scythian (search reports of the book [S]).
  - Blyth's central figure is 35 J at release (Fink 2014: 184 [S]).
- **With range.**
  - Blyth: 30, 26 and 20 J at 50, 100 and 200 m (Fink 2014: 184 [S]).
  - White, *Bows and Spears in Achaemenid Persia* (PhD, UCSB, 2019), 31 [V], citing Blyth 1977: 62-63: "at 200
    metres, an arrow fired from a Scythian bow would have approximately 9 joules of energy ... a Persian bow
    approximately 20 joules".
  - Fitting exp(-r/L) to 35 -> 30, 26, 20 J gives L = 324, 336 and 357 m: `arrow_decay_m` 340 [D].
- **Weapon:** `composite_bow`, which only the Persian unit types carry (sparabara, Immortals, levy).

## 3. How much of the man the armour and the shield cover

Body-surface shares are Lund-Browder (adult), as percentages of the whole body:

| Part | Share (%) |
|---|---|
| Head | 7 |
| Neck | 2 |
| Trunk | 26 |
| Buttocks | 5 |
| Genitals | 1 |
| Upper arms | 8 |
| Forearms | 6 |
| Hands | 5 |
| Thighs | 19 |
| Lower legs | 14 |
| Feet | 7 |

A shot from the front or the rear meets about half of each part [D].

**Armour covers about 0.42.**
- Corinthian helmet: 0.85 of the head from the front (face opening), all of it from the rear.
- Bell cuirass: 0.85 of the trunk.
- Greaves: the lower legs, all from the front and 0.9 from the rear (wrapped round the calf).
- Front: (3.5 x 0.85 + 13 x 0.85 + 7) / 49 = 0.43.
- Rear: (3.5 + 13 x 0.85 + 7 x 0.9) / 52 = 0.40.
- `armour_cover` = 0.42.
- The rest (arms, thighs, buttocks, neck, feet) is unarmoured, and an arrow that strikes it defeats the man.

**The aspis covers 0.53 from the front.**
- The aspis is about 0.9 m across (Schwartz 2009: 28-31, via Lanphier n. 19 [V]), held from the chin to about the
  knee.
- From the front it covers the anterior trunk (13), genitals (1), the left arm (4.75), part of the right upper arm
  (1) and the upper two thirds of the thighs (6.3): 26 of 49 = 0.53 [D].
- The armour share is the same inside the shield (11 of 26 = 0.42) and outside it (10 of 23 = 0.43).
- `shield_share` = 0.53, scaled by `shield_aspect`:
  - front 1;
  - flank 0.7 on the shield side and 0 on the unarmed side;
  - rear 0;
  - in the deep ranks, x (1 - raise).

**Shield piercing: no verified figure.**
- 25-35 J is reported for the aspis (Shepherd 2013, Osprey blog [S]). A reviewer could not find its source
  (Karwansaray blog [S]).
- Arrows from a 60 lb modern bow at 27 m went only 3-8 cm into a reconstructed wicker gerrhon (White 2019: 153-4
  [V]).
- So the aspis is taken to stop the arrow (no `shield_j`). The rule takes `shield_j` when a figure is found.

## 4. The rule (combat.rs `arrow_defeat`, `energy_defeat`)

P(defeat) = (1 - s) Pb + s P(E > shield) Pb, where:
- Pb = (1 - c) + c P_bronze(E(r));
- c = `armour_cover`;
- s = `shield_share` x the shield's share by aspect;
- E(r) = U[24, 52] exp(-r / 340).

P_bronze integrates Williams' law x 0.67 over the thickness and the angle of the strike.

| Range (m) | Energy (J) | P_bronze | Rear / unarmed flank | Front |
|---|---|---|---|---|
| 0 | 24-52 | 0.14 | 0.64 | 0.30 |
| 50 | 21-45 | 0.08 | 0.62 | 0.29 |
| 100 | 18-39 | 0.04 | 0.60 | 0.28 |
| 167 | 15-32 | 0.01 | 0.58 | 0.27 |
| 200 | 13-29 | 0.00 | 0.58 | 0.27 |

The old rule gave 0.027 from the front and 0.093 from the rear. At range, nearly every defeat is a hit on the
unarmoured share of the man (arms, thighs, buttocks, neck). The bronze is defeated only at short range, as White,
Blyth and Aldrete find.
