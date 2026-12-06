# Formation audit: bodies far from the fight, queued behind friends, or facing off the enemy front

User report: "There's somehow always a bunch of formations that are super far from the enemy front lines or
cluttered behind friendly forces or just not facing parallel to enemy front lines." Follow-up: "isn't battles
usually two long fronts of formations facing off mostly parallel".

## 1. The audit

`scripts/analysis/formation_audit.py DIR` reads `battlesim run --snap F --snap-every 120` records (gzipped or not)
named `<battle>_<seed>.jsonl[.gz]`. The snapshot now carries why a body stands where it does
(crates/cli/src/main.rs `write_snap`, output only, no effect on the run): `md` mode, `gx/gy` goal, `sh` sup_hold,
`rp` relief/screen passage, `ot` order time, `dx/dy` where it was drawn up, and per snapshot `cmds`: each command's
order kind `k`, target `tg`, ready time `rd`, parent `p`, arrived `ar`, and `pe` = scripted orders still to come to
it or a command above it.

Per body, over the fighting period (first to last snapshot with a formed body in hand contact), for every formed,
non-fleeing close-order body not itself in contact or firing (loose skirmishers, loose horse and guns excluded):

- **FAR**: not in its side's fighting line (bodies within 250 m of a formed enemy, plus every friend joined to them
  by intervals under 60 m), its nearest formed enemy and its own nearest engaged body both over 250 m away (plus its
  t=0 distance behind a friend, for a body drawn up as a second line), and over 250 m further back than its side's
  nearest body to the enemy (a whole line at its post while the enemy has drawn off is not "far").
- **CLUTTERED**: behind a formed friend (ahead along its facing, across half its frontage) at a gap under two of
  its own depths + 5 m, not in a passage of lines, unless drawn up behind a friend at t=0 and still at half that
  distance or more.
- **MISFACED**: within 500 m of a formed enemy, Idle, facing more than 30 deg off both the local enemy front's
  normal (the nearest three formed enemies within 600 m not fighting someone else, mean facing turned about) and
  the bearing to the nearest of them. Squares excluded; a support standing within 300 m behind a friend on its
  command's front passes (as realism_audit face3).

The thresholds (250 m, 60 m, 2 depths, 30 deg, 500/600 m) are the audit's own judgement [U], not engine inputs.

Each flag records why: `act|md=<body mode>|cmd=<command order>|pend/nopend`. Classes:
- **fault**: everything below not explained;
- **script**: FAR, idle, its command has scripted (sourced) orders still to come: a reserve waiting for its order;
- **post**: FAR, idle within 100 m of where the scenario drew it up with no order beyond a hold, or idle on the
  station a move order sent it to: where the sources' layout or plan put it;
- **info**: FAR or CLUTTERED while Moving (marching up, or following a friend on its road);
- **legit**: inside a sourced exception (`EXC` in the script: Leuctra's refused right and 50-deep column, Cannae's
  crescent, Libyan wheel and deepened maniples, Gaugamela's oblique, Zama's horse off the field and third line,
  Coenus, Pharsalus' fourth and third lines; each with its citation from docs/research/conduct/).

Army level (the follow-up), per side, at t=0 and through the fight: share of formed men in the front line (no
formed friend ahead across its frontage along the army axis), in a second line at its t=0 distance, queued closer
than that, or far behind; **parallelism** of the two fronts (axial difference of the two sides' local front facings
within 250 m laterally, for front bodies with an enemy front body within 600 m; men-weighted mean and share within
30 deg); **holes** in the front (lateral gaps wider than twice the t=0 median interval + 30 m, share of the front's
span); **setback** (front-line men over max(2 depths, 50 m) behind the median of their neighbours within 300 m).
Sourced exceptions are tested as such (`XTEST`): Leuctra's refused right and leading left, Cannae's convex crescent
and the Libyan wheel, Zama's horse off the field and the third line a stade back, Pharsalus' oblique fourth line and
held-back third line, Gaugamela's oblique, Coenus.

Shares below are of the audited (formed, not engaged) men x minutes, 15 battles x seeds 1-4, snapshots every
120 s.

## 2. Results: main 98dafa4 (base) and with the two fixes below on (variant)

Base = main 98dafa4 (lattice_k default 0), seeds 1-4. Variant = the same with `sup_line_k` 1 and `obj_taken_k` 1
(section 3). Snapshots: /dev/shm/fa/{base,v9} at the time of writing; regenerate with
`battlesim run scenarios/<b>.json --seed N --snap <b>_N.jsonl --snap-every 120`.

| flag | class | base | variant |
|---|---|---|---|
| FAR | fault | 0.151 | 0.120 |
| FAR | script | 0.262 | 0.268 |
| FAR | post | 0.139 | 0.136 |
| FAR | info | 0.103 | 0.116 |
| FAR | legit | 0.013 | 0.013 |
| CLUTTERED | fault | 0.086 | 0.069 |
| CLUTTERED | info | 0.036 | 0.042 |
| CLUTTERED | legit | 0.019 | 0.019 |
| MISFACED | fault | 0.035 | 0.029 |
| MISFACED | legit | 0.003 | 0.004 |
| all | fault | 0.273 | 0.218 |

| rank | fault class (flag, act/why, body mode, command order, scripted orders pending) | base | variant |
|---|---|---|---|
| 1 | FAR idle_at_goal|md=Attack|cmd=Attack|nopend | 0.061 | 0.056 |
| 2 | FAR sup_hold|md=Attack|cmd=Attack|nopend | 0.046 | 0.023 |
| 3 | CLUTTERED sup_hold|md=Attack|cmd=Attack|nopend | 0.038 | 0.022 |
| 4 | FAR idle_at_goal|md=Hold|cmd=Attack|nopend | 0.017 | 0.015 |
| 5 | FAR idle_at_goal|md=Hold|cmd=Hold|nopend | 0.010 | 0.011 |
| 6 | MISFACED idle_at_goal|md=Attack|cmd=Attack|nopend | 0.009 | 0.005 |
| 7 | CLUTTERED idle_at_goal|md=Hold|cmd=Hold|nopend | 0.009 | 0.007 |
| 8 | CLUTTERED idle_at_goal|md=Attack|cmd=Attack|nopend | 0.008 | 0.010 |
| 9 | MISFACED idle_at_goal|md=Hold|cmd=Hold|nopend | 0.008 | 0.006 |
| 10 | CLUTTERED idle_at_goal|md=Hold|cmd=Move|nopend | 0.008 | 0.011 |
| 11 | CLUTTERED sup_hold|md=Move|cmd=Move|pend | 0.005 | 0.001 |
| 12 | FAR sup_hold|md=Move|cmd=Move|pend | 0.004 | 0.001 |
| 13 | MISFACED idle_at_goal|md=Hold|cmd=Hold|pend | 0.004 | 0.003 |
| 14 | MISFACED idle_at_goal|md=Hold|cmd=Move|nopend | 0.003 | 0.003 |

| battle | FAR base | FAR var | CLUTTERED base | CLUTTERED var | MISFACED base | MISFACED var |
|---|---|---|---|---|---|---|
| agincourt | 0.039 | 0.038 | 0.068 | 0.074 | 0.031 | 0.027 |
| austerlitz | 0.289 | 0.214 | 0.109 | 0.076 | 0.045 | 0.033 |
| cannae | 0.046 | 0.045 | 0.006 | 0.006 | 0.010 | 0.010 |
| cowpens | 0.085 | 0.079 | 0.069 | 0.072 | 0.065 | 0.054 |
| cynoscephalae | 0.163 | 0.128 | 0.087 | 0.081 | 0.041 | 0.044 |
| gaugamela | 0.154 | 0.150 | 0.091 | 0.078 | 0.019 | 0.022 |
| hastings | 0.029 | 0.015 | 0.188 | 0.199 | 0.083 | 0.078 |
| hydaspes | 0.066 | 0.056 | 0.038 | 0.031 | 0.056 | 0.042 |
| leuctra | 0.239 | 0.234 | 0.023 | 0.019 | 0.020 | 0.020 |
| marathon | 0.010 | 0.002 | 0.034 | 0.028 | 0.015 | 0.015 |
| pharsalus | 0.010 | 0.009 | 0.074 | 0.074 | 0.028 | 0.029 |
| pydna | 0.091 | 0.009 | 0.088 | 0.049 | 0.037 | 0.029 |
| thermopylae | 0.179 | 0.171 | 0.002 | 0.002 | 0.034 | 0.034 |
| waterloo | 0.088 | 0.081 | 0.093 | 0.081 | 0.026 | 0.022 |
| zama | 0.014 | 0.012 | 0.026 | 0.026 | 0.079 | 0.077 |

| battle, side | t0 front/2nd, parallel deg | fight front/2nd/queued/far | parallel deg (ok<=30) fight | holes fight | setback fight |
|---|---|---|---|---|---|
| agincourt, en | 1.00/0.00, 0 | 0.78/0.00/0.21/0.01 -> 0.80/0.00/0.19/0.01 | 10 (0.91) -> 13 (0.85) | 0.12 -> 0.09 | 0.03 -> 0.03 |
| agincourt, fr | 0.41/0.59, 0 | 0.55/0.13/0.13/0.19 -> 0.54/0.13/0.14/0.20 | 10 (0.92) -> 13 (0.87) | 0.25 -> 0.23 | 0.25 -> 0.25 |
| austerlitz, al | 0.57/0.43, 44 | 0.59/0.07/0.22/0.11 -> 0.56/0.06/0.22/0.16 | 40 (0.45) -> 39 (0.44) | 0.65 -> 0.60 | 0.41 -> 0.40 |
| austerlitz, fr | 0.63/0.37, 37 | 0.57/0.07/0.21/0.15 -> 0.57/0.06/0.17/0.20 | 37 (0.47) -> 39 (0.43) | 0.58 -> 0.51 | 0.41 -> 0.42 |
| cannae, car | 0.82/0.18, 9 | 0.49/0.02/0.42/0.06 -> 0.50/0.02/0.42/0.06 | 10 (0.95) -> 10 (0.94) | 0.33 -> 0.32 | 0.18 -> 0.18 |
| cannae, rom | 0.46/0.54, 8 | 0.33/0.08/0.49/0.10 -> 0.32/0.08/0.49/0.10 | 10 (0.95) -> 10 (0.94) | 0.46 -> 0.49 | 0.12 -> 0.12 |
| cowpens, br | 0.62/0.38, 0 | 0.87/0.00/0.06/0.07 -> 0.87/0.00/0.06/0.06 | 21 (0.78) -> 22 (0.80) | 0.45 -> 0.43 | 0.44 -> 0.45 |
| cowpens, us | 0.68/0.32, 0 | 0.67/0.07/0.25/0.01 -> 0.67/0.07/0.26/0.01 | 33 (0.55) -> 33 (0.57) | 0.30 -> 0.29 | 0.17 -> 0.18 |
| cynoscephalae, mac | 0.96/0.04, 0 | 0.47/0.00/0.52/0.01 -> 0.46/0.00/0.52/0.01 | 30 (0.60) -> 30 (0.60) | 0.77 -> 0.78 | 0.26 -> 0.26 |
| cynoscephalae, rom | 0.44/0.56, 0 | 0.40/0.11/0.40/0.08 -> 0.40/0.11/0.40/0.09 | 29 (0.61) -> 29 (0.61) | 0.58 -> 0.57 | 0.35 -> 0.34 |
| gaugamela, mac | 0.62/0.38, 1 | 0.73/0.11/0.10/0.07 -> 0.72/0.11/0.10/0.08 | 21 (0.73) -> 23 (0.71) | 0.45 -> 0.44 | 0.15 -> 0.16 |
| gaugamela, per | 0.38/0.62, 4 | 0.47/0.32/0.11/0.09 -> 0.48/0.32/0.10/0.10 | 26 (0.68) -> 23 (0.73) | 0.50 -> 0.51 | 0.31 -> 0.30 |
| hastings, en | 0.90/0.10, 0 | 0.74/0.12/0.13/0.01 -> 0.72/0.11/0.16/0.01 | 19 (0.80) -> 15 (0.87) | 0.23 -> 0.21 | 0.14 -> 0.13 |
| hastings, nm | 0.22/0.78, 0 | 0.48/0.06/0.36/0.10 -> 0.48/0.07/0.34/0.10 | 23 (0.74) -> 18 (0.82) | 0.40 -> 0.33 | 0.25 -> 0.24 |
| hydaspes, ind | 0.55/0.45, 0 | 0.70/0.06/0.16/0.08 -> 0.68/0.06/0.16/0.10 | 31 (0.56) -> 39 (0.45) | 0.34 -> 0.33 | 0.16 -> 0.19 |
| hydaspes, mac | 1.00/0.00, 0 | 0.81/0.00/0.13/0.07 -> 0.82/0.00/0.13/0.06 | 35 (0.52) -> 42 (0.42) | 0.68 -> 0.67 | 0.20 -> 0.19 |
| leuctra, boeotian | 0.45/0.55, 0 | 0.84/0.00/0.16/0.01 -> 0.84/0.00/0.16/0.01 | 31 (0.61) -> 31 (0.61) | 0.58 -> 0.58 | 0.09 -> 0.09 |
| leuctra, spartan | 0.68/0.32, 0 | 0.70/0.01/0.24/0.06 -> 0.70/0.01/0.23/0.06 | 17 (0.81) -> 17 (0.81) | 0.56 -> 0.56 | 0.22 -> 0.21 |
| marathon, greek | 1.00/0.00, 0 | 0.79/0.00/0.21/0.00 -> 0.79/0.00/0.21/0.00 | 8 (0.92) -> 8 (0.92) | 0.05 -> 0.05 | 0.13 -> 0.13 |
| marathon, persian | 1.00/0.00, 0 | 0.72/0.00/0.28/0.00 -> 0.72/0.00/0.28/0.00 | 4 (0.97) -> 4 (0.97) | 0.08 -> 0.08 | 0.22 -> 0.22 |
| pharsalus, cae | 0.44/0.56, 1 | 0.52/0.09/0.24/0.15 -> 0.52/0.09/0.24/0.15 | 12 (0.92) -> 12 (0.92) | 0.35 -> 0.35 | 0.14 -> 0.14 |
| pharsalus, pom | 0.42/0.58, 1 | 0.34/0.42/0.20/0.04 -> 0.34/0.42/0.20/0.04 | 12 (0.92) -> 12 (0.92) | 0.36 -> 0.36 | 0.05 -> 0.05 |
| pydna, mac | 1.00/0.00, 0 | 0.50/0.00/0.43/0.07 -> 0.50/0.00/0.44/0.06 | 7 (0.96) -> 7 (0.96) | 0.26 -> 0.20 | 0.20 -> 0.18 |
| pydna, rom | 0.45/0.55, 0 | 0.32/0.21/0.40/0.08 -> 0.32/0.23/0.38/0.08 | 9 (0.93) -> 10 (0.92) | 0.35 -> 0.33 | 0.30 -> 0.28 |
| thermopylae, greek | 0.49/0.51, 0 | 0.82/0.02/0.15/0.01 -> 0.82/0.02/0.15/0.01 | 19 (0.73) -> 22 (0.72) | 0.86 -> 0.86 | 0.10 -> 0.10 |
| thermopylae, persian | 0.12/0.88, 0 | 0.50/0.09/0.33/0.07 -> 0.50/0.09/0.34/0.07 | 20 (0.72) -> 20 (0.72) | 0.00 -> 0.00 | 0.18 -> 0.19 |
| waterloo, al | 0.29/0.71, 1 | 0.36/0.26/0.25/0.13 -> 0.37/0.26/0.23/0.13 | 28 (0.63) -> 29 (0.62) | 0.25 -> 0.23 | 0.30 -> 0.30 |
| waterloo, fr | 0.39/0.61, 2 | 0.45/0.25/0.17/0.13 -> 0.45/0.25/0.17/0.13 | 33 (0.54) -> 33 (0.55) | 0.26 -> 0.25 | 0.31 -> 0.31 |
| zama, car | 0.02/0.98, 0 | 0.45/0.39/0.01/0.14 -> 0.45/0.39/0.02/0.14 | 19 (0.79) -> 18 (0.81) | 0.16 -> 0.16 | 0.18 -> 0.19 |
| zama, rom | 0.44/0.56, 0 | 0.47/0.20/0.11/0.22 -> 0.47/0.20/0.11/0.22 | 20 (0.78) -> 18 (0.80) | 0.06 -> 0.05 | 0.21 -> 0.21 |


Reading the tables:
- Of the formed men standing out of the fight, most are where the sources put them: 26% are reserves whose
  scripted order has not come yet ('script': Waterloo's Guard and Lobau, Austerlitz's Bagration and Guard before
  their hour), 14% stand at the place the scenario drew them up or on the station a move sent them to with no
  further order ('post': Gaugamela's Persian line infantry, Wellington's reserve cavalry, the Old Guard). Whether
  the sources leave each of those idle all day is a per-battle question for the battle owners; the audit lists
  them by command (`--dump`).
- The faults (27% of the audited men x minutes at base) were dominated by two decision faults, both fixed here
  as general mechanisms (section 3), and one geometry fault handed to the lattice workstream (section 4).
- Army level: at t=0 every battle's two fronts are within 10 deg of parallel except Austerlitz (44/37 deg; the
  armies on the real ground: the Allied columns already on their march off the Pratzen, the French facing east:
  for the Austerlitz owner). Through the fight the fronts are within 30 deg for 85-95% of front men in the ancient
  and medieval battles, 55-80% at Cowpens, Cynoscephalae (the broken-ground fight), Gaugamela and Hydaspes, and
  45-60% at Austerlitz and Waterloo, where the front is several separate fights (Hougoumont, La Haye Sainte,
  Plancenoit; Telnitz-Sokolnitz and the Pratzen) rather than one line.

Sourced exceptions tested (base, mean over seeds 1-4; `XTEST`):

| battle | test (source) | t0 | fight |
|---|---|---|---|
| Leuctra | Boeotian right refused, m behind the Theban column (Diod. 15.55.2) | 6 | 250 |
| Cannae | Libyans drawn back at the crescent's ends, m (Polyb. 3.113.7-8) | 99 | -24 |
| Cannae | Libyan wheel, deg off the army axis (Polyb. 3.115.9-10: faced to the flank) | 10 | 18 |
| Zama | Roman horse off the field, share > 500 m from any enemy (Polyb. 15.12.5-6, 15.14.7-8) | 0 | 0.8 |
| Zama | Carthaginian third line behind the first, m ("more than a stade", Polyb. 15.11.2) | 390 | 609 |
| Pharsalus | fourth line angle off the axis, deg (Caes. BC 3.89) | 35 | 54 |
| Pharsalus | third line behind the first, m (Caes. BC 3.89) | 152 | 451 |
| Hydaspes | Coenus' angle off the axis, deg (Arr. 5.16-17) | 9 | 71 |

Leuctra's refusal is not drawn up at t=0 (6 m) but appears in the fight (250 m); the Cannae crescent is drawn
convex (Libyans 99 m back) and goes concave (-24 m) as sources say, but the Libyan wheel reaches only 18 deg on
average where Polybius has them face to the flank (~90): the wheel is weak (Cannae deep pass, other owner).
Both re-examined in section 5: the 18 deg was the two wings averaged together (their inward facings cancel; per
wing 34.5 deg, and 0.51 of the Libyans' contacts with the legions come in off the struck body's front), and the
Leuctra refusal is formed in the advance in all three sources, so 6 m at t=0 is right and the test was wrong.

## 3. Causes and fixes

### 3.1 Halted behind any friend for good (`sup_line_k`)
Fault classes 2 and 3 at base: FAR and CLUTTERED `sup_hold|md=Attack|cmd=Attack` (0.046 + 0.041 of audited
men x minutes). Cause: `sup_hold_k` (tactics.rs decide_attack) halts a body marching on its objective at its
station behind **any** formed friend standing across its way and keeps it there while that friend stands. It is
sourced for a support behind its own front line (Livy 8.8.9-10, Polyb. 15.13.7), but nothing limited it to that.
Examples (base): Austerlitz s1 `Perm Musketeers 1/2` (col1_a) Idle sup_hold at (4141,10788) 08:02-13:16 behind the
`Russian Pavlograd Hussars` (kien_cav, Hold at its post, drawn up 1 km to the side); Austerlitz s1 Debilly's five
battalions (10e/21e Ligne) Idle at x 6680 09:28-12:00 behind d'Hautpoul's cuirassier line (drawn up 1 km behind
them). Counterfactual: with the halt limited to its own line (first version, `bs_v`), Perm stayed held by
march_hold after 30 s, the way round shut by the side-step (it looks only one step ahead).
Fix (`sup_line_k`): the halt is unchanged (it still stops at its station, as before); but behind a friend that is
not its line (not its own command, and not drawn up before it within the two bodies' widths, the quincunx
offset), after half a minute (march_hold_k's own wait) it side-steps beyond that friend's nearer flank (a waypoint
level with it, out by both bodies' extents and the 3 m dressing tolerance, plus its own extent so via_reach_k
passes it with the body clear) if its own footprint swept to that point meets no impassable ground and no formed
friend; else it goes on standing. Same in march_hold for move orders (not for hold/withdraw re-dressing on a
station). With it: Perm freed by 09:00 and in melee at Telnitz; sup_hold FAR 0.046 -> 0.023, CLUTTERED 0.041 ->
0.025. Two earlier versions were rejected: marching instead of halting (`Moving` at 0 m/s for hours, Debilly s1,
holes in Austerlitz 1.49 -> 2.85) and a detour to a point level with the friend's centre (passed at once under the
footprint, via_reach_k; Perm still held).

### 3.2 An attack on an empty place never ends (`obj_taken_k`)
Fault class 1 at base: FAR `idle_at_goal|md=Attack|cmd=Attack|nopend` 0.061, mostly Austerlitz (0.165 of its
audited men x minutes). Cause: an attack ordered on a place (Target::Pos) ends when its bodies stand on it
(decide_attack: no enemy within engage reach, back to its slot, Idle); the leader's initiative (command.rs
leader_ai) only looks at commands on a hold or a finished move, and is zero for obedience 1.0 leaders anyway.
Example: Austerlitz s1 Valhubert's and Beker's brigades on their objective (7248,1513)/(7481,1656) Idle
09:32-14:00, the enemy 1.5 km off, no scripted order left for them. Fix (`obj_taken_k`, command.rs leader_ai): a
command whose attack on a place is done (its standing bodies on their goals, the greater part of its men [U: half],
no enemy within engage reach), with no scripted order still to come and a commander whose own order is to attack,
is sent on by him, by courier (send_order), against the nearest enemy command within the 1500 m the initiative
rule already looks. Austerlitz s1: Suchet sends Beker on at 09:45, Valhubert at 09:53, Caffarelli Demont at 09:52;
23 such orders over the day. Class 1 0.061 -> 0.056 overall (Austerlitz FAR 0.289 -> 0.214 with both fixes, Pydna
0.091 -> 0.009). What remains is mostly commands whose parent has no attack order (Oudinot under Napoleon's HQ with
no order).

### 3.3 Not fixed here
- Thermopylae's queue in the narrows and the Immortals' column on the path, Cynoscephalae's Macedonian left in
  march column: sourced (Hdt. 7.210-212, 7.215-218; Polyb. 18.25.3-6) and counted legit.
- Hastings CLUTTERED idle Hold (0.12 of Hastings): a fyrd body closing its interval (close_interval) toward a
  neighbour that melee has pushed forward ends up 1 m behind it; box geometry, handed to the lattice
  (/tmp/claude-0/dpm/formations_for_lattice.md).
- Waterloo `1er Leger 1/2` (Soye) held 11:42-14:30 behind `6e Lanciers` (Pire), drawn up 50 m in front of it at
  t=0 (2260,3250) vs (2200,3300): by deployment its line, so it waits for a passage of lines (other workstream) or a
  layout check (Waterloo owner).
- MISFACED (0.035 -> 0.029) is spread thin: Zama's second line during the cavalry fight on its flank, Hastings'
  line after the pushes. No single cause above 0.01.

## 4. Gate

Landed in steps (each its own commit): (1) snapshot keys, this audit and report (no engine change); (2) both
switches in the engine at default 0 (byte-identical); (3) each switch flipped on once its 15 x 24 gate passed.
- `obj_taken_k` alone vs off (local, the pod down): 15 battles x 24 seeds summed delta -0.7 (threshold +-16):
  not worse. Fires in Austerlitz, Hydaspes and Waterloo only (the other 12 battles identical).
  Realism effect (both on vs sup_line_k alone, 15 x 4): holes 1.22 -> 1.20, face3 3.18 -> 3.18, drift_idle
  0.012 -> 0.012, idle_off 0.41 -> 0.42.
- `sup_line_k`: the first version (halt only behind its own line) 15 x 24: +0.8, but realism holes +13% and
  'Moving' at 0 m/s (rejected, section 3.1). Final version (landed aface62 at 0) vs off, 15 x 24 local: +0.4
  (threshold 16; Austerlitz -1.1, Hydaspes +1.0, the rest within +-0.6). Realism (15 x 4) base -> sup_line_k:
  face3 3.29 -> 3.18, spread 16.1 -> 15.6, idle_off 0.41 -> 0.41, relief 0.054 -> 0.045, holes 1.14 -> 1.22,
  drift_idle 0.011 -> 0.012, edge 0.12 -> 0.13.
- Physical invariants (`battlesim inv`, 15 battles x seeds 1-4): 0 at base, 0 with the final version of both on.
- Flips parked: both switches landed at 0 (aface62, byte-identical 15 x 4 eval --json). Turning them on removes
  the `: 0.0,` default lines aface62 added, which the landing guard refuses within 3 days without
  LAND_ALLOW_REMOVE: /tmp/claude-0/dpm/formations_flip_obj_taken.patch and formations_flip_sup_line.patch. Until
  then run them with BSIM_TUNE='{"sup_line_k":1,"obj_taken_k":1}'.
- Realism audit (realism_audit.py, 15 x 4, snapshots 120 s), base -> both on: face3 3.29 -> 3.18, spread 16.1 ->
  15.7, idle_off 0.41 -> 0.42, relief 0.054 -> 0.046, holes 1.14 -> 1.20, drift_idle 0.011 -> 0.012 (Austerlitz
  0 -> 0.007: Orel Musketeers 1/2 0.33 m/s Idle once, Bagration's Pavlograd Hussars 10:56-11:00), overlap, xcross,
  teleport, enemy_in 0 both.

## 5. The two sourced exceptions re-examined (wheel workstream, 2026-12-05)

Tools: scripts/analysis/formation_audit.py (tests changed as below); scratch /tmp/claude-0/dpm/wheel/ (wheelm.py
per-wing inward facing after the order, relf.py contact geometry, stall.py what holds a Libyan body, beside.py,
flankt.py, plot.py). Main fce110c, Cannae seeds 1-4, snapshots every 120 s.

### 5.1 Leuctra: the refusal is formed in the advance; the test was wrong

The three accounts: Xenophon (Hell. 6.4.12 [V]) gives the 50-deep Theban column and nothing on a refused wing.
Diodorus 15.55.2 [V, Oldfather, LacusCurtius]: the bravest on one wing, "the weakest he placed on the other wing"
with orders "to avoid battle and withdraw gradually during the enemy's attack"; "by forming his phalanx in oblique
formation" he meant to decide it with the elite wing. Plutarch Pel. 23.1 [V, Perrin, LacusCurtius]: "while
Epaminondas was drawing his phalanx obliquely towards the left" -- a phalanx led on obliquely, to which the
Spartans reacted by "opening up their right wing" (23.2). In both the obliquity comes from the left leading and
the right holding back and giving ground as the enemy comes on, not from a line drawn up at an angle. So the
sim's straight line at t=0 (the right 6 m behind the column) is what the sources support, and the 250 m in the
fight is the refusal. The XTEST now states the expectation as "t0 ~0, fight > 0"; no scenario or engine change.
Base (seeds 1-4): t0 6.2 m, fight 249.6 m: passes.

### 5.2 Cannae: why the Libyan wheel looked stalled, and what really holds it

1. **The measure.** The old test took the circular mean of both wings' facings off the army axis. Libyans W turn
   east (+), Libyans E west (-): averaged together they cancel (seed 1, 07:30: W +50, E -62, mean of the two ~-6).
   New test `inward`: per wing, its men-weighted facing off the axis signed toward the army's own centre line,
   then men-weighted over the wings. Base, fight window, seeds 1-4: **34.5 deg** (was reported 18). From each
   wing's wheel order to +90 min: W 26-60, E 4-65 by 30-min block, mean ~40. A second new test `flankhit`: share
   of Libyan-legion contact pairs in which the Libyan body stands more than 45 deg off the struck Roman body's
   front (geometry of the snapshot): **0.51** (W 0.39-0.59, E 0.42-0.77 by seed). The engine labels only ~0.2 of
   these contacts flank or rear: the Roman maniples have turned files to meet them (`turned_covers`) or a
   friend covers the junction (`line_aspect`), which is the drill (Polybius 3.115.12, maniples faced about).
2. **The order is not early.** The wheel fires 07:11-07:33 on `enemy_near` (Roman foot within 200 m). Read
   literally, Polybius 3.115.8 is "the Romans had the Libyans on both flanks": the first time any Roman foot
   body within 200 m lies 45-135 deg off a Libyan body's front is 07:10/07:18 (seed 1 W/E) and 07:22/07:32
   (seed 2) -- the same minutes. With the `enemy_near` alternative removed (pocket only, counterfactual) the
   Libyans stand on Hold until 09:42 (the pocket zone is never 75% Roman: the Gauls stand in it); the legions
   then do close in to a 720 m mass with the Libyans 170 m off each flank (seed 1, 08:20), but nobody turns.
3. **What holds it: the friend-held advance with a target.** Once ordered, all ten bodies of a wing take the
   same nearest Roman maniple as their front enemy (seed 1: Hastati R 1, the end maniple that drifted into the
   crescent's end and set the order off) and close on it. From the order to +90 min, 47% of the Libyans'
   body-snapshots (seed 1; 43% seed 3) are bodies standing (< 0.1 m/s) 'Charging', 'Moving' or 'Idle' with a
   friend within 2 m: their own second line (~60% of those; the block is two lines of five), the crescent's end
   (Gauls, Iberians) and the slingers. Only 24% are in melee. This is the open friend-held advance (a body with a
   target in reach has no halt-and-support rule, only relief_k's covering_friend for relief doctrines;
   friendheld_paused_notes.md item 1), which the cell-lattice body model is to subsume (a body closed up behind
   an engaged friend becomes the rear ranks of that mass: cannae_for_lattice.md). Not changed here: lattice owner.
4. **Tried and dropped: `flank_aim_k`.** The attack order aims (aim_k) at the point of the enemy's front opposite
   the attacker, at the enemy centroid's depth: for the Libyans' east-facing attack on rom_inf_r that put their
   slots 450 m north, alongside the Roman centroid (seed 1, 07:12: target (2057,1672) from (2004,2140)). Aiming
   at the nearest stretch of the enemy's flank instead changes nothing: once an enemy is within engagement reach,
   decide_attack's approach to the front enemy overwrites the slot (seed 1 goals identical at 07:14), and the
   measures moved within noise (seeds 1-4, inward over the fight W 31 -> 25, E 32 -> 30; flank share W 0.50 ->
   0.51, E 0.59 -> 0.54; seed 1 stall share unchanged).
   Not landed.
5. **Not the cause:** QUEUE item 13 (the Roman right on the river) is the horse's room to wheel (wheel_room_k),
   not the Libyans'; the room the Libyans lack is their own crescent end and second line (item 3).

Remaining for the wheel, by owner: the queue of the Libyans' own second line and of the crescent's ends
(lattice); the Roman mass not entering the pocket deep enough to pass between the Libyans (crescent recoil
d0815_car_centre and the Roman wings closing to the centre, Polybius 3.115.6 -- lattice and Cannae owners).

## 6. Marathon's sup_hold rise under collapse_file_k (mpa_, 2026-12-06)

Formation FAR at Marathon rose 0.031 -> 0.162 when collapse_file_k 1 and obj_taken_k 2 were adopted (8b3e9fe), all
`sup_hold|md=Attack|cmd=Attack`. Queued as "the Greek wings halt behind friends instead of wheeling on the Persian
centre". Traced on main ac11408, seeds 1-4, 120 s snapshots (scratch /tmp/claude-0/dpm/mpa/: s0, b0, v1-v3;
shq.py, who.py, tl.py).

**Not the wheel.** Of the Greek men x snapshots held in sup_hold, none falls while any Persian body is in hand
contact (s1-2): 48-56% while one Shaken/Wavering hazarabam withdraws to the ships, the rest with no formed Persian
left. The base (collapse_file_k 0, obj_taken_k 1) holds as many (s1 74k vs 79k men x snapshots); the FAR share rose
because the fight ends sooner and the fighting window (to the last contact: one taxis at the shore with a broken
body, 09:14-09:58 s1) covers more of the march to the ships. The scripted wheel (Hdt 6.113) fires and the wings
fight the centre in every seed.

**What holds them: two faults in the march to the ships** (the scripted attack on the points x 2580, Hdt 6.113,
deploy 'keep', given when the Persian centre is half routed, ~08:24):
1. *The pile carried as the arrangement.* The wheel's attack on the named command persian_centre sends every body of
   the wing at the same enemy, and by 08:22 Plataeans and Athenian left 1-4 stand within 50 m across (s1: y 740-799,
   six bodies of 100-188 m frontage). The 'keep' order rotates and carries that pile: athens_left's four slots lie
   within 27 m of each other (2567-2588, 840-867). The bodies then queue behind each other.
2. *sup_hold rings.* s1 with the slots dressed: Athenian left 2, side-stepping round left 1 by round_flank
   (waypoint 2019,1084), halts behind left 1, which is halted behind left 2 (a two-body ring; sup_cycle_k is 0);
   and the centre's taxis 1, routed round the marsh by path_k through (2070,1010), stands 'Moving' blocked by left
   1-2, which are halted behind it (BSIM_DEBUG_EL trace, `suphold` lines; 08:46-09:58).

**Fixes, at 0** (byte-identical: eval 15 x 4 --json vs ac11408):
- `keep_dress_k` (command.rs distribute, dress_pile): a 'keep' order does not keep a pile. Bodies whose fronts
  overlap across the order's front and that stand within two of their own depths + 5 m along it (the same rank;
  a second line at its support gap is untouched) are dressed out side by side at the 3 m dressing tolerance
  (line_dressing.md), the line's centre kept. Hdt 6.113 [S]: the victorious wings "drew together" before they fought
  the centre; Xen. Anab. 1.10.10 [S]: the Greeks re-formed their line before the second advance.
- `sup_mutual_k` (tactics.rs mutual_block): a body does not halt behind a marching friend whose own way (route
  point, waypoint, else goal) it stands across. The two-body case of sup_cycle_k's ring with the friend held by the
  march's own block; hillclimb_review.md item for sup_cycle_k: "a deadlock is a bug, not a modelling choice".

Marathon seeds 1-4, formation fault shares FAR / CLUTTERED:

| variant | FAR | CLUTTERED |
|---|---|---|
| main ac11408 | 0.194 | 0.117 |
| sup_cycle_k 1 | 0.173 | 0.120 |
| keep_dress_k 1 + sup_mutual_k 1 | 0.105 | 0.072 |
| + sup_cycle_k 1 | 0.102 | 0.063 |

What still stands after the battle: in s4 every Persian body is gone by 08:58 and the Greeks wait near their
points, which the script spaces 200 m apart for commands 400 m wide (athens_left 4 x 100 m): scenario data
[U], for the Marathon owner.

**Gate 1 stopped, keep_dress_k narrowed.** The first gate (frozen a3230a8, base vs keep_dress_k + sup_mutual_k +
sup_cycle_k) stood at -11.2 after chunk 0 (4 seeds), Cynoscephalae 81.5 -> 72.3 (Romans 4/4 -> 2/4). Isolated on
those seeds: keep_dress_k alone 73.7, sup_mutual_k + sup_cycle_k 79.0. The dressing ran at every 90 s retarget of an
attack on a named command ('keep' is the default deploy) and on fighting bodies, so a line pressed together in a
fight was re-spread every 90 s, and its rank band (two depths + 5 m) caught bodies queued one behind another. Now:
only on the order's issue, only bodies not fighting, only footprints overlapping along the front as well as across
it. Cynoscephalae seeds 0-3: 80.8 (base 81.5); Marathon s1-4 FAR / CLUTTERED 0.096 / 0.069 with all three on.

**Gate 2** (frozen d131853; base vs keep_dress_k 1 + sup_mutual_k 1 + sup_cycle_k 1; 15 x 24 local, six 4-seed
chunks): **+4.6** (threshold 16): Pharsalus 81.2 -> 84.2, Leuctra 76.3 -> 78.8, Thermopylae 88.2 -> 89.9, Hydaspes
+1.1, Gaugamela +1.0, Marathon 85.2 -> 85.3; Austerlitz -1.7, Hastings -1.5, Pydna -0.7, Zama -0.7. `inv` 15 x 1-4:
0 (60 runs). Formation audit s1-2: FAR 0.130 -> 0.112, CLUTTERED 0.058 -> 0.047, MISFACED 0.024 -> 0.026 (Marathon
0.162 / 0.139 -> 0.087 / 0.031, Cynoscephalae FAR 0.140 -> 0.051, Leuctra 0.315 -> 0.078; Hydaspes 0.037 -> 0.095 and
Pydna 0.009 -> 0.053 up). Realism audit s1-2 (--cells): overlap 0 / 0, rout_thru 0.09 -> 0.06 better; holes 18.46 ->
20.01, spread 242 -> 254, idle_off 4.38 -> 4.60, face3 298.3 -> 299.8 worse, per battle mixed at two seeds (holes up
at Cannae, Waterloo, Pydna, Hydaspes; down at Austerlitz, Hastings, Cynoscephalae). **Not flipped**: the rule asks the
realism audit no worse. Flip patches parked (/tmp/claude-0/dpm/mpa/flip_keep_dress_k.patch, flip_sup_mutual_k.patch,
flip_sup_cycle_k.patch, each a value line on main); until then BSIM_TUNE='{"keep_dress_k":1,"sup_mutual_k":1,"sup_cycle_k":1}'.

**Four-seed audit (phr_, 2026-12-06).** The two-seed audit was the only thing that held the flips back, so it was
extended to seeds 1-4. Setup: frozen d131853, realism `--cells` at 120 s snapshots, and the formation audit on the
same runs. Scratch: /tmp/claude-0/dpm/phr/run.

| metric (sum of 15 battles, mean of s1-4) | base | sup_mutual_k + sup_cycle_k | all three (+ keep_dress_k) |
|---|---|---|---|
| holes | 20.32 | 20.48 | 19.94 |
| idle_off | 4.14 | 5.01 | 5.21 |
| drift_idle | 16.57 | 17.37 | 16.50 |
| spread | 243.7 | 250.4 | 245.6 |
| face3 | 301.0 | 300.8 | 305.9 |
| rout_thru | 0.09 | 0.09 | 0.06 |
| overlap | 0 | 0 | 0 |
| formation FAR | 0.127 | 0.103 | 0.113 |
| CLUTTERED | 0.055 | 0.044 | 0.045 |
| MISFACED | 0.024 | 0.026 | 0.025 |

- **Holes are seed noise.** The two-seed rise in holes (18.46 -> 20.01) does not hold at four seeds.
  - Per seed, base / pair / all three: s1 19.39 / 18.74 / 20.44; s2 17.34 / 18.11 / 19.54;
    s3 22.07 / 22.52 / 22.36; s4 21.89 / 22.45 / 17.30.
  - The seed-to-seed spread (about 2) is larger than any arm's difference. keep_dress_k is not shown to open holes.
  - Spread is also noise: the per-seed deltas run from -24 to +34.
- **What is worse is idle_off.**
  - The pair raises it in all four seeds (+0.43 / +0.50 / +2.61 / +0.05), most at Cannae (+0.29), Pydna (+0.28)
    and Hastings (+0.19).
  - All three raise it in three of four seeds.
  - drift_idle is +0.80 with the pair (3 of 4 seeds). face3 is +5 with all three.
  - The Cannae s3 examples under the pair are mostly fugitives rallying with their commands under the general
    withdrawal (the Roman army broke earlier in that run), so part of the rise is a different course of battle,
    not a halt fault. It was not traced further.
- **Decision: not flipped.** The pair is not no-worse (idle_off, drift_idle), so its 24-seed gate was not run. For
  all three, the open audit items are idle_off and face3, not holes.
