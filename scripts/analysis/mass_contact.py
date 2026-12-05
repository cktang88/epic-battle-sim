#!/usr/bin/env python3
"""Where the men of a command group stand relative to the fight, from a `battlesim run --snap` record.

Each formed, non-fleeing body whose command id starts with PREFIX is put in one class per snapshot:
  contact                in hand contact with an enemy body (the snapshot's contact list);
  closed_behind_engaged  standing within 3 m behind a friend (across its own frontage) that is in contact or is
                         itself closed up behind one: the rear of a mass that is fighting;
  friend_ahead_<g>_<m>   behind a friend at gap g (<=3, 3-30, 30-80 m) whose file does not reach the fight;
  no_friend_ahead_<m>    nothing of its own side before it within 80 m (enemy<30: an enemy within 30 m);
m = moving (over 0.2 m/s since the last snapshot) or still. Shares are of men, over the clock window.
usage: mass_contact.py F.jsonl [--cmd=rom_inf] [--from=07:00] [--to=09:00] [--list=CLOCK]
       add --cells to judge by cells:
--cells: 'closed up' is judged by the two bodies' cells (snapshot key 'cl', BSIM_SNAP_OUTLINE=1; lattice.md 5a)
where both have them: the least separating-axis gap between a cell of one and a cell of the other. At lattice_k 3
the box is only the cells' fit, so its edge can stand metres off where the men stand.
(cannae_closeup_report.md; the gap is realism_audit.gap, the separating-axis distance of the two footprints)"""
import sys, json, math, collections, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from realism_audit import gap
from realism_audit import gap as box_gap, sgap, box
FLEE = {'Routing', 'Broken', 'Surrendered', 'Gone', 'Fleeing'}
opt = {a.split('=')[0][2:]: a.split('=', 1)[1] for a in sys.argv[1:] if a.startswith('--') and '=' in a}
F = next(a for a in sys.argv[1:] if not a.startswith('--'))
pfx = opt.get('cmd', 'rom_inf'); t0 = opt.get('from', '07:00'); t1 = opt.get('to', '09:00'); lst = opt.get('list')


CELLS = '--cells' in sys.argv


def gap(a, b):
    A, B = a.get('cl'), b.get('cl')
    if not (CELLS and A and B):
        return box_gap(a, b)
    g = 1e18
    for pa in A:
        ca = box(*pa[:5])
        for pb in B:
            if abs(pa[0] - pb[0]) + abs(pa[1] - pb[1]) - (pa[3] + pa[4] + pb[3] + pb[4]) > min(g, 80.0):
                continue
            g = min(g, sgap(ca, box(*pb[:5])))
    return max(g, 0.0)


def ahead(e, o):
    f = math.radians(e['f']); fx, fy = math.sin(f), -math.cos(f)
    rx, ry = o['x'] - e['x'], o['y'] - e['y']
    return rx * fx + ry * fy > 0 and abs(-rx * fy + ry * fx) < 0.5 * (e['w'] + o['w']) - 2


prev = {}; cls = collections.Counter(); men = collections.Counter(); T = 0
for L in open(F):
    r = json.loads(L)
    if r.get('type') != 'snap' or not (t0 <= r['clock'] <= t1):
        continue
    E = r['els']
    mine = [e for e in E if e['c'].startswith(pfx) and e['st'] not in FLEE]
    if not mine:
        continue
    side = mine[0]['s']
    en = [e for e in E if e['s'] != side and e['st'] not in FLEE]
    fr = [e for e in E if e['s'] == side and e['st'] not in FLEE and e['fm'] != 'skirmish']
    eng = {e['i'] for e in mine if e['k']}
    sup = set(); changed = True
    while changed:
        changed = False
        for e in mine:
            if e['i'] in eng or e['i'] in sup:
                continue
            if any((o['i'] in eng or o['i'] in sup) and o is not e and ahead(e, o) and gap(e, o) <= 3.0 for o in fr):
                sup.add(e['i']); changed = True
    for e in mine:
        m = e['m']; T += m; v = None
        if e['n'] in prev:
            p = prev[e['n']]; v = math.hypot(e['x'] - p[0], e['y'] - p[1]) / max(r['t'] - p[2], 1)
        prev[e['n']] = (e['x'], e['y'], r['t'])
        mv = 'moving' if v is not None and v > 0.2 else 'still'
        note = ''
        if e['i'] in eng:
            c = 'contact'
        elif e['i'] in sup:
            c = 'closed_behind_engaged'
        else:
            fa = [(gap(e, o), o) for o in fr if o is not e and ahead(e, o)]
            fa = [x for x in fa if x[0] < 80]
            ge = min((gap(e, o) for o in en), default=1e9)
            if fa:
                g, o = min(fa, key=lambda x: x[0])
                c = f'friend_ahead_{"<=3" if g <= 3 else "3-30" if g < 30 else "30-80"}_{mv}'
                note = f"ahead {o['n']} {g:.0f} m {o['a']}"
            else:
                c = f'no_friend_ahead_{mv}' + ('_enemy<30' if ge < 30 else '')
            if lst and r['clock'] == lst:
                print(r['clock'], e['n'], e['a'], c, f'enemy {ge:.0f} m', note)
        cls[c] += 1; men[c] += m
print(F, pfx, t0, t1)
for c, v in sorted(men.items(), key=lambda x: -x[1]):
    print(f'  {c:36s} men-share {v / max(T, 1):.3f}  body-snaps {cls[c]}')
print(f"  mass (contact + closed_behind_engaged) {(men['contact'] + men['closed_behind_engaged']) / max(T, 1):.3f}")
