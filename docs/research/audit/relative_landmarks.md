# What the position checks can establish

These 17 disposition checks use the existing source reviews and map geometry.
The bounds below are estimates in metres. No replay positions or scores were
used to choose them. The scenarios keep each original `pos` for comparison
on the map. Only the distance outside the stated relation contributes to
the position error, with the original `pos_sd`. Grades, times, orientation
and formation checks stay in place.

Positive x points east and positive y points south on these four maps.
Offsets subtract the reference command's centre from the subject's centre
at the same time. Both must have a fighting position. A sector uses fixed
map coordinates. Centroids can establish proximity or order, while separate
engagement checks record actual contact.

## Leuctra

[Xenophon, *Hellenica* 6.4.12–14 and Plutarch, *Pelopidas* 23](../grading/leuctra.md)
identify the formations at the king's wing. The [deployment review](greek_position_sources.md)
explains why a meeting halfway between the lines is conjectural.

- At 13:15, `lc_d2_column` tests lateral alignment with the Spartiates.
  The [scenario](../../../scenarios/leuctra.json) and
  [phalanx dimensions](../../../crates/sim/data/common.json) give nominal
  fronts of 3,700 / 50 × 0.9 = 66.6 m and 700 / 12 × 0.9 = 52.5 m.
  Their half-widths sum to 59.55 m, rounded to 60 m either side.
  `lc_d2_spartiates` checks the other axis. The Spartiates lie south of the
  column, with centre separation up to (50 + 12) / 2 = 31 m at one metre
  per rank. The two checks divide the evidence between axes. Neither
  alone establishes contact. `k_column_spartiates` records that encounter.
- `lc_d2_band` places the Sacred Band on the east side of the Theban
  column. `lc_d2_lacright` puts the extending outer right east of the
  Spartiates. Both must remain within one nominal Lacedaemonian wing
  frontage (170 m from `lc_d0_spartans`) of their respective neighbour.
  Plutarch gives the intervention and extension. The side and maximum
  distance follow from this reconstruction.
- `lc_d4_allies` and `lc_d4_spartans` use the mapped `spartan_camp`
  rectangle, x 500–2100 and y 2250–2650. Its near edge is beyond the
  trench at y 2230. Xenophon gives the destination but no separate
  resting places for the two commands. The final position alone cannot
  establish their route.

## Thermopylae

[Herodotus 7.216, 7.222–225 and 7.233](../grading/thermopylae.md) places
the sortie in the wider part of the pass. At 09:20, `th_d2_spartans`,
`th_d2_thespians`, `th_d2_thebans` and `th_d2_persians` share this area.
Between the western narrows and the approach to the Middle Gate,
the [map](../../../scenarios/thermopylae.json) spans x 800–1600. The
coastline reaches y 235 and the cliff edge y 445. The rectangle bounds
the wider stretch, including its bends. The smaller `wide_part` objective
covers only x 1180–1480. The choice of the second Persian wave is a
scenario assumption.

For `th_d3_hydarnes` the approach from the rear runs between Kolonos
and the East Gate, x 1950–2900. A coastal strip at y 300–450 contains
the road and the descent to it at (2860, 420). Merely being east of
the defenders would include much of the mountain. The peak, wall and
final hillock remain geographic anchors. The rectangles approximate
the ground and do not check the route taken through it.

## Waterloo

[The ridge and the cavalry charges](../grading/waterloo.md) and the
[review of Siborne, pp. 443–444](circ_waterloo_report.md) put the approach
between Hougoumont and La Haye Sainte. `dp_milhaud_squares`,
`dp_kellermann_squares` and `dp_middleguard_attack` test reaching that
part of the crest. On the [map](../../../scenarios/waterloo.json), the
hollow way from Hougoumont reaches the ridge at x 2960 and the western
edge of the La Haye Sainte zone is x 3920. The 960 m interval agrees with
the roughly 950 m in the grading review. The crest and Ohain road supply
y 2000–2040. This estimates a common sector across three separate phases.
The accounts give no exact lateral offsets for their centres.

`wellington_ridge_centre` retains the road junction as a reference for the
army's centroid. It cannot locate Wellington personally. The village at
Plancenoit and the farm at La Haye Sainte also remain fixed. The four
14:15 observations discussed in section 10 remain unscored.

## Austerlitz

The [real-ground review, section 9](../grading/austerlitz.md) supersedes
the earlier coordinate frame. Its USMA map fits have about 200 m residual
error at villages. The following intervals use the
[current scenario](../../../scenarios/austerlitz.json).

- `dp_lannes_advance` follows the Olmütz road east of the Santon toward
  Krug. Their x coordinates are 6122 and 8719. Road vertices along and
  bracketing this stretch give y 1868–2062. USMA map 23 places Lannes
  east of the Santon but gives no exact progress at 10:00.
- `dp_friant_goldbach` covers the Goldbach between Sokolnitz and Telnitz,
  y 9820–11132. Interpolating the stream at those limits gives x about
  3275 and 2567, rounded outwards to x 2550–3300. The rectangle allows
  either bank and the bends between them.
- `dp_guard_cav_rapp` places Rapp's command within 500 m of the Russian
  Guard cavalry. [Rapp, pp. 61–62 and Stutterheim, pp. 110–111](circ_austerlitz_report.md)
  describe the encounter. The radius of the mapped Stare Vinohrady
  objective supplies the estimated scale for two dispersed commands.
  `k_rapp` records contact. Vandamme's position on the hill and the
  named village garrisons retain their independent geographic checks.
