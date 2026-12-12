#!/usr/bin/env python3
"""Fidelity breakdown report: eval JSON -> markdown.

Input: any mix of
  - `battlesim eval A.json B.json ... --runs N --json > F.json` documents ({"battles": [...]});
  - text eval output containing `EVAL_JSON {...}` lines (BSIM_EVAL_JSON=1, as the pod's jobs keep);
  - directories of such files (e.g. a pod suite's per-scenario outputs, podfull).
Chunks for the same battle must use disjoint seeds and matching scoring and measurements.
Means use runs or observed counts. Older JSON without observation counts uses run weighting
over the chunks reporting each component. Chunk medians cannot recover a pooled median.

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
ASPECT_FIELDS = ('weight', 'weight_set', 'evidence', 'n')
CHECK_FIELDS = ('aspect', 'grade', 'weight', 'weight_points', 'commands', 'desc', 'test')


def read_any(path):
    out = []
    if os.path.isdir(path):
        for f in sorted(os.listdir(path)):
            out += read_any(os.path.join(path, f))
        return out
    try:
        with open(path, encoding='utf-8', errors='replace') as f:
            txt = f.read()
    except OSError:
        return out
    s = txt.strip()
    if s.startswith('{'):
        try:
            d = json.loads(s)
            if 'battles' not in d:
                return [d] if 'scenario' in d else []
            for b in d['battles']:
                for field in ('runs', 'seed0', 'scoring_version'):
                    if field in d and b.setdefault(field, d[field]) != d[field]:
                        raise ValueError(f"{b['scenario']}: conflicting {field} in eval document")
            return d['battles']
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


def weighted(pairs):
    """Average only observed values. A missing measurement is distinct from zero."""
    num = den = 0
    for value, count in pairs:
        if value is not None and count:
            num += value * count
            den += count
    return num / den if den else None


def group_rows(parts, field, key, metadata=()):
    groups = collections.defaultdict(list)
    expected = None
    for b, runs in parts:
        seen = set()
        for row in b.get(field, []):
            name = row[key]
            if name in seen:
                raise ValueError(f"{b['scenario']}: duplicate {field} entry {name}")
            seen.add(name)
            group = groups[name]
            if group:
                for col in metadata:
                    if group[0][0].get(col) != row.get(col):
                        raise ValueError(f"{b['scenario']}: different {col} for {field} entry {name}")
            group.append((row, runs))
        # Unscored commands with physical observations can differ by chunk.
        if field != 'commands' and expected is not None and seen != expected:
            raise ValueError(f"{b['scenario']}: different {field} in eval chunks")
        expected = seen
    return groups


def components(parts, key):
    """CLI z counts are totals, distinct from rates such as contact_n."""
    counts = key + '_n'
    keys = sorted({k for r, _ in parts for field in (key, counts) for k in r.get(field, {}) if k != 'n'})
    values, totals = {}, {}
    for k in keys:
        pairs = [(r.get(key, {}).get(k), r.get(counts, {}).get(k, n)) for r, n in parts]
        value = weighted(pairs)
        if value is not None:
            values[k] = value
        if all(counts in r for r, _ in parts):
            totals[k] = sum(n for v, n in pairs if v is not None)
    return {key: values, **({counts: totals} if totals else {})}


def merge_checkpoint(parts):
    first = parts[0][0]
    cp = {k: first[k] for k in ('id', *CHECK_FIELDS) if k in first}
    for key in ('pass', 'closeness', 'points_lost'):
        if key in first:
            cp[key] = weighted((r[key], n) for r, n in parts)
    # Population variance includes the differences between chunk means.
    if all('closeness_sd' in r or n == 1 for r, n in parts):
        cp['closeness_sd'] = weighted((r.get('closeness_sd', 0)**2 + (r['closeness'] - cp['closeness'])**2, n)
                                      for r, n in parts)**0.5
    cp.update(components(parts, 'z'))
    distances = [r.get('position_error_m') for r, _ in parts]
    if all(distances):
        worst = max((d for d in distances if d['observed']), key=lambda d: d['max'], default={})
        cp['position_error_m'] = dict(observed=sum(d['observed'] for d in distances),
                                      missing=sum(d['missing'] for d in distances),
                                      mean=weighted((d['mean'], d['observed']) for d in distances),
                                      max=worst.get('max'), worst_seed=worst.get('worst_seed'))
    if all(n == 1 and 'median' in r and 'measured' in r for r, n in parts):
        middle = len(parts) // 2
        cp['median'] = sorted(r['median'] for r, _ in parts)[middle]
        cp['measured'] = sorted(parts, key=lambda p: p[0]['closeness'])[middle][0]['measured']
    return cp


def merge_command(name, parts, runs):
    # A command absent from a chunk has no losses or hard violations in it.
    row = dict(command=name, **components(parts, 'disp_z'))
    for key in ('points_lost', 'phys_hard', 'contact_n'):
        row[key] = sum(r.get(key, 0) * n for r, n in parts) / runs
    row['contact_z'] = weighted((r.get('contact_z'), n * r.get('contact_n', 1)) for r, n in parts)
    row['disp_z']['n'] = sum(r.get('disp_z', {}).get('n', 0) * n for r, n in parts) / runs
    row['phys'] = {}
    exposure = 'phys_body_minutes_per_run'
    if all(exposure in r for r, _ in parts):
        row[exposure] = {key: sum(r[exposure].get(key, 0) * n for r, n in parts) / runs
                         for key in ('facing', 'melee_gap')}
    for key in sorted({k for r, _ in parts for k in r.get('phys', {})}):
        if key in ('facing', 'melee_gap'):
            row['phys'][key] = weighted((r['phys'].get(key), n * r.get(exposure, {}).get(key, 1))
                                        for r, n in parts if 'phys' in r)
        else:
            row['phys'][key] = sum(r.get('phys', {}).get(key, 0) * n for r, n in parts) / runs
    return row


def merge_chunks(name, chunks):
    if any(not isinstance(b.get('seed0'), int) or b['seed0'] < 0 for b in chunks):
        raise ValueError(f'{name}: missing or invalid seed0, cannot check for overlapping seeds')
    chunks = sorted(chunks, key=lambda b: b['seed0'])
    parts = [(b, b['runs']) for b in chunks]
    runs = sum(n for _, n in parts)
    first = chunks[0]
    result = dict(scenario=name, name=first.get('name', name), runs=runs, chunks=len(parts))
    if 'scoring_version' in first:
        result['scoring_version'] = first['scoring_version']
    for (b, n), (other, _) in zip(parts, parts[1:]):
        if b['seed0'] + n > other['seed0']:
            raise ValueError(f"{name}: overlapping seed ranges at seed {other['seed0'] + 1}")
    ranges = []
    for b, n in parts:
        start, stop = b['seed0'], b['seed0'] + n
        if ranges and ranges[-1][1] == start:
            start = ranges.pop()[0]
        ranges.append((start, stop))
    if len(ranges) == 1:
        result['seed0'] = first['seed0']
    else:
        result['seed_ranges'] = ranges
    for key in ('fidelity', 'fidelity_score'):
        if key in first:
            result[key] = weighted((b[key], n) for b, n in parts)
    wins = collections.Counter()
    for b in chunks:
        wins.update(b.get('winners', {}))
    result['winners'] = dict(wins)

    aspects = group_rows(parts, 'aspects', 'aspect', ASPECT_FIELDS)
    result['aspects'] = [dict(group[0][0], **{k: weighted((r[k], n) for r, n in group)
                                              for k in ('closeness', 'points_lost')})
                         for group in aspects.values()]
    checks = group_rows(parts, 'checkpoints', 'id', CHECK_FIELDS)
    cps = [merge_checkpoint(group) for group in checks.values()]
    result['checkpoints'] = sorted(cps, key=lambda c: (-c['points_lost'], c['id']))
    if all('closeness_sd' in cp for cp in cps):
        # Legacy eval JSON lacks weight_points. Its grade weights split each aspect's points.
        weights = {a['aspect']: a['weight'] for a in result['aspects']}
        total_weight = sum(weights.values())
        evidence = collections.Counter()
        for cp in cps:
            evidence[cp['aspect']] += cp.get('weight', 1)

        def points(cp):
            if 'weight_points' in cp:
                return cp['weight_points']
            aspect = cp['aspect']
            den = total_weight * evidence[aspect]
            return 100 * weights[aspect] * cp.get('weight', 1) / den if den else 0

        result['constant_share'] = sum(points(cp) for cp in cps if cp['closeness_sd'] < 1e-6)

    commands = group_rows(parts, 'commands', 'command')
    result['commands'] = sorted((merge_command(k, group, runs) for k, group in commands.items()),
                                key=lambda c: (-c['points_lost'], c['command']))
    physical = collections.Counter()
    for b, n in parts:
        for key, value in b.get('physical', b.get('hard_violations', {})).items():
            physical[key] += value * n / runs
    result['physical'] = dict(physical)
    hard = ('overlap', 'xcross', 'enemy_in', 'rout_thru', 'teleport')
    result['hard_violations'] = {key: physical[key] for key in hard if physical[key] > 0}
    return result


def merge(battles):
    """Pool disjoint eval chunks, retaining only statistics the report can reconstruct."""
    by = collections.defaultdict(list)
    for b in battles:
        if not isinstance(b.get('runs'), int) or b['runs'] <= 0:
            raise ValueError(f"{b['scenario']}: expected a positive run count")
        by[b['scenario']].append(b)
    if len({b.get('scoring_version') for rows in by.values() for b in rows}) > 1:
        raise ValueError('cannot mix scoring_version values in one report')
    return {name: rows[0] if len(rows) == 1 else merge_chunks(name, rows) for name, rows in by.items()}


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


def fmt_z(z, counts, runs):
    labels = []
    for k in sorted(z.keys() | counts.keys()):
        value = '%.2f' % abs(z[k]) if k in z else '–'
        coverage = f" ({counts[k]}/{runs})" if k in counts and counts[k] != runs else ''
        labels.append(f'{k} {value}{coverage}')
    return ', '.join(labels)


def measured(c):
    if 'measured' in c:
        return (c['measured'] or '').replace('|', '/')
    d = c.get('position_error_m')
    if d:
        if not d['observed']:
            return 'No positions observed'
        return 'Mean %.1f m, max %.1f m (seed %s), %d missing' % (d['mean'], d['max'], d['worst_seed'], d['missing'])
    return '–'


def battle_section(b, top):
    L = []
    L.append('### %s (%s): fidelity %.1f' % (b.get('name', b['scenario']), b['scenario'], b['fidelity']))
    L.append('')
    cs = b.get('constant_share')
    L.append('%d runs. Excluding contact and physical checks gives %.1f points.' % (b['runs'], old_score(b)))
    if cs is not None and b['runs'] > 1:
        L.append('Checks with constant closeness across these runs carry %.0f%% of the score.' % cs)
    if b.get('winners'):
        L.append('Winner counts are ' + ', '.join('%s %d' % p for p in sorted(b['winners'].items())) + '.')
    if 'fidelity_score' in b:
        L.append('The grade-weighted pass rate is %.1f%%.' % b['fidelity_score'])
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
    if b.get('chunks') and any('measured' not in c for c in b['checkpoints']):
        L.append('Top issues by points lost. Chunk summaries omit the combined median. Position errors use observed runs.')
    else:
        L.append('Top issues by points lost. Measurements come from the run with median closeness.')
    L.append('')
    L.append('| pts | aspect | checkpoint | closeness | pass | z | measured |')
    L.append('|---|---|---|---|---|---|---|')
    for c in b['checkpoints'][:top]:
        passed = '%.1f%%' % (100 * c['pass']) if 'pass' in c else '–'
        z = fmt_z(c.get('z', {}), c.get('z_n', {}), b['runs'])
        L.append('| %.1f | %s | `%s` | %.2f | %s | %s | %s |' % (c['points_lost'], c['aspect'], c['id'], c['closeness'], passed, z, measured(c)[:160]))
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


def position_section(battles):
    """Report distances on observed positions, and missing cases in the denominator."""
    rows = []
    for name, battle in sorted(battles.items()):
        positions = [(c['id'], c['position_error_m']) for c in battle['checkpoints']
                     if c.get('position_error_m') and c['aspect'] != 'setup']
        if not positions:
            continue
        observed = sum(d['observed'] for _, d in positions)
        missing = sum(d['missing'] for _, d in positions)
        if observed:
            mean = weighted((d['mean'], d['observed']) for _, d in positions)
            key, far = max(((key, d) for key, d in positions if d['observed']),
                           key=lambda pair: (pair[1]['max'], pair[0]))
            fields = f"{mean:.1f} | {far['max']:.1f} | `{key}` | {far['worst_seed']}"
        else:
            fields = '– | – | – | –'
        rows.append(f'| {name} | {observed}/{observed + missing} | {missing} | {fields} |')
    if not rows:
        return []
    return ['### Position errors', '',
            'Each command or leader checkpoint contributes once per run. Setup is excluded. '
            'Mean and maximum distance use observed locations only. '
            'Missing locations receive zero position credit. Compare distances with the source uncertainty for that battle.',
            '', '| battle | observed / expected | missing | mean (m) | max (m) | largest error | seed |',
            '|---|---|---|---|---|---|---|', *rows, '']


def suite_section(B, top):
    L = []
    L.append('## Suite')
    L.append('')
    version = next(iter(B.values())).get('scoring_version')
    if version is not None:
        L.append(f'Scoring version `{version}`.')
        L.append('')
    fid = [b['fidelity'] for b in B.values()]
    old = [old_score(b) for b in B.values()]
    L.append('Mean battle fidelity **%.1f** over %d battles (without the contact and physical aspects: %.1f).' % (sum(fid) / len(fid), len(fid), sum(old) / len(old)))
    cs = [b['constant_share'] for b in B.values() if 'constant_share' in b and b['runs'] > 1]
    if cs:
        L.append('')
        L.append('Checks with constant closeness across the sampled seeds carry %.0f%% of the score on average (range %.0f–%.0f%%).' % (sum(cs) / len(cs), min(cs), max(cs)))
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
    L.extend(position_section(B))
    allc = [(c['points_lost'], n, c) for n, b in B.items() for c in b['checkpoints']]
    allc.sort(key=lambda x: -x[0])
    L.append('Worst checkpoints overall (points of their battle\'s fidelity):')
    L.append('')
    L.append('| pts | battle | aspect | checkpoint | measured |')
    L.append('|---|---|---|---|---|')
    for p, n, c in allc[:top]:
        L.append('| %.1f | %s | %s | `%s` | %s |' % (p, n, c['aspect'], c['id'], measured(c)[:140]))
    L.append('')
    return '\n'.join(L)


def compare_section(B, V, label):
    def ranges(row):
        if 'seed_ranges' in row:
            return row['seed_ranges']
        if row.get('seed0') is not None:
            return [(row['seed0'], row['seed0'] + row['runs'])]
        return None

    L = ['## Comparison: %s' % label, '']
    common = sorted(B.keys() & V.keys())
    if not common:
        raise ValueError('no shared battles for comparison')
    L.append('| battle | base | variant | delta | base (old score) | variant (old score) | delta (old) | delta contact | delta physical |')
    L.append('|---|---|---|---|---|---|---|---|---|')
    sd = so = 0.0
    for k in common:
        b, v = B[k], V[k]
        if b.get('scoring_version') != v.get('scoring_version'):
            raise ValueError(f'{k}: scoring_version differs between reports')
        if not ranges(b) or ranges(b) != ranges(v):
            raise ValueError(f'{k}: comparison needs matching seed ranges')
        pair = [(b, b['runs']), (v, v['runs'])]
        group_rows(pair, 'aspects', 'aspect', ASPECT_FIELDS)
        group_rows(pair, 'checkpoints', 'id', CHECK_FIELDS)
        ab = {a['aspect']: a['closeness'] for a in b['aspects']}
        av = {a['aspect']: a['closeness'] for a in v['aspects']}
        d, do = v['fidelity'] - b['fidelity'], old_score(v) - old_score(b)
        sd += d
        so += do
        L.append('| %s | %.1f | %.1f | %+.1f | %.1f | %.1f | %+.1f | %+.1f | %+.1f |' % (k, b['fidelity'], v['fidelity'], d, old_score(b), old_score(v), do, av.get('contact', 0) - ab.get('contact', 0), av.get('physical', 0) - ab.get('physical', 0)))
    L.append('| **sum** | | | **%+.1f** | | | **%+.1f** | | |' % (sd, so))
    L.append('')
    asp = sorted({a['aspect'] for k in common for a in B[k]['aspects']}, key=lambda a: ASPECT_ORDER.index(a) if a in ASPECT_ORDER else 99)
    L.append('| aspect | base mean | variant mean | delta |')
    L.append('|---|---|---|---|')
    for a in asp:
        xb = [x['closeness'] for k in common for x in B[k]['aspects'] if x['aspect'] == a]
        xv = [x['closeness'] for k in common for x in V[k]['aspects'] if x['aspect'] == a]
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
    def load(paths):
        return merge(b for p in paths for b in read_any(p) if not real_only or b['scenario'] in real)

    B = load(ins)
    if not B:
        sys.exit('no eval JSON found (use battlesim eval --json, or BSIM_EVAL_JSON=1)')
    out = ['# %s' % title, '']
    out.append(suite_section(B, top))
    if vs:
        V = load(vs)
        out.append(compare_section(V, B, 'inputs against --vs (delta = inputs - vs)'))
    out.append('## Battles')
    out.append('')
    for k, b in sorted(B.items(), key=lambda kv: kv[1]['fidelity']):
        out.append(battle_section(b, top))
    print('\n'.join(out))


if __name__ == '__main__':
    try:
        main()
    except ValueError as error:
        sys.exit(str(error))
