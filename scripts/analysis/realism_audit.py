#!/usr/bin/env python3
"""Physical-realism audit over a snap file (battlesim run --snap F --snap-every S).

Flags things that cannot happen on a real field, independent of the score:
  overlap   friendly bodies standing on each other's ground, as `battlesim inv` counts them (phys.rs):
            close-order bodies whose rectangles overlap by more than 0.25 m; an elephant or chariot body
            by its beasts or cars (one elem_w x elem_d element per file_w x rank_d cell, the interval
            between them free ground), against a close-order body or another such body; a loose body
            of men (skirmish, cav_loose, open_order) against close-order friends when the ground they
            leave it is too small for its men at elem_w x elem_d a man (by more than a 0.25 m strip
            round its footprint), unless one of the two moved
            this tick (snapshot key 'mv': a passage through the intervals). Batteries and limbered
            guns are not counted. Snapshots carry x, y, w, d to 0.1 m and facing to 0.1 deg
            (open_order_report.md: rounding to 1 m flagged touching bodies)
  ovl_beast, ovl_loose  the overlap pairs with an elephant or chariot body / with a loose body
  relief    friend pairs on each other's ground while one passes the other's line in a relief (snapshot
            key 'pl', phys.rs `relief_passing`): not in overlap, as in `inv` and the eval's physical aspect
  xcross    subset of overlap where the two bodies' lines cross at >30 deg (an "X"; as inv `crossing`)
  enemy_in  enemy close-order bodies interpenetrating while neither is in melee (0.9 shrink, as inv)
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
  idle_off  formed Idle bodies facing > 90 deg from their command's mean facing (stale fronts, backs turned);
            not an all-round body (a square: its nominal facing means nothing, as the eval's physical aspect,
            fidelity.rs fid_sample, skips all_round formations)
  holes     intervals in a command's line of formed bodies (abreast: within 30 m along the mean facing)
            wider than its own interval at the first snapshot plus a body's width (a gap a body could stand in)
  xcell_f, xcell_e  bodies standing on each other: pairs of formed, non-fleeing bodies (friends / enemies) with
            a piece of one inside a piece of the other by more than 0.5 m (snapshot key 'cl', BSIM_SNAP_OUTLINE=1:
            the lattice's cells, or the box without it; lattice.rs `pieces`; rectangles, separating axes)
  xself     formed, non-fleeing bodies whose box outline as the viewer drew it before the lattice (key 'ol': the
            front set back by seg) crosses itself (a front folded back through its rear: the V or X)
  edge      fugitives standing (< 0.3 m/s) within 20 m of the map edge (needs --scen=SCENARIO.json)
  Visual defects (docs/research/audit/visual_defects.md; the three worst a viewer sees that the score does not):
  detached  formed bodies more than 1 km (edge to edge) from every other formed body of their command (a
            command of >= 3 formed bodies, guns not counted): a lone regiment or squadron kilometres from its
            own (body-snapshots per snapshot; detached_pct: share of formed body-snapshots)
  offmap    formed bodies with their centre more than 5 m outside the map (needs --scen): a Steady or
            Wavering body that gave ground or marched off the edge and stays there, unseen (offmap_pct)
  thin      close-order bodies over 100 m wide below half their ordered depth, compared at the snapshot's
            0.1 m precision. Excludes formation changes in progress (per snapshot, thin_pct gives the share).
  flee_into fugitives running toward the nearest formed enemy within 300 m (within 60 deg)
  onto      the next 300 m along the flight heading meets a formed enemy's padded footprint
            more than 50 m away, excluding enemies Charging or Pursuing. Both percentages count
            bodies Routing or Broken in consecutive snaps moving at least 0.25 m/s, using the
            difference in snapshot t (seconds) or --every for records without timestamps
  rally_near bodies Routing/Broken in one snapshot and formed in the next (a rally) standing within 150 m
            (gap) of a formed enemy (visual_defects.md #6), not counting rallies inside the command's or
            side's refuge (with --scen; attested: Arrian 5.17.2); rally_near_pct: share of rallies
Usage: realism_audit.py SNAP.jsonl [--every=SNAP_SECONDS] [--scen=SCENARIO.json] [--detail]
"""
import json, math, sys, itertools, collections, os, struct

_DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'crates', 'sim', 'data')
FORMS = {}
for _fn in sorted(os.listdir(_DATA)) if os.path.isdir(_DATA) else []:
    try:
        with open(os.path.join(_DATA, _fn), encoding='utf-8') as _library:
            for _f in json.load(_library).get('formations', []):
                FORMS[_f['id']] = _f
    except Exception:
        pass
BEAST = {'elephant_line', 'chariot_line'}

FLEE = {'Routing', 'Broken', 'Surrendered', 'Gone', 'Fleeing'}
COLUMN = {'column', 'march', 'mass_column', 'cav_column', 'limbered'}
LOOSE = {'skirmish', 'cav_loose', 'open_order'}
ALL_ROUND = {'square'}  # formations with all_round true in crates/sim/data/common.json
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


def box(x, y, f, w, d):
    f = math.radians(f)
    return (x, y, math.sin(f), -math.cos(f), math.cos(f), math.sin(f), w / 2, d / 2)


def sgap(A, B):
    """Signed separating-axis gap between two boxes (negative: overlap depth), as geom.rs Obb::gap."""
    g = -1e18
    for o in (A, B):
        for ax, ay in ((o[4], o[5]), (o[2], o[3])):
            def pr(q):
                c = q[0] * ax + q[1] * ay
                r = abs(q[4] * ax + q[5] * ay) * q[6] + abs(q[2] * ax + q[3] * ay) * q[7]
                return c - r, c + r
            a0, a1 = pr(A); b0, b1 = pr(B)
            g = max(g, b0 - a1, a0 - b1)
    return g


def corners(o):
    x, y, fx, fy, rx, ry, hw, hd = o
    return [(x + fx * hd * a - rx * hw * b, y + fy * hd * a - ry * hw * b) for a, b in ((1, 1), (1, -1), (-1, -1), (-1, 1))]


def common_polygon(A, B):
    """Intersection polygon in world coordinates, clipping A to B's sides."""
    poly = corners(A)
    x, y, fx, fy, rx, ry, hw, hd = B
    for nx, ny, h in ((fx, fy, hd), (-fx, -fy, hd), (rx, ry, hw), (-rx, -ry, hw)):
        lim = x * nx + y * ny + h; out = []
        for i in range(len(poly)):
            a, b = poly[i], poly[(i + 1) % len(poly)]
            da, db = a[0] * nx + a[1] * ny - lim, b[0] * nx + b[1] * ny - lim
            if da <= 0:
                out.append(a)
            if da * db < 0:
                t = da / (da - db); out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
        poly = out
        if len(poly) < 3:
            return []
    return poly


def area_common(A, B):
    """Area common to two boxes (A clipped to B's sides)."""
    poly = common_polygon(A, B)
    if not poly:
        return 0.0
    return abs(sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly)))) / 2


def kind(e):
    """'solid' (close order), 'beast' (elephants, chariots), 'loose' (loose men) or None (not counted)."""
    if e['st'] in FLEE or e['m'] <= 0:
        return None
    f = FORMS.get(e['fm'], {})
    if e['fm'] in BEAST:
        return 'beast'
    if f.get('elem_w', 0) > 0:
        return 'loose'
    if f.get('file_w', 1.0) < 2.0 and not f.get('open') and e['fm'] not in ('battery', 'limbered'):
        return 'solid'
    return None


def _f32(x):
    return struct.unpack('f', struct.pack('f', x))[0]


def _snapshot_dm(depth):
    """Positive depths as integer decimetres, matching write_snap's f32 multiply and round."""
    return math.floor(_f32(_f32(depth) * 10) + 0.5)


def thin_body(e, formation):
    """Compare an eligible body with its ordered depth, independent of its observed footprint."""
    if e['w'] <= 100:
        return False
    # The engine multiplies f32 ranks and rank spacing. At a half-decimetre boundary even
    # doing this product in double precision can move the reference to the next snapshot bin.
    ranks = e.get('r0', formation['ranks'])
    floor = 0.5 * _f32(ranks) * _f32(formation['rank_d'])
    return _snapshot_dm(e['d']) < _snapshot_dm(floor)


def elems(e):
    """The ground an elephant or chariot body's beasts stand on (phys.rs occ)."""
    f = FORMS[e['fm']]
    # (rounded half away from zero, as the engine's f32::round; Python's round() rounds half to even)
    nu = max(1, math.floor(e['w'] / f['file_w'] + 0.5)); nv = max(1, math.floor(e['d'] / f['rank_d'] + 0.5))
    pu, pv = e['w'] / nu, e['d'] / nv
    B = box(e['x'], e['y'], e['f'], e['w'], e['d'])
    ew, ed = min(f['elem_w'], pu), min(f['elem_d'], pv)
    out = []
    for k in range(nu):
        for l in range(nv):
            u = -e['w'] / 2 + (k + 0.5) * pu; v = -e['d'] / 2 + (l + 0.5) * pv
            out.append((B[0] + B[4] * u + B[2] * v, B[1] + B[5] * u + B[3] * v, B[2], B[3], B[4], B[5], ew / 2, ed / 2))
    return out


def ground_overlap(a, b, ka, kb, solids):
    """Whether friends a and b stand on each other's ground, as `battlesim inv` counts it."""
    if ka == 'loose' or kb == 'loose':
        if ka != 'solid' and kb != 'solid':
            return False
        l, o = (a, b) if ka == 'loose' else (b, a)
        L = box(l['x'], l['y'], l['f'], l['w'], l['d'])
        if sgap(L, box(o['x'], o['y'], o['f'], o['w'], o['d'])) >= -0.25 or l.get('mv') or o.get('mv'):
            return False
        f = FORMS[l['fm']]
        free = l['w'] * l['d'] - l['m'] * f['elem_w'] * f['elem_d']
        for q in solids:
            if q['s'] == l['s'] and abs(q['x'] - l['x']) + abs(q['y'] - l['y']) < (l['w'] + l['d'] + q['w'] + q['d']):
                free -= area_common(L, box(q['x'], q['y'], q['f'], q['w'], q['d']))
        return free < -0.5 * (l['w'] + l['d'])  # a 0.25 m strip round its footprint, as inv
    A = elems(a) if ka == 'beast' else [box(a['x'], a['y'], a['f'], a['w'], a['d'])]
    B = elems(b) if kb == 'beast' else [box(b['x'], b['y'], b['f'], b['w'], b['d'])]
    for x in A:
        for y in B:
            if abs(x[0] - y[0]) + abs(x[1] - y[1]) < 2 * (x[6] + x[7] + y[6] + y[7]) and sgap(x, y) < -0.25:
                return True
    return False


def _cross(p, q, r, t):
    def o(a, b, c):
        return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    return o(p, q, r) * o(p, q, t) < 0 and o(r, t, p) * o(r, t, q) < 0


def outlines_cross(A, B):
    pa = list(zip(A[0::2], A[1::2])); pb = list(zip(B[0::2], B[1::2]))
    if not pa or not pb:
        return False
    if max(x for x, _ in pa) < min(x for x, _ in pb) or max(x for x, _ in pb) < min(x for x, _ in pa):
        return False
    if max(y for _, y in pa) < min(y for _, y in pb) or max(y for _, y in pb) < min(y for _, y in pa):
        return False
    for i in range(len(pa)):
        p, q = pa[i], pa[(i + 1) % len(pa)]
        for j in range(len(pb)):
            if _cross(p, q, pb[j], pb[(j + 1) % len(pb)]):
                return True
    return False


def pieces_overlap(A, B, tol):
    for pa in A:
        ca = box(pa[0], pa[1], pa[2], pa[3], pa[4])
        for pb in B:
            if abs(pa[0] - pb[0]) + abs(pa[1] - pb[1]) > pa[3] + pa[4] + pb[3] + pb[4]:
                continue
            if sgap(ca, box(pb[0], pb[1], pb[2], pb[3], pb[4])) < -tol:
                return True
    return False


def angdiff(a, b):
    d = (a - b) % 360
    return min(d, 360 - d)


def formed(e):
    return e['st'] not in FLEE and e['fm'] not in LOOSE and e['fm'] != 'battery' and e['m'] > 0


def segment_entry(ax, ay, bx, by, body, pad=0.0):
    """Fraction along AB where it first meets the padded oriented box, or None."""
    x, y, fx, fy, rx, ry, hw, hd = obb(body)
    lo, hi = 0.0, 1.0
    for ux, uy, h in ((rx, ry, hw + pad), (fx, fy, hd + pad)):
        start = (ax - x) * ux + (ay - y) * uy
        delta = (bx - ax) * ux + (by - ay) * uy
        if abs(delta) < 1e-6:
            if abs(start) > h:
                return None
            continue
        a, b = sorted(((-h - start) / delta, (h - start) / delta))
        lo, hi = max(lo, a), min(hi, b)
        if lo > hi:
            return None
    return lo


def screened(e, o, E):
    """Is o screened from e by a formed friend of e (other than e) across the segment between their centres?"""
    ax, ay, bx, by = e['x'], e['y'], o['x'], o['y']
    mx, my, r = (ax + bx) / 2, (ay + by) / 2, math.hypot(bx - ax, by - ay) / 2 + 250
    for k in E:
        if k is e or k is o or k['s'] != e['s'] or abs(k['x'] - mx) > r or abs(k['y'] - my) > r:
            continue
        if segment_entry(ax, ay, bx, by, k) is not None:
            return True
    return False


def _flight_dm(value):
    """Recover exact CLI decimetres while retaining finer measurements from other sources."""
    dm = round(value * 10)
    return dm if value == _f32(dm / 10) else value * 10


def _flight_box(e):
    # Keep subtraction and the gap test in decimetres. Match obb's one-metre
    # minimum depth before changing units. The bearing stays in degrees.
    return dict(x=_flight_dm(e['x']), y=_flight_dm(e['y']), w=_flight_dm(e['w']),
                d=_flight_dm(max(1.0, e['d'])), f=e['f'])


def flight_samples(previous, current, formed_bodies, every):
    """Yield each moving fugitive once, with its cone and first box hits (body, metres)."""
    t0, t1 = previous.get('t'), current.get('t')
    dt = t1 - t0 if t0 is not None and t1 is not None else every
    if not math.isfinite(dt) or dt <= 0:
        return
    fleeing = ('Routing', 'Broken')
    old = {p['i']: p for p in previous['els'] if p['st'] in fleeing and p['m'] > 0}
    boxes = None
    dm_per_m = 10
    for e in current['els']:
        p = old.get(e['i'])
        if p is None or e['st'] not in fleeing or e['m'] <= 0:
            continue
        box = _flight_box(e)
        x, y = box['x'], box['y']
        dx, dy = x - _flight_dm(p['x']), y - _flight_dm(p['y'])
        distance = math.hypot(dx, dy)
        if distance < 0.25 * dt * dm_per_m:
            continue
        # Project from the current centre as in tactics.rs flight_clearance.
        reach = 300.0 * dm_per_m
        bx, by = x + reach * dx / distance, y + reach * dy / distance
        pad = min(box['w'] / 2, 30.0 * dm_per_m) + 10.0 * dm_per_m
        nearest = reach
        cone = onto = None
        if boxes is None:
            boxes = [(o, _flight_box(o)) for o in formed_bodies]
        for o, target in boxes:
            if o['s'] == e['s']:
                continue
            ox, oy = target['x'] - x, target['y'] - y
            d = math.hypot(ox, oy)
            if d < nearest:
                nearest = d
                cone = (o, d / dm_per_m) if ox * dx + oy * dy > 0.5 * d * distance else None
            # A wide line can cross the heading even when its centre is beyond 300 m.
            if o['a'] in ('Charging', 'Pursuing') or d > reach + (target['w'] + target['d']) / 2 + 2 * pad:
                continue
            entry = segment_entry(x, y, bx, by, target, pad)
            if entry is not None and gap(box, target) > 50 * dm_per_m:
                metres = entry * reach / dm_per_m
                if onto is None or metres < onto[1]:
                    onto = (o, metres)
        yield e, cone, onto


CELLS = False


def main():
    global CELLS
    CELLS = '--cells' in sys.argv
    path = sys.argv[1]; detail = '--detail' in sys.argv
    every = float(next((a.split('=')[1] for a in sys.argv if a.startswith('--every=')), 300))
    snaps = [json.loads(l) for l in open(path) if '"els"' in l]
    scen = next((a.split('=', 1)[1] for a in sys.argv if a.startswith('--scen=')), None)
    mapwh = None
    refuges = {}
    if scen:
        m = json.load(open(scen))['map']; mapwh = (m['width'], m['height'])
        # refuges (a command's, or its side's): rallying there is attested (Arrian 5.17.2, the Indian
        # horse "driven to the elephants, as to a friendly wall, for refuge"; Hdt 6.113, the ships)
        def _walk(o):
            if isinstance(o, dict):
                if isinstance(o.get('refuge'), dict) and o.get('id'):
                    refuges[o['id']] = (o['refuge']['at'][0], o['refuge']['at'][1], o['refuge'].get('radius', 0))
                for v in o.values():
                    _walk(v)
            elif isinstance(o, list):
                for v in o:
                    _walk(v)
        _walk(json.load(open(scen)))
    gap0 = {}
    tot = collections.Counter(); ex = collections.defaultdict(list); nsnap = 0
    prev = None; prev_t = None
    for k, s in enumerate(snaps):
        k_snap = k  # (the loose-core scale below reuses the name k: the snapshot index is kept here)
        E = [e for e in s['els'] if formed(e)]
        nsnap += 1
        G = [(e, kind(e)) for e in s['els']]
        G = [(e, k) for e, k in G if k]
        solids = [e for e, k in G if k == 'solid']
        for (a, ka), (b, kb) in itertools.combinations(G, 2):
            if math.hypot(a['x'] - b['x'], a['y'] - b['y']) > (a['w'] + b['w'] + a['d'] + b['d']) / 2:
                continue
            if a['s'] == b['s']:
                # (--cells, for lattice_k 3: two formed friends stand on each other's ground where their
                # cells do, as `inv` and the eval count them there; the boxes are only the cells' fit)
                if CELLS and ka == kb == 'solid' and a.get('cl') and b.get('cl') and not pieces_overlap(a['cl'], b['cl'], 0.25):
                    continue
                # (--cells, lattice_k 3: loose men and a formed friend, by the loose cells at their men's
                # own ground, men x elem_w x elem_d a cell (lattice.rs loose_core), against the friend's
                # cells, as `inv` counts them there)
                if CELLS and {ka, kb} == {'solid', 'loose'} and a.get('cl') and b.get('cl') and len(a['cl']) * len(b['cl']) > 1:
                    lo, so = (a, b) if ka == 'loose' else (b, a)
                    f = FORMS.get(lo['fm'], {})
                    need = lo['m'] / len(lo['cl']) * f.get('elem_w', 0) * f.get('elem_d', 0)
                    cores = []
                    for p in lo['cl']:
                        k = min(1.0, max(0.05, math.sqrt(need / max(p[3] * p[4], 1e-3))))
                        cores.append([p[0], p[1], p[2], p[3] * k, p[4] * k])
                    if not pieces_overlap(cores, so['cl'], 0.25):
                        continue
                elif not ground_overlap(a, b, ka, kb, solids):
                    continue
                # (a relief passing a line: the passage, counted apart as `inv` and the eval do)
                if a.get('pl') or b.get('pl'):
                    tot['relief'] += 1
                    continue
                tot['overlap'] += 1
                if 'beast' in (ka, kb):
                    tot['ovl_beast'] += 1
                if 'loose' in (ka, kb):
                    tot['ovl_loose'] += 1
                if min(angdiff(a['f'], b['f']), 180 - angdiff(a['f'], b['f'])) > 30:  # lines crossing, as inv
                    tot['xcross'] += 1; ex['xcross'].append((s['clock'], a['n'], b['n'], a['a'], b['a']))
                ex['overlap'].append((s['clock'], a['n'], b['n'], a['a'], b['a']))
            elif ka == kb == 'solid' and a['a'] != 'Melee' and b['a'] != 'Melee' and overlap(a, b):
                tot['enemy_in'] += 1; ex['enemy_in'].append((s['clock'], a['n'], b['n'], a['a'], b['a']))
        OL = [e for e in E if e.get('ol') and e['fm'] != 'limbered']  # (guns are not counted, as in overlap)
        for e in OL:
            P = list(zip(e['ol'][0::2], e['ol'][1::2])); n = len(P)
            if any(_cross(P[i], P[(i + 1) % n], P[j], P[(j + 1) % n]) for i in range(n) for j in range(i + 2, n) if not (i == 0 and j == n - 1)):
                tot['xself'] += 1; ex['xself'].append((s['clock'], e['n'], e['a']))
        for a, b in itertools.combinations(OL, 2):
            if math.hypot(a['x'] - b['x'], a['y'] - b['y']) > (a['w'] + b['w'] + a['d'] + b['d']) / 2 + 30:
                continue
            if a.get('pl') or b.get('pl'):
                continue
            if pieces_overlap(a.get('cl', []), b.get('cl', []), 0.5):
                key = 'xcell_f' if a['s'] == b['s'] else 'xcell_e'
                tot[key] += 1; ex[key].append((s['clock'], a['n'], b['n'], a['a'], b['a']))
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
        # visual defects (visual_defects.md): detached bodies, paper-thin ribbons, fugitives running into the enemy
        cmd_f = collections.defaultdict(list)
        for e in E:
            cmd_f[e['c']].append(e)
        for c, L in cmd_f.items():
            L = [e for e in L if e['fm'] not in ('battery', 'limbered')]  # (guns are posted apart by design)
            if len(L) < 3:
                continue
            for e in L:
                tot['detached_n'] += 1
                # (edge to edge: a 500 m elephant line or brigade line is not detached from its neighbour)
                if min(math.hypot(o['x'] - e['x'], o['y'] - e['y']) - (e['w'] + o['w']) / 2 for o in L if o is not e) > 1000:
                    tot['detached'] += 1; ex['detached'].append((s['clock'], e['n'], e['c'], e['a']))
        for e in E:
            f = FORMS.get(e['fm'], {})
            if kind(e) != 'solid' or f.get('ranks', 0) < 2 or not f.get('rank_d'):
                continue
            # (a body in a change of formation, 'fx', is between its two footprints: a column
            # deploying into line is wider than the column and shallower for the minutes the
            # deployment takes, Reglement 1791 ecole de bataillon; the ranks are the body's own
            # order, 'r0', where the snapshot gives them: Marathon's centre 4 deep, Herodotus 6.111)
            if e.get('fx'):
                continue
            tot['thin_n'] += 1
            if thin_body(e, f):
                tot['thin'] += 1; ex['thin'].append((s['clock'], e['n'], e['fm'], round(e['w']), round(e['d'], 1)))
        if mapwh:
            for e in E:
                tot['offmap_n'] += 1
                if min(e['x'], e['y'], mapwh[0] - e['x'], mapwh[1] - e['y']) < -5:
                    tot['offmap'] += 1; ex['offmap'].append((s['clock'], e['n'], e['st'], round(e['x']), round(e['y'])))
        if prev is not None:
            for e, cone, onto in flight_samples(snaps[k_snap - 1], s, E, every):
                for key, hit in (('flee_into', cone), ('onto', onto)):
                    tot[key + '_n'] += 1
                    if hit is not None:
                        o, metres = hit
                        tot[key] += 1; ex[key].append((s['clock'], e['n'], o['n'], round(metres)))
            pmr = {p['i']: p for p in prev}
            for e in E:
                p = pmr.get(e['i'])
                if p is None or p['st'] not in ('Routing', 'Broken'):
                    continue
                rf = refuges.get(e['c']) or refuges.get(e['s'])
                if rf and math.hypot(e['x'] - rf[0], e['y'] - rf[1]) <= rf[2]:
                    continue  # (re-formed in its refuge: attested, see refuges above)
                tot['rally_near_n'] += 1
                near = [o for o in E if o['s'] != e['s'] and abs(o['x'] - e['x']) + abs(o['y'] - e['y']) < 1500]
                g = min((gap(e, o) for o in near), default=1e9)
                if g < 150:
                    tot['rally_near'] += 1; ex['rally_near'].append((s['clock'], e['n'], e['st'], round(g)))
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
                if e['a'] == 'Idle' and e['fm'] not in ALL_ROUND and angdiff(e['f'], mf) > 90:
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
        k = k_snap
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
    for k in ('detached', 'thin', 'flee_into', 'onto', 'offmap', 'rally_near'):
        if tot[k + '_n']:
            out[k + '_pct'] = round(100 * tot[k] / tot[k + '_n'], 2)
        out.pop(k + '_n', None)
    print(json.dumps(out))
    if detail:
        for k, v in ex.items():
            print(f'-- {k} ({len(v)})')
            for r in v[:8]:
                print('  ', r)


if __name__ == '__main__':
    main()
