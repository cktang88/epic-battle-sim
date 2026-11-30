#!/usr/bin/env python3
"""Physical-realism audit over a snap file (battlesim run --snap F --snap-every S).

Flags things that cannot happen on a real field, independent of the score:
  overlap   formed friendly bodies whose rectangles intersect (they would be marching through each other)
  xcross    subset of overlap where the two bodies' facings differ by >30 deg (an "X" of crossing lines)
  enemy_in  enemy formed bodies interpenetrating while neither is in melee
  face      formed, non-fleeing bodies within 400 m of an enemy that face >60 deg away from the nearest enemy
  shape     march/route columns that are wider than deep (a closed column of divisions IS wider than deep:
            1791 Reglement art. 80-83, ~38 x 9 m, so 'column'/'mass_column' are not flagged)
  melee_far bodies in Melee whose nearest enemy rectangle (incl. fugitives being cut down) is >25 m away
  rout_thru fleeing bodies inside a formed enemy body (running through the enemy)
  drift     bodies Idle in consecutive snaps that moved >0.2 m/s on average (idle bodies sliding)
  blob      formed non-column bodies deeper than 2x their width, or loose bodies deeper than wide
  teleport  displacement between consecutive snaps faster than 7 m/s (foot) / 12 m/s (horse)
Usage: realism_audit.py SNAP.jsonl [--every=SNAP_SECONDS] [--detail]
"""
import json, math, sys, itertools, collections

FLEE = {'Routing', 'Broken', 'Surrendered', 'Gone', 'Fleeing'}
COLUMN = {'column', 'march', 'mass_column', 'cav_column', 'limbered'}
LOOSE = {'skirmish', 'cav_loose', 'open_order'}
HORSE = ('cav', 'horse', 'chariot', 'eleph')


def obb(e):
    f = math.radians(e['f'])
    return (e['x'], e['y'], math.sin(f), -math.cos(f), math.cos(f), math.sin(f), e['w'] / 2, max(e['d'], 1.0) / 2)


def overlap(a, b, shrink=0.9):
    A, B = obb(a), obb(b)
    for o in (A, B):
        for ax, ay in ((o[4], o[5]), (o[2], o[3])):
            def pr(q):
                c = q[0] * ax + q[1] * ay
                r = (abs(q[4] * ax + q[5] * ay) * q[6] + abs(q[2] * ax + q[3] * ay) * q[7]) * shrink
                return c - r, c + r
            a0, a1 = pr(A); b0, b1 = pr(B)
            if a1 <= b0 or b1 <= a0:
                return False
    return True


def gap(a, b):
    """Separating-axis lower bound on the distance between two rectangles (0 if they touch)."""
    A, B = obb(a), obb(b); g = 0.0
    for o in (A, B):
        for ax, ay in ((o[4], o[5]), (o[2], o[3])):
            def pr(q):
                c = q[0] * ax + q[1] * ay
                r = abs(q[4] * ax + q[5] * ay) * q[6] + abs(q[2] * ax + q[3] * ay) * q[7]
                return c - r, c + r
            a0, a1 = pr(A); b0, b1 = pr(B)
            g = max(g, b0 - a1, a0 - b1)
    return g


def angdiff(a, b):
    d = (a - b) % 360
    return min(d, 360 - d)


def formed(e):
    return e['st'] not in FLEE and e['fm'] not in LOOSE and e['fm'] != 'battery' and e['m'] > 0


def main():
    path = sys.argv[1]; detail = '--detail' in sys.argv
    every = float(next((a.split('=')[1] for a in sys.argv if a.startswith('--every=')), 300))
    snaps = [json.loads(l) for l in open(path) if '"els"' in l]
    tot = collections.Counter(); ex = collections.defaultdict(list); nsnap = 0
    prev = None; prev_t = None
    for k, s in enumerate(snaps):
        E = [e for e in s['els'] if formed(e)]
        nsnap += 1
        for a, b in itertools.combinations(E, 2):
            if math.hypot(a['x'] - b['x'], a['y'] - b['y']) > (a['w'] + b['w'] + a['d'] + b['d']) / 2:
                continue
            if not overlap(a, b):
                continue
            if a['s'] == b['s']:
                tot['overlap'] += 1
                if angdiff(a['f'], b['f']) > 30:
                    tot['xcross'] += 1; ex['xcross'].append((s['clock'], a['n'], b['n'], a['a'], b['a']))
                ex['overlap'].append((s['clock'], a['n'], b['n'], a['a'], b['a']))
            elif a['a'] != 'Melee' and b['a'] != 'Melee':
                tot['enemy_in'] += 1; ex['enemy_in'].append((s['clock'], a['n'], b['n'], a['a'], b['a']))
        alive = collections.defaultdict(list)
        for o in s['els']:
            if o['st'] not in FLEE and o['m'] > 0:
                alive[o['s']].append(o)
        for e in E:
            foes = [o for side, L in alive.items() if side != e['s'] for o in L]
            if foes:
                o = min(foes, key=lambda o: (o['x'] - e['x']) ** 2 + (o['y'] - e['y']) ** 2)
                dist = math.hypot(o['x'] - e['x'], o['y'] - e['y'])
                if dist < 400 and dist > 1:
                    brg = math.degrees(math.atan2(o['x'] - e['x'], -(o['y'] - e['y'])))
                    tot['face_n'] += 1
                    if angdiff(brg, e['f']) > 60:
                        tot['face'] += 1; ex['face'].append((s['clock'], e['n'], e['a'], round(angdiff(brg, e['f'])), round(dist)))
            if e['a'] == 'Melee' and foes and min((gap(e, o) for o in s['els'] if o['s'] != e['s'] and o['m'] > 0 and o['st'] != 'Gone' and abs(o['x'] - e['x']) + abs(o['y'] - e['y']) < 1500), default=1e9) > 25:
                tot['melee_far'] += 1; ex['melee_far'].append((s['clock'], e['n'], e['fm']))
            if (e['fm'] not in COLUMN and e['fm'] != 'square' and e['d'] > 2 * e['w']):
                tot['blob'] += 1; ex['blob'].append((s['clock'], e['n'], e['fm'], round(e['w']), round(e['d'])))
            if e['fm'] in ('march', 'cav_column') and e['w'] > e['d'] * 1.2:
                tot['shape'] += 1; ex['shape'].append((s['clock'], e['n'], e['fm'], round(e['w']), round(e['d'])))
        for e in s['els']:
            if e['st'] in FLEE and e['m'] > 0 and e['st'] != 'Gone':
                if e['fm'] in LOOSE and e['d'] > e['w'] * 1.5:
                    tot['blob'] += 1; ex['blob'].append((s['clock'], e['n'], e['fm'], round(e['w']), round(e['d'])))
                for o in E:
                    if o['s'] != e['s'] and abs(o['x'] - e['x']) + abs(o['y'] - e['y']) < 600 and overlap(e, o, 0.7):
                        tot['rout_thru'] += 1; ex['rout_thru'].append((s['clock'], e['n'], o['n'])); break
        if prev is not None:
            dt = k * every
            pm = {e['i']: e for e in prev}
            for e in s['els']:
                p = pm.get(e['i'])
                if p is None or dt is None or prev_t is None:
                    continue
                v = math.hypot(e['x'] - p['x'], e['y'] - p['y']) / max(dt - prev_t, 1e-6)
                lim = 12 if any(h in (e['fm'] + e['n']).lower() for h in HORSE) else 7
                if e['a'] == 'Idle' and p['a'] == 'Idle' and v > 0.2:
                    tot['drift'] += 1; ex['drift'].append((s['clock'], e['n'], e['fm'], round(v, 2)))
                if v > lim and e['st'] not in FLEE:
                    tot['teleport'] += 1; ex['teleport'].append((s['clock'], e['n'], round(v, 1)))
        prev = s['els']; prev_t = k * every
    out = {k: round(v / max(nsnap, 1), 2) for k, v in tot.items()}
    if tot['face_n']:
        out['face_pct'] = round(100 * tot['face'] / tot['face_n'], 1)
    print(json.dumps(out))
    if detail:
        for k, v in ex.items():
            print(f'-- {k} ({len(v)})')
            for r in v[:8]:
                print('  ', r)


if __name__ == '__main__':
    main()
