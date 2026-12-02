# Gaugamela: phase-by-phase history match (dpm_, 2026-12-02)

Base: origin/main 746cd04 (8 seeds local, 24 seeds on the pod for the `nerve_once_k` gate). Docs only: no input
change was found that the sources support without conflict. Sources: Arrian *Anab.* 3.8-15 (Chinnock), Curtius
4.12-16 (Latin), Diodorus 17.55-61 (Welles), as verified in docs/research/grading/gaugamela.md section 8 and
docs/research/review/gaugamela_review.md **[V]**; Diodorus 17.57.5-59.2 re-read this session on LacusCurtius
**[V]**. No source gives a clock time: the times are the scenario's frame (oblique 07:00, flank fight 07:15,
wedge 07:45).

## Troops' state, ground, arrival

| Item | Source | Encoded | Change |
|---|---|---|---|
| Persians stood to arms all night, fearing a night attack; tired at dawn | Arrian 3.11.1-2 (conduct doc) | encoded: Persian rest 0.25-0.3 (per_left 0.3, per_centre 0.25, per_right 0.28) | none |
| Macedonians rested after Alexander refused the night attack | Arrian 3.10.1-4 (conduct doc) | encoded: rest 0.8-0.9 | none |
| Ground levelled for the chariots; rough ground beyond Alexander's right | Arrian 3.8.7, 3.13.2 [V] | `levelled` zone x 1700-4900, plough east of 4900 | none |
| Baggage "haud procul acie" | Curtius 4.13.35 [V via review] | camp 1.2 km behind the second line | none: no distance is given; recorded |

## Phases: history against the sim (8 seeds; seed-1 trace)

| Phase | History | Sim (median; seed 1) | Match |
|---|---|---|---|
| P1 06:30 deployment | Macedonian order right to left, second line, angled guards; Persian line overlapping both wings (Arrian 3.11-12) | all d0630 keyframes 0.98-1.00 | yes |
| P2 07:00 oblique march, Persians parallel | Arrian 3.13.1-2; Curtius 4.15.1-2; Diodorus 17.57.6 | d0700 keyframes 0.94-1.00; `oblique` passes | yes |
| P3 the chariots and the right-flank cavalry fight | Arrian: the Persian left rides round, the cavalry fight, *then* the chariots (3.13.2-5). Diodorus 17.58.2: "First the scythed chariots swung into action", the cavalry after (59.2). Chariots mostly fail against the javelin-men (Arrian 3.13.5-6, Curtius 4.15.14-17); Diodorus 17.58.3-5 has them kill and maim many | chariots launched 06:42 when the line comes within 220 m, in contact 06:45; flank guard 06:54; chariots refused by the hypaspists and Simmias, rout and rally; only 19% disabled within 25 min (chariots_l 0.36). The Agrianians and javelin-men are Evading, not meeting the chariots | partly: the order (chariots first) is Diodorus' and not a divergence; chariot attrition is lower than Arrian's |
| P4 07:45 the gap and the wedge at Darius; Simmias halts; Mazaeus round Parmenion's left | Arrian 3.14.1-6; Curtius 4.15.20; Diodorus 17.60.1-7 | wedge first contact 07:24 (k_wedge_darius 0.59) but the Companions fight piecemeal: in seed 1 the eight ilai strike chariots, levy infantry, Indian horse and the Greek mercenaries in turn (07:40-08:00) and one ile pursues off the north edge; mac_comp at 07:45 is 430 m east of Darius' post (0.42). Simmias halts (1.00); Mazaeus contacts Parmenion 07:13 but stands 600-1,000 m west of the flank (d0745_per_right 0.26) | **first divergence**: the wedge's single drive at Darius and Mazaeus' envelopment |
| P4b the raid on the baggage; the second line faces about | Arrian 3.14.5 | raid reaches the camp in 7 of 8; the rear guard (Thracians) meets it, the second line never does (k_second_baggage 0.06) | no |
| P5 Darius flees, the centre breaks | Arrian 3.14.3; Curtius 4.15.32 | darius_flees 1.00, per_breaks 1.00, mac_win 8/8 | yes |
| Losses | Macedonian dead ~100-500; Persian very heavy | Mac dead 1.2% (gau_mac_killed 0.84), fire 1,242 of 1,948 lost in seed 1 (horse archers and archers) | partly |

## Why P4 diverges (not an input)
- **The wedge comes apart.** A Companion `attack` on `per_royal` with `pursue: true` gives each ile its own
  nearest enemy: the front-fragmentation item (engine-realism / tactics owners). No sourced input changes it.
- **Mazaeus stops short** of Parmenion's flank: the cavalry envelopment stopping short (recorded in the review,
  section 6; engine).
- **The second line**: Arrian 3.14.5 names the commanders of the reserve phalanx. The review tried an order for it
  (8 seeds: -4, alexander_survives 8/8 -> 6/8) and reverted it; not retried here.
- P3's chariot ordering is a source conflict (Arrian vs Diodorus 17.58.2 [V]); the scenario follows Diodorus and
  the contact keyframe's 07:25 is the scenario frame, so no change.

## Results
No data change. `nerve_once_k` (landed for Marathon): Gaugamela 24 seeds 82.0 -> 82.2 (noise).

## Still open
- P4: the Companion wedge as one body at Darius (tactics/front fragmentation); Mazaeus' envelopment (engine).
- P4b: second line facing about (order; previously tried and reverted).
- P3: the javelin-men evade the chariots instead of meeting them (Arrian 3.13.5-6).

## Follow-up: the fragmenting wedge (P4), an order fix

Root cause (seed-1 trace with `BSIM_ORDLOG`): the scenario's 07:00 order "Alexander engages the Persian left wing
as it rides round" (attack point 5400,2000) went to `mac_right`, the whole wing. It reached the Companions at
07:25 and sent them at (5088,1905), 1.1 km east of Darius, into the Persian left foot; the wedge order at Darius
came only at 07:41, by when the ilai were scattered among the Persian/Median infantry, the chariots and the Indian
horse. Target selection per body was not the cause: each ile goes for the nearest Kinsmen body once the wedge order
is in, and fights whatever is within 60 m on the way (Arrian 3.14.2: "striking their faces with spears").

Arrian 3.13.3-4 [V] names who fought the horse riding round: Menidas' mercenary horse, then Aristo's Paeonians,
then the mercenaries; Alexander kept the Companions for the gap (3.14.1-2). The order now goes to `mac_menidas`,
`mac_prodromoi` and `mac_flankguard` (same point, trigger, pace and pursue false), not to the Companions or the
light troops before them.

Results, 32 seeds (two 16-seed blocks): fidelity 82.1 / 81.7 -> 81.1 / 82.1 (81.9 -> 81.6, noise), Macedonians
win 32 of 32 both; gau_d0745_mac_comp 0.44 / 0.40 -> 0.60 / 0.47; k_wedge_darius 0.66 / 0.70 -> 0.58 / 0.73;
darius_flees 0.92 / 0.99 -> 0.82 / 1.00; gau_d0830_mac_phalanx 0.74 -> 0.74. inv on seeds 1-4: 0.

Still open: the Companions now drive at Darius from 07:15, but the elephants, the Guard and the Indian horse stand
before him and the horses refuse the elephants and the deep foot, so the ilai charge them in turn. Arrian's gap was
in the Persian left next to the centre, struck obliquely; where the centre's screen stood and where the gap opened
need a source pass.

## Source pass: the screen before Darius and the gap (Arrian 3.11, 3.14.2)

Arrian 3.11.3-7 [V], from the order of battle captured afterwards (Aristobulus): the elephants and 50 scythed
chariots stood in front of Darius' royal squadron; around Darius were the Kinsmen, the apple-bearers, the Indians,
the Carians and the Mardian archers; the Greek mercenaries in two bodies either side of Darius, opposite the
phalanx. The scenario's centre (per_royal, per_guard, per_elephants, per_chariots_c, per_greeks, per_indian) has
these in these places; no deployment change.

Arrian 3.14.2 [V]: when the horse sent to help those riding round the Macedonian right had broken the Persian front,
"a gap was made"; Alexander "wheeled towards the gap, and forming a wedge ... led them with a quick charge ...
straight towards Darius himself". The gap is where the Persian left's horse stood before it rode out (per_bact,
4550-5550 at y 1700 after the parallel shift); its inner end is next to the centre. The wedge order (07:15,
mac_comp) now goes `via` (4550, 1720), then at per_royal: it comes on Darius from the gap, beside the screen,
not through the elephants and chariots in front of him.

Results, 32 seeds (two 16-seed blocks, base 0df96fd): fidelity 77.1 / 77.1 -> 76.9 / 76.3 (-0.5, noise);
Macedonians win 32 of 32 both; first block k_wedge_darius 0.63 -> 0.67, gau_d0745_mac_comp 0.45 -> 0.41,
k_parmenion_pressed 0.24 -> 0.34, k_second_baggage 0.17 -> 0.06. Seed 1: the first ile through the gap breaks the
Persian horse beside Darius (07:19); one ile is still turned by the Guard's deep foot at 07:47 (Arrian has the
Companions and Darius' horse fighting hand to hand, 3.14.3).
