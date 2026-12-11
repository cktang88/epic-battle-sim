#!/usr/bin/env python3
"""Crescent yield at Cannae (analysis only): how far the Carthaginian centre's front gives ground and
whether the crescent turns from convex to concave (Polybius 3.115.5-12; Livy 22.47.4-10).

usage: crescent_yield.py SNAP.jsonl [--every 300]

From a `battlesim run --snap` record. The crescent is the formed bodies of the commands car_gaul_* and
car_iber_*. The Carthaginian axis is map +y (the Romans face map south, -y is toward them). The span the
crescent held at 06:30 is cut into 8 bins along x; each bin's front is the least y (the body nearest the
Romans, its centre less half its depth). Printed per time:
  give_c  mean rearward move of the four middle bins' front since 06:30, metres (+ = given ground)
  bulge   mean front y of the two outer bins on each end minus that of the four middle bins, metres
          (+ = convex, the centre ahead of the ends; - = concave, the pocket)
  lib     whether any Libyan body (car_lib_*) is in melee (has a contact)
"""
import json, sys

def is_cres(e):
    return e['c'].startswith(('car_gaul', 'car_iber'))

def formed(e):
    return e['st'] in ('Steady', 'Shaken', 'Wavering') and e['m'] > 0

def main():
    path = sys.argv[1]
    every = 300.0
    if '--every' in sys.argv:
        every = float(sys.argv[sys.argv.index('--every') + 1])
    snaps = [json.loads(l) for l in open(path) if l.startswith('{"clock"') and '"els"' in l]
    snaps = [s for s in snaps if 'els' in s]
    c0 = [e for e in snaps[0]['els'] if is_cres(e)]
    x0, x1 = min(e['x'] for e in c0), max(e['x'] for e in c0)
    nb = 8
    def fronts(s):
        f = [None] * nb
        for e in s['els']:
            if not is_cres(e) or not formed(e):
                continue
            b = int((e['x'] - x0) / (x1 - x0 + 1e-6) * nb)
            if 0 <= b < nb:
                y = e['y'] - 0.5 * e['d']
                f[b] = y if f[b] is None else min(f[b], y)
        return f
    f0 = fronts(snaps[0])
    mid, outer = [2, 3, 4, 5], [0, 1, 6, 7]
    print('clock  t     give_c  bulge  lib  [front give per bin, m]')
    nxt = 0.0
    for s in snaps:
        if s['t'] + 1e-6 < nxt:
            continue
        nxt = s['t'] + every
        f = fronts(s)
        g = [(f[i] - f0[i]) if f[i] is not None and f0[i] is not None else None for i in range(nb)]
        gm = [g[i] for i in mid if g[i] is not None]
        om = [f[i] for i in outer if f[i] is not None]
        mm = [f[i] for i in mid if f[i] is not None]
        give = sum(gm) / len(gm) if gm else float('nan')
        bulge = (sum(om) / len(om) - sum(mm) / len(mm)) if om and mm else float('nan')
        lib = any(e['c'].startswith('car_lib') and e.get('k') for e in s['els'])
        bins = ' '.join('  - ' if v is None else f'{v:4.0f}' for v in g)
        print(f"{s['clock']}  {s['t']:5.0f} {give:7.1f} {bulge:6.1f}  {'Y' if lib else '.'}   {bins}")

main()
