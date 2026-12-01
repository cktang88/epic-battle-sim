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
  drift     bodies Idle in consecutive snaps that moved >0.2 m/s on average (idle bodies sliding).
            At 300 s snapshots most of these are bodies that marched (Moving) between two idle spells
  drift_idle bodies that moved >0.2 m/s on average in the ticks they stood Idle between two snaps
            (the engine's per-body idle metres, snapshot key 'im'; only with snap files that have it)
  blob      formed non-column bodies deeper than 2x their width, or loose bodies deeper than wide
  teleport  displacement between consecutive snaps faster than 7 m/s (foot) / 12 m/s (horse)
  face2     as face, against the nearest enemy that is not locked in melee (an enemy fighting a
            neighbour is the neighbour's to face)
  face3     as face2, the measure of the eval's physical aspect (fidelity.rs fid_sample): not for a body
            in hand contact (in Melee or a Lull, or touching an enemy: its facing is the fight's), and a
            body whose nearest free enemy is screened by a formed friend across the line between them
            passes if it faces within 60 deg of its command's front ('cf', a support line)
  spread    per-command facing spread: circular standard deviation (deg) of the facings of a command's
            formed, non-fleeing bodies (commands with >= 3), averaged over commands and snapshots
  idle_off  formed Idle bodies facing > 90 deg from their command's mean facing (stale fronts, backs turned)
  holes     intervals in a command's line of formed bodies (abreast: within 30 m along the mean facing)
            wider than its own interval at the first snapshot plus a body's width (a gap a body could stand in)
  edge      fugitives standing (< 0.3 m/s) within 20 m of the map edge (needs --scen=SCENARIO.json)
Usage: realism_audit.py SNAP.jsonl [--every=SNAP_SECONDS] [--scen=SCENARIO.json] [--detail]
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


def screened(e, o, E):
    """Is o screened from e by a formed friend of e (other than e) across the segment between their centres?"""
    ax, ay, bx, by = e['x'], e['y'], o['x'], o['y']
    mx, my, r = (ax + bx) / 2, (ay + by) / 2, math.hypot(bx - ax, by - ay) / 2 + 250
    for k in E:
        if k is e or k is o or k['s'] != e['s'] or abs(k['x'] - mx) > r or abs(k['y'] - my) > r:
            continue
        f = math.radians(k['f']); rx, ry, fx, fy = math.cos(f), math.sin(f), math.sin(f), -math.cos(f)
        hw, hd = k['w'] / 2, max(k['d'], 1.0) / 2
        u0, v0 = (ax - k['x']) * rx + (ay - k['y']) * ry, (ax - k['x']) * fx + (ay - k['y']) * fy
        u1, v1 = (bx - k['x']) * rx + (by - k['y']) * ry, (bx - k['x']) * fx + (by - k['y']) * fy
        t0, t1, ok = 0.0, 1.0, True
        for p0, p1, h in ((u0, u1, hw), (v0, v1, hd)):
            d = p1 - p0
            if abs(d) < 1e-6:
                if abs(p0) > h:
                    ok = False; break
            else:
                ta, tb = sorted(((-h - p0) / d, (h - p0) / d))
                t0, t1 = max(t0, ta), min(t1, tb)
                if t0 > t1:
                    ok = False; break
        if ok:
            return True
    return False


def main():
    path = sys.argv[1]; detail = '--detail' in sys.argv
    every = float(next((a.split('=')[1] for a in sys.argv if a.startswith('--every=')), 300))
    snaps = [json.loads(l) for l in open(path) if '"els"' in l]
    scen = next((a.split('=', 1)[1] for a in sys.argv if a.startswith('--scen=')), None)
    mapwh = None
    if scen:
        m = json.load(open(scen))['map']; mapwh = (m['width'], m['height'])
    gap0 = {}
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
                # the same against the nearest enemy that is free (not locked in melee with someone)
                free = [o for o in foes if o['a'] != 'Melee']
                if free:
                    o = min(free, key=lambda o: (o['x'] - e['x']) ** 2 + (o['y'] - e['y']) ** 2)
                    dist = math.hypot(o['x'] - e['x'], o['y'] - e['y'])
                    if 1 < dist < 400:
                        brg = math.degrees(math.atan2(o['x'] - e['x'], -(o['y'] - e['y'])))
                        tot['face2_n'] += 1
                        if angdiff(brg, e['f']) > 60:
                            tot['face2'] += 1; ex['face2'].append((s['clock'], e['n'], e['a'], round(angdiff(brg, e['f'])), round(dist), o['n']))
                        if e['a'] not in ('Melee', 'Lull') and not e.get('k'):
                            tot['face3_n'] += 1
                            cf = e.get('cf')
                            if angdiff(brg, e['f']) > 60 and not (cf is not None and angdiff(cf, e['f']) <= 60 and screened(e, o, E)):
                                tot['face3'] += 1; ex['face3'].append((s['clock'], e['n'], e['a'], round(angdiff(brg, e['f'])), round(dist), o['n']))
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
        # per-command facing spread, stale fronts and holes in the line
        bycmd = collections.defaultdict(list)
        for e in E:
            bycmd[e['c']].append(e)
        for c, L in bycmd.items():
            if len(L) < 3:
                continue
            sx = sum(math.sin(math.radians(e['f'])) for e in L); cx = sum(math.cos(math.radians(e['f'])) for e in L)
            R = min(math.hypot(sx, cx) / len(L), 1.0)
            tot['spread'] += math.degrees(math.sqrt(-2 * math.log(max(R, 1e-6)))); tot['spread_n'] += 1
            mf = math.degrees(math.atan2(sx, cx))
            for e in L:
                if e['a'] == 'Idle' and angdiff(e['f'], mf) > 90:
                    tot['idle_off'] += 1; ex['idle_off'].append((s['clock'], e['n'], round(e['f']), round(mf)))
            fw = (math.sin(math.radians(mf)), -math.cos(math.radians(mf))); rt = (-fw[1], fw[0])
            P = sorted(L, key=lambda e: e['x'] * rt[0] + e['y'] * rt[1])
            gaps = []
            for a, b in zip(P, P[1:]):
                if abs((b['x'] - a['x']) * fw[0] + (b['y'] - a['y']) * fw[1]) > 30:
                    continue
                along = (b['x'] - a['x']) * rt[0] + (b['y'] - a['y']) * rt[1]
                gaps.append((along - (a['w'] + b['w']) / 2, (a['w'] + b['w']) / 2, a, b))
            if c not in gap0 and gaps:
                gap0[c] = sorted(g[0] for g in gaps)[len(gaps) // 2]
            for g, w, a, b in gaps:
                if c in gap0 and g > max(gap0[c], 0) + w and g < 600:
                    tot['holes'] += 1; ex['holes'].append((s['clock'], a['n'], b['n'], round(g)))
        if mapwh:
            for e in s['els']:
                if e['st'] in ('Routing', 'Broken') and e['m'] > 0 and min(e['x'], e['y'], mapwh[0] - e['x'], mapwh[1] - e['y']) < 20:
                    tot['edge'] += 1; ex['edge'].append((s['clock'], e['n'], round(e['m'])))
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
                if 'im' in e and 'im' in p:
                    vi = (e['im'] - p['im']) / max(dt - prev_t, 1e-6)
                    if vi > 0.2:
                        tot['drift_idle'] += 1; ex['drift_idle'].append((s['clock'], e['n'], e['fm'], round(vi, 2)))
                if v > lim and e['st'] not in FLEE:
                    tot['teleport'] += 1; ex['teleport'].append((s['clock'], e['n'], round(v, 1)))
        prev = s['els']; prev_t = k * every
    out = {k: round(v / max(nsnap, 1), 2) for k, v in tot.items()}
    if tot['face_n']:
        out['face_pct'] = round(100 * tot['face'] / tot['face_n'], 1)
    if tot['face2_n']:
        out['face2_pct'] = round(100 * tot['face2'] / tot['face2_n'], 1)
    if tot['face3_n']:
        out['face3_pct'] = round(100 * tot['face3'] / tot['face3_n'], 1)
    if tot['spread_n']:
        out['spread'] = round(tot['spread'] / tot['spread_n'], 1)
    out.pop('spread_n', None)
    print(json.dumps(out))
    if detail:
        for k, v in ex.items():
            print(f'-- {k} ({len(v)})')
            for r in v[:8]:
                print('  ', r)


if __name__ == '__main__':
    main()
