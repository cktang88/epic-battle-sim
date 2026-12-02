# Cowpens circumstances as sourced inputs

Scenario: `scenarios/cowpens.json`. Brief: battle circumstances (state of the troops, conditions,
formations) as sourced inputs, the outcome left to emerge. Data only; no engine change.

Primary source read this session: Banastre Tarleton, *A History of the Campaigns of 1780 and 1781* (London
1787), pp. 211-220 (archive.org `historyofcampaig00tarl`, full text) [V]. Load weights: Maj. G. Tylden, "The
Accoutrements of the British Infantryman, 1640 to 1940", *JSAHR* 47 no. 189 (1969), transcription on
regimentalrogue.com [V]. Everything else is from the conduct doc (NPS, JAR, Wikipedia after Babits) [S].

## Circumstances found and how each stands

| # | Circumstance | Source | In the scenario before | Action |
|---|---|---|---|---|
| 1 | The British infantry dropped everything but arms and ammunition before forming | Tarleton p. 216 [V]: 'desired the British infantry to disencumber themselves of every thing, except their arms and ammunition' (baggage left at the camp, p. 214) | library marching loads: awi_redcoat 27 kg, highlander 26 kg | **scenario-local types `awi_redcoat_stripped`, `highlander_stripped`, load 7.3 kg** (below), for the front line and the 71st |
| 2 | 71st in reserve 150 yd behind the line, a little left of the 7th | Tarleton p. 216 [V] | y 1660, 200 m behind (unsourced) | **y 1597 (137 m)**; keyframe `dp_71st_reserve` (setup aspect, weight 0) moved with it |
| 3 | The 7th Foot 'chiefly recruits'; some of them fired without orders during the advance | Tarleton pp. 212, 216 [V] | experience 0.15, quality 0.55, uncited | value kept, citation added in a group `note` |
| 4 | Night march: pickets called in and march at 3 a.m., 'exceedingly slow' in the dark over ground 'broken, and much intersected by creeks and ravines' | Tarleton pp. 214-215 [V]; 02:00 rouse (NPS) [S] | army `rest` 0.3 | kept; see 5 |
| 5 | Food: the British camp of the 16th was Morgan's old one, which 'afforded plenty of provisions, which they had left behind them, half cooked' | Tarleton p. 214 [V] | `rest` 0.3 read as 'little rest or food' (conduct doc 6) | not changed: the British were fed that evening, which argues against the 'hungry' half of the scale, but they had also marched through the night of the 15th (p. 213 [V]) and slept four or five hours; no source sizes it. Recorded as a conflict with the conduct doc's 'little food' |
| 6 | Militia ordered to give two volleys and retire round the left | Morgan's plan (NPS, Wikipedia) [S] | encoded: `volleys_then_retire: 2`, `retire_to` behind the American left | none |
| 7 | The Broad River about six miles from the American left, running parallel to their rear | Tarleton p. 215 [V] (his guides); Morgan's choice to stand (NPS) [S] | not on the map; militia `motivation` 0.3 [C] | not changed: the river is off the field and the engine has no line-of-retreat term; Morgan's often-quoted reasoning (Johnson 1822) not read |
| 8 | 'Bitterly cold', clear dawn | NPS [S] | temp 2 C [C], ground_wet 0.2 | none |
| 9 | Sunrise | computed (NOAA algorithm) for 35.14 N, 81.82 W, 17 Jan 1781: 06:57 apparent solar time, 07:08 local mean time; sunset 17:03 / 17:14 | 07:15 / 17:30 | not changed: the scenario's clock (start 06:45, misread order 07:45) is the secondary sources' and its convention is unknown; recorded |
| 10 | Washington's dragoons, Legion cavalry's refusal, Howard's misread order | Tarleton pp. 216-218 [V] confirms the cavalry 'drove back by the fire of the reserve, and by a charge of Colonel Washington's cavalry', the 'unexpected fire' from Americans 'who came about as they were retreating', and 'above two hundred dragoons forsook their leader' | scripted orders | none (events, not inputs) |

## The load derivation

Tylden's 1762 weighing of a grenadier of a Royal regiment in North America: 23 lb 12 oz without clothing, of
which the full knapsack 7 lb 10 oz and the firelock with sling 11 lb. Arms, accoutrements and ammunition
without the knapsack: 23 lb 12 oz − 7 lb 10 oz = 16 lb 2 oz = 7.3 kg. The library's 27 kg is a marching load
(the Waterloo figure in params/energy_cost_locomotion.md). The coat stays on, so the type's clothing
insulation `clo` 1.15 is kept explicitly; the physiology would otherwise derive it from the load
(0.5 + 0.03 x load). Everything else is copied from the library types.

## Results

`battlesim eval scenarios/cowpens.json`, on origin/main 86a506b (breach_once_k):

| | before | after |
|---|---|---|
| battle fidelity, 48 seeds | 73.2 | 72.6 (noise) |
| battle fidelity, 16 seeds | 73.1 | 73.8 (noise) |
| winners, 48 seeds | us 47, br 1 | us 46, br 2 |
| British loss p50 (incl. fugitives) | 61% | 72% |

Before the rebase (c7f699c), 48 seeds: 73.4 -> 72.8; the 71st's position alone 73.4 -> 73.5, the load alone
the rest. Checkpoint shifts at 48 seeds (c7f699c): the British line now reaches Howard more often
(`dp_brline_on_howard` close 0.13 -> 0.19, `k_line_howard` 0.54 -> 0.60, `k_bayonet` 0.55 -> 0.60,
`howard_contact` 0.92 -> 0.95), which is Tarleton's 'the British approached the continentals. The fire on
both sides was well supported'; against that, British killed 0.146 -> 0.167 (band 0.08-0.11), Howard holds
0.97 -> 0.94 and the Washington and militia keyframes drift. `battlesim inv` seeds 1-4: all 0. Realism
audit (4 seeds, 60 s snaps): face3 1.54 -> 2.33, holes 0.81 -> 0.77, spread 24.2 -> 20.0, no drift.

## Still missing

- The early piecemeal breaks of British companies under the rifle and militia fire before the line closes
  (a 7th Foot company routs at 07:07 in seed 1), against Tarleton's 'the militia, after a short contest, were
  dislodged, and the British approached the continentals'. Candidates: the rifle screen's `fire_range` 140 m
  [C] and its two volleys (JAR: once [S]); not changed without a primary source.
- The British killed share stays above band (0.14-0.18 vs 0.08-0.11) and captured below it (0.21 vs
  0.45-0.60): the end of the battle is a pursuit/surrender question, not an input.
- `rest` 0.3 for the British: fed on the 16th (Tarleton p. 214) but short of sleep two nights running; no
  quantity.
- The scenario's clock convention (see 9) and the off-map Broad River (7).
