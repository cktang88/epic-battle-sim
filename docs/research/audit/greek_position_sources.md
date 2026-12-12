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

The column and Spartiates start at the same x of 1,613.8 m. Their y coordinates
of 1,225 and 1,906 put the halfway point at 1,565.5 m. The 13:15 checks at
y 1,570 and 1,600 (each ±150 m) encode the assumption that both advanced.
The 30 m separation refers to **centres**, consistent with half-depths of
25 and 6 m. Moving both centres to a single contact point would overlap them.
The trophy fixes one point of the elevation map near the Spartan right.
The north bearing and line of contact remain reconstructions. Xenophon
6.4.14 anchors the retreat beyond the trench. Both 14:30 targets at y 2,400
lie 170 m beyond the mapped trench at 2,230, less than their 200 m uncertainty.
A passing position alone cannot establish a crossing.

See [Leuctra grading](../grading/leuctra.md), [source review](circ_leuctra_report.md)
and [the terrain datum](../terrain_sources.md#leuctra-371-bc).

## Marathon

Herodotus 6.111–113 gives equal frontages, a thin Greek centre and a gap of
**at least** eight stades. At the scenario's 185 m per stade the line centres
at y 2,250 and 770 are 1,480 m apart. A front-edge gap would also depend on
the reconstructed depths. The account does not resolve that distinction.
The 4/8 ranks and 1,400 ± 150 m Greek frontage are reconstructions.

The starting Greek centre of mass is x 1,371.625 m, weighting each command
by men. The Persian equivalent is 1,392.304 m. The 07:20 Greek target at
x 1,395 differs from the starting centre by 23.375 m, inside the 120 m
uncertainty. The 07:15 contact estimate assumes a sustained approach.
At 1.6–2.5 m/s, 1,480 m takes 9.9–15.4 minutes.

The wings release the fleeing enemy and converge in **6.113**. The three
script notes citing 6.114 for a recall by Miltiades overstate the source.
The 08:05 Persian centre 300 m inland (±250 m) represents direction and a
chosen distance. The 09:30 Greek army centre (±300 m) represents the pursuit
to the ships in 6.113–115. Seven ships taken does not locate the whole army.
The rotated shoreline is schematic. Neither the pursuit path nor its speed
can be recovered by joining these points.

See [Marathon grading, section 8](../grading/marathon.md#8-disposition-keyframes-realism-review-2026-11-30).
The older explanation for omitting opening Greek positions also occurs in
Leuctra's `lc_d0_column`. The engine now records deployment before movement.

## Thermopylae

Herodotus 7.176, 7.223 and 7.225 distinguish the wall, the wider ground outside
it and the final hillock within it. The map places these at x 1,700, about
1,200 and 1,950 m respectively. The 250 m wall-to-hill distance is a
reconstruction. The final Spartan and Thespian uncertainties are 100 and
80 m. The Thebans separate during the withdrawal (7.233).

The dawn summit and the Phocians' retreat precede Hydarnes' rapid descent
(7.217–218). Xerxes waits until market hour (7.223). The scenario delays
the descent to 09:00 to compensate for a compressed route and short column.
The 10:15 rear position (±350 m) and 11:00 position (±200 m) are estimates.
The arrival of the leading men cannot fix the centroid of the entire column.
See [Thermopylae grading](../grading/thermopylae.md) and the
[earlier descent experiment, section 13](circ_thermopylae_report.md).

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
rotation, clipping and an already sampled diagonal. No checkpoint, order,
position or uncertainty changed in this audit.
