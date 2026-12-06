#!/usr/bin/env python3
"""Formation audit: where each army's formed bodies stand against the enemy's front, from `battlesim run --snap`
records (snapshot keys of crates/cli/src/main.rs write_snap: md mode, gx/gy goal, sh sup_hold, rp relief/screen
passage, ot order time, dx/dy where drawn up, and per snapshot `cmds` each command's standing order).

Per body, over the fighting period (the first to the last snapshot with a formed body in hand contact), for every formed,
non-fleeing body of close order (loose skirmishers, horse in loose order and guns excluded) that is not itself in
hand contact or firing:
  FAR        not in its side's fighting line (the bodies within 250 m of a formed enemy and every friend joined to
             them by intervals under 60 m), and its nearest formed enemy and its own side's nearest engaged body
             are both more than 250 m away
             (the audit's threshold, about a charge plus a musket/bow range) beyond what its role allows: a body
             drawn up behind a friend (a second line / reserve at t=0) is allowed its own depth behind that front
  CLUTTERED  standing behind a formed friend (ahead along its own facing, across half its width) at a gap of
             under two of its own depths + 5 m and not in a passage of lines, unless it was drawn up behind a
             friend at t=0 and still keeps at least half that (doctrinal) distance
  MISFACED   within 500 m of a formed enemy, standing (Idle), facing more than 30 deg off both the local enemy
             front's normal (the mean facing, turned about, of the nearest three formed enemy bodies within 600 m
             that are not fighting someone else) and the bearing to its nearest such enemy (a body facing a flank
             threat passes); squares excluded, and a support standing within 300 m behind a friend on its
             command's front (snapshot 'cf') passes, as in realism_audit face3
FAR also needs the body to stand more than 250 m further back than its side's nearest body to a formed enemy (a
whole line at its post while the enemy has drawn off is not far from its own front). A FAR body standing within
100 m of where it was drawn up, its command never ordered beyond a hold, or standing on the station its command's
move order sent it to, is counted apart as 'post' (where the sources' layout or plan put it); one whose
command has scripted orders still to come as 'script' (a reserve waiting for its sourced order).
A FAR body standing Idle under a Hold or Attack order once the enemy army has broken (the engine's army_broken
event for the other side, in the same snapshot file) is counted apart as 'won': victors standing on their ground
after the enemy army's rout is historical, not a formation fault (coordinator decision, lattice session 12).
A FAR or CLUTTERED body that is Moving (marching up, or following a friend on its road) is counted apart as
'info', not as a fault: the complaint is about bodies that stand there.
Each flag records why the body is there: its act, mode, sup_hold, the command's standing order and its goal state.
A flag inside a sourced exception (EXC below, each with its source) is counted as legitimate, not a fault.

Army level, per side, at t=0 and through the fight (the user's "two long fronts facing off mostly parallel"):
  front share    formed men in the front line (no formed friend ahead of them across their frontage along the
                 army's axis, from its formed centroid to the enemy's); second = behind a front body at its t=0
                 distance (0.5-1.5x); queued = behind a friend closer than that; far_behind = behind a friend at
                 more than 1.5x (or > 400 m with no t=0 line)
  parallel       front against front: for each front body with an enemy front body within 600 m across, the
                 axial difference between its side's local front facing and the enemy's local front facing turned
                 about (local = front bodies within 250 m laterally, men-weighted axial mean); men-weighted mean
                 and the share within 30 deg
  holes          lateral gaps in the front line wider than twice the median t=0 interval of that side plus 30 m,
                 as a share of the front's lateral span
  setback        front-line men standing more than max(2 depths, 50 m) behind the median of their neighbours
                 within 300 m laterally (a body back from its own line)
Usage: formation_audit.py DIR [--battles=a,b] [--seeds=1,2,3,4] [--json=OUT] [--examples=N] [--t0]
"""
import json, math, sys, os, glob, collections

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from realism_audit import gap

FLEE = {'Routing', 'Broken', 'Surrendered', 'Gone'}
NOTFORMED = {'skirmish', 'cav_loose', 'open_order', 'battery', 'limbered'}
SCEN = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'scenarios')

# Sourced exceptions (battle -> [(command id prefix, kinds, source)]). kinds: far (may stand off the fight: a
# reserve, camp guard or wing ordered elsewhere), queued (deep column of its own command by design), oblique (may
# face off the enemy front / stand set back: refused wing, crescent, wheel, flank attack).
EXC = {
    'leuctra': [('theban_column', {'queued'}, 'Theban column 50 deep: Xen. Hell. 6.4.12 (conduct/leuctra.md)'),
                ('sacred_band', {'queued'}, 'with the column: Plut. Pel. 23.1-4 (conduct/leuctra.md)'),
                ('boeotian_right', {'oblique', 'far'}, 'refused wing told "to avoid battle and withdraw gradually": Diod. 15.55.2 (conduct/leuctra.md)'),
                ('lac_', {'oblique'}, 'Spartans "in crescent formation" on both wings: Diod. 15.55.3 (conduct/leuctra.md)')],
    'cannae': [('car_lib', {'oblique', 'queued'}, 'Libyans held deep on the wings, then wheel inward on the Roman flanks: Polyb. 3.113.7, 3.115 (conduct/cannae.md)'),
               ('car_gaul', {'oblique', 'queued'}, 'Gallic/Iberian crescent, convex then concave: Polyb. 3.113-115 (conduct/cannae.md); the rear bodies are the rear ranks of the same deep files (scenario layout)'),
               ('car_iber', {'oblique', 'queued'}, 'crescent: Polyb. 3.113-115 (conduct/cannae.md); rear bodies = rear ranks of the same files'),
               ('rom_inf', {'queued'}, 'maniples closer together and files many times deeper than their front: Polyb. 3.113.3 (conduct/cannae.md)')],
    'gaugamela': [('mac_', {'oblique'}, "Alexander's oblique advance to the right; the Persians ride parallel: Arr. 3.13 (conduct/gaugamela.md)"),
                  ('per_left', {'oblique'}, "Persian left rides round the Macedonian right: Arr. 3.13 (conduct/gaugamela.md)"),
                  ('per_bact', {'oblique'}, 'Arr. 3.13'), ('per_scyth', {'oblique'}, 'Arr. 3.13')],
    'zama': [('rom_cav', {'far', 'oblique'}, 'Laelius and Masinissa pursue the horse off the field, then return on the rear: Polyb. 15.12.5-6, 15.14.7-8 (conduct/zama.md)'),
             ('car_cav', {'far', 'oblique'}, 'the Carthaginian horse in headlong flight: Polyb. 15.12.5-6 (conduct/zama.md)'),
             ('car_vets', {'far'}, "Hannibal's third line 'more than a stade' behind and 'remained in their original position': Polyb. 15.11.2, 15.12.7 (conduct/zama.md)")],
    'thermopylae': [('hydarnes', {'queued', 'far'}, 'the Immortals by the Anopaea path at night, a column of route: Hdt. 7.215-218 (conduct/thermopylae.md)'),
                    ('wave', {'queued'}, 'Medes, then the others, sent into the narrows one body after another: Hdt. 7.210-212 (conduct/thermopylae.md)'),
                    ('archers', {'queued'}, 'into the narrows behind the attacking waves: Hdt. 7.210-212')],
    'cynoscephalae': [('mac_left', {'queued', 'oblique'}, 'the Macedonian left still "in marching order and not in line", coming over the ridge in column: Polyb. 18.25.3-6, Livy 33.9.3 (conduct/cynoscephalae.md)')],
    'hydaspes': [('mac_coenus', {'oblique', 'far'}, "Coenus round the enemy right and 'close behind': Arr. 5.16-17 (conduct/hydaspes.md)")],
    'pharsalus': [('cae_fourth', {'oblique'}, "Caesar's fourth line placed obliquely behind his right against the horse: Caes. BC 3.89, 3.93 (conduct/pharsalus.md)"),
                  ('pom_cav', {'oblique'}, "Labienus' horse round Caesar's right: Caes. BC 3.93 (conduct/pharsalus.md)"),
                  ('cae_third', {'far'}, 'the third line held back and committed later: Caes. BC 3.89, 3.94 (conduct/pharsalus.md)'),
                  ('cae_l3', {'far'}, 'third line held back: Caes. BC 3.89'), ('cae_c3', {'far'}, 'third line held back: Caes. BC 3.89'),
                  ('cae_r3', {'far'}, 'third line held back: Caes. BC 3.89')],
}


# Sourced exceptions tested as such (not flagged): (label, side's command prefix A, prefix B or None, metric, what the
# sources say). setback = how far A's formed bodies stand behind B's along the army axis (m, + = A behind);
# angle = A's men-weighted facing off its army's axis (deg); far = share of A's formed men more than 500 m from
# any formed enemy.
XTEST = {
    'leuctra': [('refused right', 'boeotian_right', 'theban_column', 'setback', 'held back, "withdraw gradually" (Diod. 15.55.2): > 0'),
                ('oblique left leads', 'theban_column', 'boeotian_right', 'setback', 'the left leads (Plut. Pel. 23.1): < 0')],
    'cannae': [('crescent convex', 'car_lib', 'car_gaul', 'setback', 'Libyans drawn back at the ends of the crescent (Polyb. 3.113.7-8): > 0 at t0'),
               ('Libyan wheel', 'car_lib', None, 'angle', 'faced to the flank and charged it (Polyb. 3.115.9-10): ~90 in the fight')],
    'zama': [('horse off the field', 'rom_cav', None, 'far', 'pursued off and returned late (Polyb. 15.12.5-6, 15.14.7-8): high'),
             ('third line back', 'car_vets', 'car_mercs', 'setback', '"more than a stade" behind the first (Polyb. 15.11.2): >= 185')],
    'pharsalus': [('fourth line oblique', 'cae_fourth', None, 'angle', 'set obliquely behind the right against the horse (Caes. BC 3.89): > 0'),
                  ('third line back', 'cae_l3', 'cae_l1', 'setback', 'triplex acies, held back (Caes. BC 3.89)')],
    'gaugamela': [('Macedonian oblique', 'mac_right', None, 'angle', 'advance obliquely to the right (Arr. 3.13): > 0 in the approach')],
    'hydaspes': [('Coenus round the flank', 'mac_coenus', None, 'angle', 'round the Indian right, behind them (Arr. 5.16-17)')],
}


# (wheel workstream, formation_audit_report.md 5) Leuctra: the refusal is formed in the advance (Diod. 15.55.2,
# Plut. Pel. 23.1 [V]), so the line is straight at t0. Cannae: the wheel per wing, signed inward (the two wings'
# facings averaged together cancel), and where the Libyans strike the legions.
XTEST['leuctra'][0] = ('refused right', 'boeotian_right', 'theban_column', 'setback', 'formed in the advance, not drawn up: the weak wing told to "avoid battle and withdraw gradually during the enemy\'s attack" (Diod. 15.55.2 [V]), the phalanx "drawn obliquely" as it was led on (Plut. Pel. 23.1 [V]); Xen. Hell. 6.4.12 gives no refusal: t0 ~0, fight > 0')
XTEST['cannae'][1] = ('Libyan wheel', 'car_lib', None, 'inward', 'each wing faced inward, to the flank (Polyb. 3.115.9-10): ~90 in the fight; per wing, signed toward the army\'s centre (the two wings\' facings, averaged together, cancel)')
XTEST['cannae'].append(('Libyans on the Roman flank', 'car_lib', 'rom_inf', 'flankhit', 'charged the flank (Polyb. 3.115.9-11): share of Libyan-legion contacts with the Libyans standing off the struck body\'s front (> 45 deg): high in the fight'))


def xtest_snap(battle, mine_all, en, ax, out, key):
    for lab, a, b, metric, src in XTEST.get(battle, []):
        A = [e for e in mine_all if e['c'].startswith(a)]
        if not A:
            continue
        ux, uy = ax
        mA = sum(e['m'] for e in A)
        if metric == 'setback':
            B = [e for e in mine_all if e['c'].startswith(b)]
            if not B:
                continue
            uA = sum((e['x'] * ux + e['y'] * uy) * e['m'] for e in A) / mA
            uB = sum((e['x'] * ux + e['y'] * uy) * e['m'] for e in B) / sum(e['m'] for e in B)
            val = uB - uA
        elif metric == 'angle':
            val = abs((cmean([e['f'] for e in A], [e['m'] for e in A]) - bearing(ux, uy) + 180) % 360 - 180)
        elif metric == 'inward':
            # per command under the prefix: its men-weighted facing off the army axis, + when turned
            # toward the side's own centre line (a wing facing in), - when turned outward
            cx = sum((e['x'] * -uy + e['y'] * ux) * e['m'] for e in mine_all) / max(sum(e['m'] for e in mine_all), 1)
            tot = 0.0
            for c in sorted({e['c'] for e in A}):
                C = [e for e in A if e['c'] == c]
                mc = sum(e['m'] for e in C)
                vc = sum((e['x'] * -uy + e['y'] * ux) * e['m'] for e in C) / mc
                d = (cmean([e['f'] for e in C], [e['m'] for e in C]) - bearing(ux, uy) + 180) % 360 - 180
                # lateral axis (-uy, ux) is the axis bearing + 90: a wing left of the centre (vc < cx)
                # faces in when turned toward + 90
                tot += (d if vc < cx else -d) * mc
            val = tot / mA
        elif metric == 'flankhit':
            ei = {o['i']: o for o in en if o['c'].startswith(b)}
            n = fl = 0
            for e in A:
                for j, _ in e['k']:
                    o = ei.get(j)
                    if o is None:
                        continue
                    rel = abs((bearing(e['x'] - o['x'], e['y'] - o['y']) - o['f'] + 180) % 360 - 180)
                    n += 1
                    fl += rel > 45
            if not n:
                continue
            val = fl / n
        else:
            val = sum(e['m'] for e in A if min((gap(e, o) for o in en), default=1e9) > 500) / mA
        o = out.setdefault((lab, src, key), [0.0, 0])
        o[0] += val; o[1] += 1


def bearing(dx, dy):
    return math.degrees(math.atan2(dx, -dy))


def adiff(a, b):
    return abs((a - b + 180) % 360 - 180)


def axdiff(a, b):
    """axial (mod 180) difference of two line directions given as facings"""
    d = abs((a - b) % 180)
    return min(d, 180 - d)


def cmean(angles, w, axial=False):
    k = 2 if axial else 1
    sx = sum(wi * math.sin(math.radians(a * k)) for a, wi in zip(angles, w))
    sy = sum(wi * math.cos(math.radians(a * k)) for a, wi in zip(angles, w))
    return math.degrees(math.atan2(sx, sy)) / k


def fwd(f):
    f = math.radians(f)
    return math.sin(f), -math.cos(f)


def ahead_of(e, o):
    """o is ahead of e along e's facing and covers at least half of e's frontage laterally"""
    fx, fy = fwd(e['f'])
    rx, ry = o['x'] - e['x'], o['y'] - e['y']
    along = rx * fx + ry * fy
    lat = abs(-rx * fy + ry * fx)
    # o's half-extent across e's facing
    of = math.radians(o['f'] - e['f'])
    ow = abs(math.cos(of)) * o['w'] / 2 + abs(math.sin(of)) * o['d'] / 2
    return along > 0.5 * (e['d'] + o['d']) * 0.5 and lat < ow + e['w'] / 2 - 0.5 * e['w'] / 2


def formed(e):
    return e['st'] not in FLEE and e['fm'] not in NOTFORMED


def engaged(e):
    return bool(e['k']) or e['a'] in ('Melee', 'Lull', 'Charging', 'Pursuing')


def exc_for(battle, cmd):
    out = set(); src = []
    for pre, kinds, s in EXC.get(battle, []):
        if cmd.startswith(pre):
            out |= kinds; src.append(s)
    return out, src


def why(e, cmds):
    c = cmds.get(e['c'], {}) if cmds else {}
    gd = math.hypot(e['x'] - e.get('gx', e['x']), e['y'] - e.get('gy', e['y']))
    if e.get('rp'):
        r = 'passage_' + e['rp']
    elif e.get('sh'):
        r = 'sup_hold'
    elif e['a'] == 'Moving':
        r = 'moving'
    elif e['st'] == 'Rallying':
        r = 'rallying'
    elif e['a'] == 'Idle' and gd < 15:
        r = 'idle_at_goal'
    elif e['a'] == 'Idle':
        r = 'idle_short_of_goal'
    else:
        r = e['a'].lower()
    pend = 'pend' if c.get('pe') else 'nopend'
    return f"{r}|md={e.get('md')}|cmd={c.get('k')}|{pend}"


def side_frame(mine, en):
    mx = sum(e['x'] * e['m'] for e in mine) / max(sum(e['m'] for e in mine), 1)
    my = sum(e['y'] * e['m'] for e in mine) / max(sum(e['m'] for e in mine), 1)
    ex = sum(e['x'] * e['m'] for e in en) / max(sum(e['m'] for e in en), 1)
    ey = sum(e['y'] * e['m'] for e in en) / max(sum(e['m'] for e in en), 1)
    L = math.hypot(ex - mx, ey - my) or 1
    ux, uy = (ex - mx) / L, (ey - my) / L
    return ux, uy


def proj(e, ux, uy):
    u = e['x'] * ux + e['y'] * uy
    v = -e['x'] * uy + e['y'] * ux
    ax = bearing(ux, uy)
    of = math.radians(e['f'] - ax)
    hw = abs(math.cos(of)) * e['w'] / 2 + abs(math.sin(of)) * e['d'] / 2   # lateral half-extent
    hd = abs(math.sin(of)) * e['w'] / 2 + abs(math.cos(of)) * e['d'] / 2   # along-axis half-extent
    return u, v, hw, hd


def army_lines(mine, en, t0role):
    """classify each formed body of `mine` as front / second / queued / far_behind along the army axis"""
    ux, uy = side_frame(mine, en)
    P = {e['i']: proj(e, ux, uy) for e in mine}
    cls = {}; ahead = {}
    for e in mine:
        u, v, hw, hd = P[e['i']]
        best = None
        for o in mine:
            if o is e:
                continue
            uo, vo, hwo, hdo = P[o['i']]
            if uo - hdo > u + hd * 0.2 - 1e-6 and abs(vo - v) < (hw + hwo) * 0.75:
                g = (uo - hdo) - (u + hd)
                if best is None or g < best[0]:
                    best = (g, o)
        if best is None:
            cls[e['i']] = 'front'
        else:
            g, o = best; ahead[e['i']] = (g, o)
            g0 = t0role.get(e['n'])
            if g0 is not None and 0.5 * g0 <= g <= 1.5 * g0 + 20:
                cls[e['i']] = 'second'
            elif g0 is not None and g > 1.5 * g0 + 20:
                cls[e['i']] = 'far_behind'
            elif g0 is None and g > 400:
                cls[e['i']] = 'far_behind'
            else:
                cls[e['i']] = 'queued'
    return cls, ahead, P, (ux, uy)


def front_measures(mine, en, cls, P, efront, Pe, iv0, reach=600):
    fr = [e for e in mine if cls[e['i']] == 'front']
    out = {'par_w': 0.0, 'par_sum': 0.0, 'par_ok': 0.0, 'holes': 0.0, 'span': 0.0, 'setback': 0.0, 'front_men': 0.0,
           'examples': []}
    if not fr:
        return out
    fr.sort(key=lambda e: P[e['i']][1])
    for e in fr:
        out['front_men'] += e['m']
    # parallelism (facing-based, axial)
    for e in fr:
        u, v, hw, hd = P[e['i']]
        loc = [o for o in fr if abs(P[o['i']][1] - v) <= 250]
        mf = cmean([o['f'] for o in loc], [o['m'] for o in loc], axial=True)
        opp = [o for o in efront if abs(Pe[o['i']][1] - v) <= 250 and abs(Pe[o['i']][0] - u) < reach]
        if not opp:
            continue
        ef = cmean([o['f'] + 180 for o in opp], [o['m'] for o in opp], axial=True)
        d = axdiff(mf, ef)
        out['par_w'] += e['m']; out['par_sum'] += d * e['m']; out['par_ok'] += e['m'] * (d <= 30)
        if d > 30:
            out['examples'].append(('nonparallel', e['n'], round(d), round(e['x']), round(e['y'])))
    # holes along the front
    span0 = P[fr[0]['i']][1] - P[fr[0]['i']][2]; span1 = P[fr[-1]['i']][1] + P[fr[-1]['i']][2]
    out['span'] = max(span1 - span0, 0)
    allow = 2 * iv0 + 30
    for a, b in zip(fr, fr[1:]):
        ga = (P[b['i']][1] - P[b['i']][2]) - (P[a['i']][1] + P[a['i']][2])
        if ga > allow:
            out['holes'] += ga
            out['examples'].append(('hole', f"{a['n']}|{b['n']}", round(ga), round(a['x']), round(a['y'])))
    # set back from its own line
    for e in fr:
        u, v, hw, hd = P[e['i']]
        nb = sorted(P[o['i']][0] for o in fr if o is not e and abs(P[o['i']][1] - v) <= 300)
        if len(nb) < 2:
            continue
        med = nb[len(nb) // 2]
        if med - u > max(4 * hd, 50):
            out['setback'] += e['m']
            out['examples'].append(('setback', e['n'], round(med - u), round(e['x']), round(e['y'])))
    return out


def audit(path, battle):
    snaps = []
    evs = []   # army_broken events, and events naming a body (to map the event's side index to the snapshot's side id)
    op = __import__('gzip').open if path.endswith('.gz') else open
    for L in op(path, 'rt'):
        if L.startswith('{"clock"') or '"snap"' in L[:60] or '"type":"snap"' in L:
            r = json.loads(L)
            if r.get('type') == 'snap':
                snaps.append(r)
            elif r.get('type') == 'event' and (r.get('kind') == 'army_broken' or r.get('el', -1) >= 0):
                evs.append(r)
    if not snaps:
        return None
    dt_min = (snaps[1]['t'] - snaps[0]['t']) / 60 if len(snaps) > 1 else 2
    # fighting window
    ct = [r['t'] for r in snaps if any(e['k'] for e in r['els'] if formed(e))]
    if not ct:
        return None
    ta, tb = min(ct), max(ct)
    s0 = snaps[0]
    # (won) the time each side's army broke (engine army_broken event), keyed by snapshot side id
    i2s = {e['i']: e['s'] for e in s0['els']}
    k2s = {}
    for v in evs:
        if v.get('el', -1) in i2s:
            k2s.setdefault(v['side'], i2s[v['el']])
    broke = {}
    for v in evs:
        if v.get('kind') == 'army_broken' and v['side'] in k2s:
            broke[k2s[v['side']]] = min(broke.get(k2s[v['side']], 1e18), v['t'])
    sides = sorted({e['s'] for e in s0['els']})
    # t=0 roles: gap behind the friend ahead along the army axis
    t0role = {}; iv0 = {}
    r0 = {}
    for s in sides:
        mine = [e for e in s0['els'] if e['s'] == s and formed(e)]
        en = [e for e in s0['els'] if e['s'] != s and formed(e)]
        if not mine or not en:
            continue
        cls, ahead, P, ax = army_lines(mine, en, {})
        for i, (g, o) in ahead.items():
            n = next(e['n'] for e in mine if e['i'] == i)
            t0role[n] = max(g, 0)
        fr = sorted([e for e in mine if cls[e['i']] == 'front'], key=lambda e: P[e['i']][1])
        ivs = sorted((P[b['i']][1] - P[b['i']][2]) - (P[a['i']][1] + P[a['i']][2]) for a, b in zip(fr, fr[1:]))
        iv0[s] = max(ivs[len(ivs) // 2], 0) if ivs else 10
    body = collections.defaultdict(float)   # (flag, legit/fault, reason) -> men-min
    xt = {}
    total = 0.0
    examples = collections.defaultdict(list)
    army = {s: collections.defaultdict(float) for s in sides}
    army0 = {}
    for r in snaps:
        inw = ta <= r['t'] <= tb
        is0 = r is s0
        if not (inw or is0):
            continue
        E = r['els']; cmds = r.get('cmds', {})
        F = [e for e in E if formed(e)]
        for s in sides:
            mine = [e for e in F if e['s'] == s]
            en = [e for e in F if e['s'] != s]
            if not mine or not en:
                continue
            cls, ahead, P, ax = army_lines(mine, en, t0role)
            ecls, eahead, Pe0, eax = army_lines(en, mine, t0role)
            if is0:   # at t=0 every body drawn up behind a friend is in its sourced line
                cls = {k: ('second' if v != 'front' else v) for k, v in cls.items()}
            # enemy front in my frame
            efront = [o for o in en if ecls[o['i']] == 'front']
            Pe = {o['i']: proj(o, *ax) for o in en}
            fm = front_measures(mine, en, cls, P, efront, Pe, iv0.get(s, 10), 5000 if is0 else 600)
            xtest_snap(battle, mine, en, ax, xt, 't0' if is0 else 'fight')
            A = army0.setdefault(s, collections.defaultdict(float)) if is0 else army[s]
            w = 1.0 if is0 else dt_min
            menS = sum(e['m'] for e in mine)
            A['men'] += menS * w
            for e in mine:
                A['line_' + cls[e['i']]] += e['m'] * w
            for k in ('par_w', 'par_sum', 'par_ok', 'holes', 'span', 'setback', 'front_men'):
                A[k] += fm[k] * w
            if not is0:
                for ex in fm['examples'][:3]:
                    examples['army_' + ex[0]].append((battle, r['clock'], s) + ex[1:])
            if not inw:
                continue
            # per body flags
            eng = [e for e in mine if engaged(e)]
            side_near = min((min((gap(e, o) for o in en if abs(o['x'] - e['x']) < 3000 and abs(o['y'] - e['y']) < 3000), default=1e9) for e in mine), default=1e9)
            # the fighting line: bodies within 250 m of a formed enemy (or engaged), and every friend joined to
            # them by intervals of under 60 m (a body holding its place in a line that is fighting elsewhere
            # along its length is in the front, not far from it)
            chain = {e['i'] for e in mine if engaged(e) or min((gap(e, o) for o in en), default=1e9) < 250}
            todo = [e for e in mine if e['i'] in chain]
            while todo:
                a = todo.pop()
                for o in mine:
                    if o['i'] not in chain and abs(o['x'] - a['x']) < 400 and abs(o['y'] - a['y']) < 400 and gap(a, o) < 60:
                        chain.add(o['i']); todo.append(o)
            for e in mine:
                if engaged(e) or e['a'] == 'Firing':
                    continue
                total += e['m'] * dt_min
                ex, src = exc_for(battle, e['c'])
                ge = min((gap(e, o) for o in en), default=1e9)
                gE = min((gap(e, o) for o in eng), default=1e9)
                flags = []
                allow = 250 + (t0role.get(e['n'], -1e9) + e['d'] if e['n'] in t0role else 0)
                # (and it stands more than 250 m further back than its side's nearest body to a formed enemy: a
                # whole line standing at its post while the enemy has drawn off is not far from its own front)
                if e['i'] not in chain and min(ge, gE) > allow and ge - side_near > 250:
                    flags.append(('FAR', 'far' in ex))
                fa = [(gap(e, o), o) for o in mine if o is not e and ahead_of(e, o)]
                if fa:
                    g, o = min(fa, key=lambda x: x[0])
                    g0 = t0role.get(e['n'])
                    if g < 2 * e['d'] + 5 and not e.get('rp') and not (g0 is not None and g >= 0.5 * g0):
                        same = o['c'] == e['c']
                        flags.append(('CLUTTERED', 'queued' in ex))
                # a support standing behind a friend of its side, on its command's front, faces as its line does
                behind = fa and min(x[0] for x in fa) < 300 and e.get('cf') is not None and adiff(e['f'], e['cf']) <= 30
                if ge < 500 and e['a'] == 'Idle' and e['fm'] != 'square' and not behind:
                    free = [o for o in en if o['a'] not in ('Melee', 'Lull') and not o['k']] or en
                    near = sorted(((gap(e, o), o) for o in free if gap(e, o) < 600), key=lambda x: x[0])[:3]
                    if near:
                        nf = cmean([o['f'] + 180 for _, o in near], [o['m'] for _, o in near], axial=False)
                        nb = near[0][1]
                        b = bearing(nb['x'] - e['x'], nb['y'] - e['y'])
                        off = min(adiff(e['f'], nf), adiff(e['f'], b))
                        if off > 30:
                            flags.append(('MISFACED', 'oblique' in ex))
                for fl, legit in flags:
                    rs = why(e, cmds)
                    # a body whose command still has scripted orders to come stands where the sources' plan
                    # put it until then (a reserve waiting for its order): counted apart, as 'script'
                    lg = 'legit' if legit else ('script' if fl == 'FAR' and rs.endswith('|pend') and rs.startswith('idle') else 'fault')
                    # standing where the scenario drew it up (within 100 m), its command never given an order
                    # beyond its first hold: the sources' layout with no order to move it ('post'); whether the
                    # sources leave it idle all day is for the report to say
                    if lg == 'fault' and fl == 'FAR' and rs.startswith('idle') and (cmds.get(e['c'], {}).get('k') in (None, 'Hold')) \
                            and math.hypot(e['x'] - e.get('dx', 1e9), e['y'] - e.get('dy', 1e9)) < 100:
                        lg = 'post'
                    # ...or on the station a move order sent it to, with nothing more for it in the plan
                    if lg == 'fault' and fl == 'FAR' and rs.startswith('idle_at_goal') and cmds.get(e['c'], {}).get('k') == 'Move':
                        lg = 'post'
                    # ...or standing under a hold or attack order once the enemy army has broken: the victors on
                    # their ground after the rout ('won') is historical, not a formation fault
                    if lg == 'fault' and fl == 'FAR' and e['a'] == 'Idle' and cmds.get(e['c'], {}).get('k') in ('Hold', 'Attack') \
                            and any(sd != e['s'] and tb_ <= r['t'] for sd, tb_ in broke.items()):
                        lg = 'won'
                    # on the march: a body following a friend on its road, or marching up from afar, is
                    # counted apart ('info'): the complaint is about bodies that stand there
                    if lg == 'fault' and fl in ('FAR', 'CLUTTERED') and rs.startswith('moving'):
                        lg = 'info'
                    key = (fl, lg, rs)
                    body[key] += e['m'] * dt_min
                    if lg == 'fault':
                        examples[(fl, rs)].append((battle, r['clock'], e['n'], e['c'], round(e['x']), round(e['y']), round(ge), e['m'] * dt_min, os.path.basename(path)))
    return {'battle': battle, 'total': total, 'body': body, 'examples': examples, 'army': army, 'army0': army0,
            'window': (ta, tb), 'xt': {f'{k[0]}|{k[1]}|{k[2]}': v[0] / max(v[1], 1) for k, v in xt.items()}}


def summarize_army(A):
    m = max(A.get('men', 0), 1)
    return {'front': A.get('line_front', 0) / m, 'second': A.get('line_second', 0) / m,
            'queued': A.get('line_queued', 0) / m, 'far_behind': A.get('line_far_behind', 0) / m,
            'par_deg': A.get('par_sum', 0) / max(A.get('par_w', 0), 1), 'par_ok': A.get('par_ok', 0) / max(A.get('par_w', 0), 1),
            'par_cov': A.get('par_w', 0) / max(A.get('front_men', 0), 1),
            'holes': A.get('holes', 0) / max(A.get('span', 0), 1), 'setback': A.get('setback', 0) / max(A.get('front_men', 0), 1)}


def main():
    opt = {a.split('=')[0][2:]: (a.split('=', 1)[1] if '=' in a else '1') for a in sys.argv[1:] if a.startswith('--')}
    D = next(a for a in sys.argv[1:] if not a.startswith('--'))
    files = sorted(glob.glob(os.path.join(D, '*_*.jsonl')) + glob.glob(os.path.join(D, '*_*.jsonl.gz')))
    bat = set(opt['battles'].split(',')) if 'battles' in opt else None
    seeds = set(opt.get('seeds', '1,2,3,4').split(','))
    agg = collections.defaultdict(float); ex = collections.defaultdict(list); tot = 0.0
    per = collections.defaultdict(lambda: collections.defaultdict(float)); pertot = collections.defaultdict(float)
    armies = {}
    xts = {}
    perc = collections.defaultdict(lambda: collections.defaultdict(float))
    jobs = []
    for f in files:
        b, s = os.path.basename(f).split('.jsonl')[0].rsplit('_', 1)
        if (bat and b not in bat) or s not in seeds:
            continue
        jobs.append((f, b))
    import multiprocessing
    with multiprocessing.Pool(int(opt.get('procs', 3))) as pool:
        RS = pool.starmap(audit, jobs)
    for (f, b), R in zip(jobs, RS):
        if not R:
            continue
        tot += R['total']; pertot[b] += R['total']
        for k, v in R['body'].items():
            agg[k] += v; per[b][k[:2]] += v; perc[b][(k[0], k[2])] += v if k[1] == 'fault' else 0
        for k, v in R['examples'].items():
            ex[k] += v
        for k, v in R['xt'].items():
            xts.setdefault((b, k), []).append(v)
        for sd, A in R['army'].items():
            armies.setdefault((b, sd), []).append((summarize_army(A), summarize_army(R['army0'].get(sd, {}))))
    # fault classes by men-min
    cl = collections.defaultdict(float)
    for (fl, lg, rs), v in agg.items():
        cl[(fl, lg, rs)] += v
    print(f'audited men-min (not engaged, formed): {tot:.0f}')
    print('fault share by flag: ' + ', '.join(f"{fl} {sum(v for (f2, lg, _), v in agg.items() if f2 == fl and lg == 'fault') / max(tot, 1):.3f}"
                                             for fl in ('FAR', 'CLUTTERED', 'MISFACED')))
    print('script share by flag: ' + ', '.join(f"{fl} {sum(v for (f2, lg, _), v in agg.items() if f2 == fl and lg == 'script') / max(tot, 1):.3f}"
                                             for fl in ('FAR', 'CLUTTERED', 'MISFACED')))
    print('info (on the march) share: ' + ', '.join(f"{fl} {sum(v for (f2, lg, _), v in agg.items() if f2 == fl and lg == 'info') / max(tot, 1):.3f}"
                                             for fl in ('FAR', 'CLUTTERED')))
    print('post (drawn-up place or move station, no further order) share: FAR ' + f"{sum(v for (f2, lg, _), v in agg.items() if f2 == 'FAR' and lg == 'post') / max(tot, 1):.3f}")
    print('won (Idle under hold/attack after the enemy army broke) share: FAR ' + f"{sum(v for (f2, lg, _), v in agg.items() if f2 == 'FAR' and lg == 'won') / max(tot, 1):.3f}")
    print('legit share by flag: ' + ', '.join(f"{fl} {sum(v for (f2, lg, _), v in agg.items() if f2 == fl and lg == 'legit') / max(tot, 1):.3f}"
                                             for fl in ('FAR', 'CLUTTERED', 'MISFACED')))
    print('\n# ranked classes (men-min, share of audited)')
    for (fl, lg, rs), v in sorted(cl.items(), key=lambda x: -x[1])[:int(opt.get('top', 25))]:
        print(f'{fl:9s} {lg:5s} {rs:48s} {v:10.0f} {v / tot:.3f}')
    print('\n# per battle fault share (FAR, CLUTTERED, MISFACED)')
    for b in sorted(per):
        print(f"{b:14s} " + ' '.join(f"{per[b][(fl, 'fault')] / max(pertot[b], 1):.3f}" for fl in ('FAR', 'CLUTTERED', 'MISFACED')))
    print('\n# per battle top fault classes')
    for b in sorted(perc):
        top = sorted(perc[b].items(), key=lambda x: -x[1])[:3]
        print(f"{b:14s} " + '; '.join(f"{fl} {rs} {v / max(pertot[b], 1):.3f}" for (fl, rs), v in top))
    print('\n# army fronts (t=0 | fight): front/second/queued/far_behind share, parallel deg & ok-share & coverage, holes, setback')
    for (b, sd), L in sorted(armies.items()):
        n = len(L)
        av = {k: sum(x[0][k] for x in L) / n for k in L[0][0]}
        a0 = {k: sum(x[1][k] for x in L) / n for k in L[0][1]}
        f = lambda a: f"fr {a['front']:.2f} 2nd {a['second']:.2f} q {a['queued']:.2f} fb {a['far_behind']:.2f} par {a['par_deg']:4.1f} ok {a['par_ok']:.2f} cov {a['par_cov']:.2f} holes {a['holes']:.2f} sb {a['setback']:.2f}"
        print(f'{b:13s} {sd:4s} t0: {f(a0)}\n{"":18s} fight: {f(av)}')
    print('\n# sourced exceptions tested (battle, test | source and expectation | t0/fight: mean over seeds)')
    for (b, k), v in sorted(xts.items()):
        if abs(sum(v) / len(v)) < 2:   # shares: two decimals
            print(f'{b:10s} {k}: {sum(v) / len(v):.2f}')
            continue
        print(f'{b:10s} {k}: {sum(v) / len(v):.1f}')
    N = int(opt.get('examples', 3))
    if N:
        print('\n# examples (battle, clock, body, cmd, x, y, gap to enemy)')
        for k, v in sorted(ex.items(), key=lambda x: -len(x[1]))[:30]:
            print(k, [x[:7] for x in v[:N]])
    if 'dump' in opt:
        with open(opt['dump'], 'w') as fo:
            for k, v in ex.items():
                if isinstance(k, tuple):
                    for x in v:
                        fo.write(json.dumps([k[0], k[1]] + list(x)) + '\n')
    if 'json' in opt:
        json.dump({'total': tot, 'classes': [[*k, v] for k, v in cl.items()],
                   'per': {b: {f'{a}_{c}': v for (a, c), v in d.items()} for b, d in per.items()}, 'pertot': pertot,
                   'armies': {f'{b}|{sd}': L for (b, sd), L in armies.items()}}, open(opt['json'], 'w'))


if __name__ == '__main__':
    main()
