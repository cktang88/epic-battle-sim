# Position evidence for Leuctra, Marathon and Thermopylae

This audit compares the scenario geometry with the passages transcribed or
summarised in the linked source reviews. I used those reviews for the ancient
texts. Metres, clock times and standard deviations below describe the scenarios.
The accounts usually establish relative positions and the sequence of events.

## Leuctra

Xenophon, *Hellenica* 6.4.10–14, puts the horse in front and the Theban mass
opposite the king. He gives **at least** 50 shields in depth on one side and
**at most** 12 men on the other. The scenario adopts those bounds as ranks.
Its 3,700 Thebans yield 74 files, about 67 m across at 0.9 m per file.
The 50 ± 10 m deployment depth assumes about a metre per rank. Plutarch,
*Pelopidas* 23, places the Band's intervention during the Spartan extension.
He gives neither its precise offset nor a clock time.

The column and Spartiates start at x 1,613.8 m. Their y coordinates
of 1,225 and 1,906 give a midpoint of 1,565.5 m. The old 13:15 plotting
points at y 1,570 and 1,600 assumed that both advanced. The [current
checks](relative_landmarks.md#leuctra) split the evidence between axes.
`lc_d2_column` tests lateral alignment within 60 m and `lc_d2_spartiates`
places the Spartiates 0–31 m south of the column. Their nominal half-depths
are 25 and 6 m. Both retain the original 150 m uncertainty. Neither
establishes contact on its own.

The trophy fixes one point near the Spartan right. The map bearing and the
place of contact remain reconstructions. Xenophon 6.4.14 anchors the retreat
beyond the trench. At 14:30 `spartan_army` and `spartan_allies` are checked against the
mapped camp, x 500–2100 and y 2250–2650, with 200 m uncertainty. Its near edge
is 20 m beyond the trench at y 2230. Position alone cannot establish a crossing.

See [Leuctra grading](../grading/leuctra.md), [source review](circ_leuctra_report.md)
and [the terrain datum](../terrain_sources.md#leuctra-371-bc).

## Marathon

Herodotus 6.111–113 gives equal frontages, a thin Greek centre and a gap of
**at least** eight stades. At the scenario's 185 m per stade the line centres
at y 2,250 and 770 are 1,480 m apart. A front-edge gap would also depend on
the reconstructed depths. The account does not resolve that distinction.
The 4/8 ranks and 1,400 ± 150 m Greek frontage are reconstructions.

The men-weighted army centres at deployment are x 1,371.625 m for the Greeks
and x 1,392.304 m for the Persians. The engine records that deployment before
movement. At 07:20 `mar_d1_greek` compares the whole Greek army with the
Persian army on both axes, with 120 m uncertainty. The other Greek position
subjects at that hour are the Plataeans and the Athenian right. The Athenian
centre itself has a separate first-contact estimate of 07:15. At 1.6–2.5 m/s
the 1,480 m advance would take 9.9–15.4 minutes.

The three wing orders now cite **6.113** for letting the routed enemy flee
and converging on the Persian centre. Attribution to a specific commander
and the rout thresholds are reconstruction choices. At 08:05 the Athenian
wings are measured on opposite sides within 250 m of the Persian centre.
The latter retains the estimate of 300 m inland (±250 m). At 09:30
`mar_d4_sea` tests the Greek army centre near the reconstructed beach
(±300 m). Seven ships taken in 6.113–115 cannot locate the whole army
or establish its pursuit speed.

See [Marathon grading, section 8](../grading/marathon.md#8-disposition-keyframes-realism-review-2026-11-30)
and [the relative bounds](relative_ancient.md#marathon). Leuctra's
`lc_d0_column` also measures shape and facing at deployment.

## Thermopylae

Herodotus 7.176, 7.223 and 7.225 distinguish the wall, the wider ground outside
it and the final hillock within it. The map places these at x 1,700, about
1,200 and 1,950 m respectively. The 250 m wall-to-hill distance is a
reconstruction. The final Spartan and Thespian uncertainties are 100 and
80 m. The Thebans separate during the withdrawal (7.233).

The dawn summit and the Phocians' retreat precede Hydarnes' rapid descent
(7.217–218). Xerxes waits until market hour (7.223). The scenario delays
the descent to 09:00 to compensate for a compressed route and column.
The [ten bodies](../../../scenarios/thermopylae.json) of 1,000 men each
form a nominal 540 m column. Fifty ranks at [0.9 m per rank](../../../crates/sim/data/common.json)
give 45 m per body, with nine [10 m intervals](../../../crates/sim/src/command.rs). The actual path
width and column length are uncertain. The attack order requires half
the command to reach its destination. The Greek withdrawal uses Persian
control of the rear zone, which can occur earlier.

At 09:20 the sortie checks share the [wider part of the
pass](relative_landmarks.md#thermopylae). At 10:15 the check for Hydarnes
uses the eastern coastal approach, x 1950–2900 and y 300–450, with 350 m
uncertainty. The 11:00 check retains the point (2100, 360) with 200 m
uncertainty. The arrival of the leading men cannot locate the whole column.
See [Thermopylae grading](../grading/thermopylae.md) and the
[descent experiment, section 13](circ_thermopylae_report.md#13-hydarnes-descent-on-the-real-ground-marching-by-a-route-route_march_k).

### The missing wall

The 5 m wide wall spans x 1,697.5–1,702.5. The nearest 10 m grid centres
are 1,695 and 1,705. Consequently the rectangle painted zero cells, even
though the separate Middle Gate objective still existed. A static scan of
41 rectangular features in the 15 historical maps and 61 test scenarios
found only this rectangle without a cell centre.

With `line_cover_k` enabled, a positive-size rectangle missed entirely by
centre sampling now uses its long axis clipped to the map. At Thermopylae
this gives one column (170), rows 28–42. The grid represents the 5 m width
as 10 m. Existing feature order puts the wall over the road and the shore
and cliff cells at its ends. The tests in `terrain.rs` cover the gate,
rotation, clipping and an already sampled diagonal. The wall fix itself left checkpoints, orders and uncertainties unchanged.
