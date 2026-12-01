#!/usr/bin/env python3
"""Fidelity breakdown report: eval JSON -> markdown.

Input: any mix of
  - `battlesim eval A.json B.json ... --runs N --json > F.json` documents ({"battles": [...]});
  - text eval output containing `EVAL_JSON {...}` lines (BSIM_EVAL_JSON=1, as the pod's jobs keep);
  - directories of such files (e.g. a pod suite's per-scenario outputs, podfull).
Several files for the same battle (different seed ranges) are merged, weighted by their runs.

Usage:
  fidelity_report.py INPUT... [--vs BASE_INPUT...] [--title T] [--top K] [--real-only] > report.md

Per battle: the aspect bars (closeness per aspect, its weight and the points it costs), the
checkpoints that cost the most points with what the run did, the commands that cost the most,
and the physical-invariant violations. Then the suite summary. With --vs, a per-battle and
per-aspect comparison against a second set (e.g. a tuning bundle against the defaults).
"""
import json, os, sys, collections

ASPECT_ORDER = ['disposition', 'contact', 'physical', 'objective', 'event', 'losses', 'leaders', 'position']
NEW_ASPECTS = {'contact', 'physical'}


def read_any(path):
    out = []
    if os.path.isdir(path):
        for f in sorted(os.listdir(path)):
            out += read_any(os.path.join(path, f))
        return out
    try:
        txt = open(path, encoding='utf-8', errors='replace').read()
    except OSError:
        return out
    s = txt.strip()
    if s.startswith('{'):
        try:
            d = json.loads(s)
            return list(d.get('battles', [d]))
        except json.JSONDecodeError:
            pass
    for line in txt.splitlines():
        i = line.find('EVAL_JSON ')
        if i >= 0:
            try:
                out.append(json.loads(line[i + len('EVAL_JSON '):]))
            except json.JSONDecodeError:
                pass
    return out


def merge(battles):
    """Merge per-battle documents (same scenario, different seeds), weighted by runs."""
    by = collections.OrderedDict()
    for b in battles:
        by.setdefault(b['scenario'], []).append(b)
    out = {}
    for k, L in by.items():
        if len(L) == 1:
            out[k] = L[0]
            continue
        w = [max(b.get('runs', 1), 1) for b in L]
        W = float(sum(w))
        m = dict(L[0])
        m['runs'] = int(W)
        m['fidelity'] = sum(b['fidelity'] * x for b, x in zip(L, w)) / W
        asp = {}
        for b, x in zip(L, w):
            for a in b['aspects']:
                e = asp.setdefault(a['aspect'], dict(a, closeness=0.0, points_lost=0.0))
                e['closeness'] += a['closeness'] * x / W
                e['points_lost'] += a['points_lost'] * x / W
        m['aspects'] = list(asp.values())
        cps = {}
        for b, x in zip(L, w):
            for c in b['checkpoints']:
                e = cps.setdefault(c['id'], dict(c, closeness=0.0, points_lost=0.0, pass_=0.0))
                e['closeness'] += c['closeness'] * x / W
                e['points_lost'] += c['points_lost'] * x / W
        m['checkpoints'] = sorted(cps.values(), key=lambda c: -c['points_lost'])
        cm = {}
        for b, x in zip(L, w):
            for c in b['commands']:
                e = cm.setdefault(c['command'], dict(c, points_lost=0.0, phys_hard=0.0))
                e['points_lost'] += c['points_lost'] * x / W
                e['phys_hard'] += c.get('phys_hard', 0.0) * x / W
        m['commands'] = sorted(cm.values(), key=lambda c: -c['points_lost'])
        ph = collections.Counter()
        for b, x in zip(L, w):
            for k2, v in b.get('physical', {}).items():
                ph[k2] += v * x / W
        m['physical'] = dict(ph)
        m['hard_violations'] = {k2: v for k2, v in ph.items() if k2 in ('overlap', 'xcross', 'enemy_in', 'rout_thru', 'teleport') and v > 0}
        out[k] = m
    return out


def old_score(b):
    """The fidelity without the contact and physical aspects (the score before they existed)."""
    num = den = 0.0
    for a in b['aspects']:
        if a['aspect'] in NEW_ASPECTS:
            continue
        num += a['weight'] * a['closeness']
        den += a['weight']
    return num / den if den else 0.0


def bar(v, width=20):
    n = max(0.0, min(1.0, v / 100.0)) * width
    full = int(n)
    return '█' * full + ('▌' if n - full >= 0.5 else '') + '·' * (width - full - (1 if n - full >= 0.5 else 0))


def fmt_z(z):
    return ', '.join('%s %.2f' % (k, abs(v)) for k, v in z.items()) if z else ''


def battle_section(b, top):
    L = []
    L.append('### %s (%s): fidelity %.1f' % (b.get('name', b['scenario']), b['scenario'], b['fidelity']))
    L.append('')
    cs = b.get('constant_share')
    L.append('Runs: %s. Score without the contact and physical aspects: %.1f.%s' % (b.get('runs'), old_score(b), '' if cs is None else ' Share of the score from checks that never vary with the seed: %.0f%%.' % cs))
    L.append('')
    L.append('| aspect | closeness | | weight (set) | checks | points lost |')
    L.append('|---|---|---|---|---|---|')
    asp = sorted(b['aspects'], key=lambda a: ASPECT_ORDER.index(a['aspect']) if a['aspect'] in ASPECT_ORDER else 99)
    for a in asp:
        ws = a.get('weight_set', a['weight'])
        L.append('| %s | %.1f | `%s` | %s | %d | %.1f |' % (a['aspect'], a['closeness'], bar(a['closeness']), ('%g' % a['weight']) if abs(ws - a['weight']) < 1e-6 else '%.2g (%g)' % (a['weight'], ws), a.get('n', 0), a['points_lost']))
    L.append('')
    if b.get('hard_violations'):
        L.append('**Physical invariants violated** (mean per run): ' + ', '.join('%s %.1f' % kv for kv in sorted(b['hard_violations'].items())) + '.')
        L.append('')
    L.append('Top issues (points of fidelity lost; "measured" is the median run):')
    L.append('')
    L.append('| pts | aspect | checkpoint | closeness | z | measured |')
    L.append('|---|---|---|---|---|---|')
    for c in b['checkpoints'][:top]:
        m = (c.get('measured') or '').replace('|', '/')
        L.append('| %.1f | %s | `%s` | %.2f | %s | %s |' % (c['points_lost'], c['aspect'], c['id'], c['closeness'], fmt_z(c.get('z', {})), m[:160]))
    L.append('')
    cmds = [c for c in b.get('commands', []) if c['points_lost'] > 0.05 or c.get('phys_hard', 0) > 0]
    if cmds:
        L.append('Commands (mean z over their keyframes; hard = physical-invariant violations per run by their bodies):')
        L.append('')
        L.append('| command | pts | pos | facing | front | depth | contact | hard | facing away |')
        L.append('|---|---|---|---|---|---|---|---|---|')
        f = lambda v: '-' if v is None else '%.2f' % abs(v)
        for c in cmds[:8]:
            d = c.get('disp_z', {})
            fa = c.get('phys', {}).get('facing')
            L.append('| %s | %.1f | %s | %s | %s | %s | %s | %.1f | %s |' % (c['command'], c['points_lost'], f(d.get('pos')), f(d.get('facing')), f(d.get('front')), f(d.get('depth')), f(c.get('contact_z')), c.get('phys_hard', 0), '-' if fa is None else '%.0f%%' % (100 * fa)))
        L.append('')
    return '\n'.join(L)


def suite_section(B, top):
    L = []
    L.append('## Suite')
    L.append('')
    fid = [b['fidelity'] for b in B.values()]
    old = [old_score(b) for b in B.values()]
    L.append('Mean battle fidelity **%.1f** over %d battles (without the contact and physical aspects: %.1f).' % (sum(fid) / len(fid), len(fid), sum(old) / len(old)))
    cs = [b['constant_share'] for b in B.values() if 'constant_share' in b]
    if cs:
        L.append('')
        L.append('Share of the score carried by checks that never vary with the seed: mean %.0f%% (range %.0f-%.0f%%).' % (sum(cs) / len(cs), min(cs), max(cs)))
    L.append('')
    asp = collections.defaultdict(list)
    for b in B.values():
        for a in b['aspects']:
            asp[a['aspect']].append((a['closeness'], a['weight'], a['points_lost']))
    L.append('| aspect | mean closeness | | weight (range over battles) | battles | mean points lost |')
    L.append('|---|---|---|---|---|---|')
    for k in sorted(asp, key=lambda a: ASPECT_ORDER.index(a) if a in ASPECT_ORDER else 99):
        v = asp[k]
        m = sum(x[0] for x in v) / len(v)
        lo, hi = min(x[1] for x in v), max(x[1] for x in v)
        L.append('| %s | %.1f | `%s` | %s | %d | %.1f |' % (k, m, bar(m), ('%.2g' % lo) if lo == hi else '%.2g-%.2g' % (lo, hi), len(v), sum(x[2] for x in v) / len(v)))
    L.append('')
    L.append('| battle | fidelity | old score | ' + ' | '.join(k for k in ASPECT_ORDER if k in asp) + ' | hard violations / run |')
    L.append('|---|---|---|' + '---|' * len([k for k in ASPECT_ORDER if k in asp]) + '---|')
    for name, b in sorted(B.items(), key=lambda kv: -kv[1]['fidelity']):
        a = {x['aspect']: x['closeness'] for x in b['aspects']}
        hv = sum(b.get('hard_violations', {}).values())
        L.append('| %s | %.1f | %.1f | ' % (name, b['fidelity'], old_score(b)) + ' | '.join('%.0f' % a[k] if k in a else '-' for k in ASPECT_ORDER if k in asp) + ' | %.0f |' % hv)
    L.append('')
    allc = [(c['points_lost'], n, c) for n, b in B.items() for c in b['checkpoints']]
    allc.sort(key=lambda x: -x[0])
    L.append('Worst checkpoints overall (points of their battle\'s fidelity):')
    L.append('')
    L.append('| pts | battle | aspect | checkpoint | measured |')
    L.append('|---|---|---|---|---|')
    for p, n, c in allc[:top]:
        L.append('| %.1f | %s | %s | `%s` | %s |' % (p, n, c['aspect'], c['id'], (c.get('measured') or '').replace('|', '/')[:140]))
    L.append('')
    return '\n'.join(L)


def compare_section(B, V, label):
    L = ['## Comparison: %s' % label, '']
    L.append('| battle | base | variant | delta | base (old score) | variant (old score) | delta (old) | delta contact | delta physical |')
    L.append('|---|---|---|---|---|---|---|---|---|')
    sd = so = 0.0
    n = 0
    for k in sorted(set(B) & set(V)):
        b, v = B[k], V[k]
        ab = {a['aspect']: a['closeness'] for a in b['aspects']}
        av = {a['aspect']: a['closeness'] for a in v['aspects']}
        d, do = v['fidelity'] - b['fidelity'], old_score(v) - old_score(b)
        sd += d
        so += do
        n += 1
        L.append('| %s | %.1f | %.1f | %+.1f | %.1f | %.1f | %+.1f | %+.1f | %+.1f |' % (k, b['fidelity'], v['fidelity'], d, old_score(b), old_score(v), do, av.get('contact', 0) - ab.get('contact', 0), av.get('physical', 0) - ab.get('physical', 0)))
    L.append('| **sum** | | | **%+.1f** | | | **%+.1f** | | |' % (sd, so))
    L.append('')
    asp = sorted({a['aspect'] for b in B.values() for a in b['aspects']}, key=lambda a: ASPECT_ORDER.index(a) if a in ASPECT_ORDER else 99)
    L.append('| aspect | base mean | variant mean | delta |')
    L.append('|---|---|---|---|')
    for a in asp:
        xb = [x['closeness'] for b in B.values() for x in b['aspects'] if x['aspect'] == a]
        xv = [x['closeness'] for b in V.values() for x in b['aspects'] if x['aspect'] == a]
        if xb and xv:
            L.append('| %s | %.1f | %.1f | %+.1f |' % (a, sum(xb) / len(xb), sum(xv) / len(xv), sum(xv) / len(xv) - sum(xb) / len(xb)))
    L.append('')
    return '\n'.join(L)


def main():
    args = sys.argv[1:]
    top = 10
    title = 'Fidelity breakdown'
    real_only = '--real-only' in args
    ins, vs, cur = [], [], None
    i = 0
    while i < len(args):
        a = args[i]
        if a == '--top':
            top = int(args[i + 1]); i += 2; continue
        if a == '--title':
            title = args[i + 1]; i += 2; continue
        if a == '--real-only':
            i += 1; continue
        if a == '--vs':
            cur = vs; i += 1; continue
        (vs if cur is vs else ins).append(a)
        i += 1
    import glob
    real = {os.path.splitext(os.path.basename(f))[0] for f in glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'scenarios', '*.json'))}
    B = merge([b for p in ins for b in read_any(p)])
    if real_only:
        B = {k: v for k, v in B.items() if k in real}
    if not B:
        sys.exit('no eval JSON found (use battlesim eval --json, or BSIM_EVAL_JSON=1)')
    out = ['# %s' % title, '']
    out.append(suite_section(B, top))
    if vs:
        V = merge([b for p in vs for b in read_any(p)])
        if real_only:
            V = {k: v for k, v in V.items() if k in real}
        out.append(compare_section(V, B, 'inputs against --vs (delta = inputs - vs)'))
    out.append('## Battles')
    out.append('')
    for k, b in sorted(B.items(), key=lambda kv: kv[1]['fidelity']):
        out.append(battle_section(b, top))
    print('\n'.join(out))


if __name__ == '__main__':
    main()
