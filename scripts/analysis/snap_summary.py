#!/usr/bin/env python3
"""Condense a `battlesim run|timeline <scn> --snap FILE` record into a readable per-command timeline.

usage: snap_summary.py FILE [--every MIN] [--cmd SUBSTR] [--els]
  every MIN  rows every MIN minutes (default 5)
  --cmd      only commands whose id contains SUBSTR
  --els      also print each element (pos, men, morale, cohesion, state, contacts)
Each command row shows centroid (x,y), men left / at start, mean morale M and cohesion C,
and element counts for contact, rout and surrender. Dashes mark averages with no men left.
The summary also includes events in order and checks at the end of the recording.
"""
import json, sys
from collections import defaultdict

args = sys.argv[1:]
if not args:
    sys.exit(__doc__)
path = args[0]
every = float(args[args.index('--every') + 1]) if '--every' in args else 5.0
cmdf = args[args.index('--cmd') + 1] if '--cmd' in args else None
show_els = '--els' in args

snaps, events, end = [], [], None
for line in open(path):
    r = json.loads(line)
    {'snap': snaps.append, 'event': events.append}.get(r['type'], lambda r: None)(r)
    if r['type'] == 'end':
        end = r
men0 = defaultdict(float)
if snaps:
    for e in snaps[0]['els']:
        men0[e['c']] += e['m']
ROUT = ('Routing', 'Fleeing', 'Rout', 'Broken')
last = -1e9
evi = 0
for s in snaps:
    if s['t'] - last < every * 60 - 1e-3 and s is not snaps[-1]:
        continue
    last = s['t']
    while evi < len(events) and events[evi]['t'] <= s['t']:
        ev = events[evi]
        if ev['kind'] not in ('impact', 'pursuit'):
            print(f"{ev['clock']} [{ev['kind']}] {ev['text']}")
        evi += 1
    print(f"--- {s['clock']} (t={s['t']:.0f}s)")
    by = defaultdict(list)
    for e in s['els']:
        by[(e['s'], e['c'])].append(e)
    for (side, c), es in sorted(by.items()):
        if cmdf and cmdf not in c:
            continue
        m = sum(e['m'] for e in es)
        if m:
            cx, cy, morale, cohesion = (sum(e[k] * e['m'] for e in es) / m for k in ('x', 'y', 'M', 'C'))
            centre = f"({cx:5.0f},{cy:5.0f})"
            means = f"M {morale:.2f} C {cohesion:.2f}"
        else:
            centre, means = "(    -,    -)", "M    - C    -"
        rout = sum(e['st'] in ROUT for e in es)
        surrendered = sum(e['st'] == 'Surrendered' for e in es)
        cont = sum(1 for e in es if e['k'])
        print(f"  {side:>8} {c:<24} {centre} men {m:6.0f}/{men0[c]:6.0f} {means} "
              f"els {len(es):2} contact {cont:2} rout {rout:2} surrendered {surrendered:2}")
        if show_els:
            for e in es:
                print(f"      {e['n']:<40} ({e['x']:.0f},{e['y']:.0f}) f{e['f']:.0f} men {e['m']:.0f} M {e['M']} C {e['C']} "
                      f"{e['st']}/{e['a']} k={e['k']} fe={e['fe']}")
for ev in events[evi:]:
    if ev['kind'] not in ('impact', 'pursuit'):
        print(f"{ev['clock']} [{ev['kind']}] {ev['text']}")
if end:
    print(f"=== end t={end['t']:.0f}s winner={end['winner']}")
    for sd in end['sides']:
        captured = f" captured {sd['captured']:.0f}" if sd.get('captured') is not None else ''
        print(f"  {sd['id']}: lost {sd['lost']:.0f}/{sd['men0']:.0f} killed {sd['killed']:.0f}{captured} broke={sd['broke']}")
        surrendered = sd.get('surrendered', sd.get('surrender_captured'))
        if surrendered is not None:
            print(f"    surrendered {surrendered:.1f} (included in captured)")
        if sd.get('surrender_killed'):
            print(f"    killed during surrender {sd['surrender_killed']:.1f} (included in killed)")
    if end.get('ended') is False:
        print("  Provisional checkpoints (battle in progress)")
    for cp in end['checkpoints']:
        result = cp.get('measured') if cp['value'] < 0 else None
        if not result:
            result = f"value={cp['value']:.3f}"
        print(f"  [{cp['grade']}] {'PASS' if cp['pass'] else 'FAIL'} {cp['id']:<26} {result}")
