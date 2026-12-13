#!/usr/bin/env python3
"""Fidelity breakdown report: eval JSON -> markdown.

Input: any mix of
  - `battlesim eval A.json B.json ... --runs N --json > F.json` documents ({"battles": [...]});
  - text eval output containing `EVAL_JSON {...}` lines (BSIM_EVAL_JSON=1, as the pod's jobs keep);
  - directories of such files (e.g. a pod suite's per-scenario outputs, podfull).
Chunks for the same battle must use disjoint seeds and matching scoring and measurements.
Means use runs or observed counts. Older JSON without observation counts uses run weighting
over the chunks reporting each component. Chunk medians cannot recover a pooled median.
BSIM_EVAL_INV=1 supplies separate every-tick invariant counts for each seed.
Newer CLI builds include within-formation overlap on those rows.
Missing or null counts leave those runs outside the reported coverage.
Historical-v3.6 and v3.7 reports pool the per-seed scores after applying outcome
ceilings. Aspect and checkpoint points describe the uncapped allocation.
In historical-v3.7 the declared winner is recorded only as metadata.

Usage:
  fidelity_report.py INPUT... [--vs BASE_INPUT...] [--allow-partial] [--title T] [--top K] [--target SCORE] [--real-only] > report.md

Comparisons require matching battle sets. --allow-partial compares only the shared
battles and lists the exclusions. All paired battles must still use matching seeds and checks.

Per battle: the aspect bars (closeness per aspect, its weight and the points it costs), the
checkpoints that cost the most points with what the run did, the commands that cost the most,
and the physical-invariant violations. Then the suite summary. With --vs, a per-battle and
per-aspect comparison against a second set (e.g. a tuning bundle against the defaults).
"""
import json, os, sys, collections
from statistics import mean

if __package__:
    from .phase_order import order_section, validate_times
    from .weight_audit import OUTCOME_VERSIONS, WINNER_METADATA_VERSION, audit
    from .witness_sensitivity import witness_sensitivity
else:
    from phase_order import order_section, validate_times
    from weight_audit import OUTCOME_VERSIONS, WINNER_METADATA_VERSION, audit
    from witness_sensitivity import witness_sensitivity

ASPECT_ORDER = ['disposition', 'contact', 'physical', 'objective', 'event', 'losses', 'surrender', 'leaders', 'position']
NEW_ASPECTS = {'contact', 'physical'}
ASPECT_FIELDS = ('weight', 'weight_set', 'evidence', 'n')
CHECK_FIELDS = ('aspect', 'grade', 'weight', 'weight_points', 'commands', 'desc', 'test')
SIDE_MEANS = ('killed_mean', 'captured_mean', 'surrendered_mean')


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
        if all(k in r.get(counts, {}) for r, _ in parts):
            totals[k] = sum(n for _, n in pairs)
        elif key == 'disp_z' and all(counts in r for r, _ in parts):
            # Commands may appear with different sets of observed keyframes.
            totals[k] = sum(n for v, n in pairs if v is not None)
    return {key: values, **({counts: totals} if totals else {})}


def merge_checkpoint(parts):
    first = parts[0][0]
    cp = {k: first[k] for k in ('id', *CHECK_FIELDS) if k in first}
    for key in ('pass', 'closeness', 'points_lost'):
        if key in first:
            cp[key] = weighted((r[key], n) for r, n in parts)
    if all(r.get('event_times_s') is not None for r, _ in parts):
        cp['event_times_s'] = [t for r, _ in parts for t in r['event_times_s']]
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


def validate_invariants(b):
    """Count each checked seed once, even if its violation count is zero."""
    rows = b.get('invariant_violations')
    if rows is None:
        return
    if not isinstance(rows, list) or len(rows) > b['runs']:
        raise ValueError(f"{b['scenario']}: invalid invariant_violations coverage")
    seen = set()
    start = b.get('seed0')
    if start is not None and (type(start) is not int or start < 0):
        raise ValueError(f"{b['scenario']}: invalid seed0 for invariant checks")
    for row in rows:
        seed = row.get('seed') if isinstance(row, dict) else None
        if type(seed) is not int or not 0 < seed < 2**64 or seed in seen or (
                start is not None and not start < seed <= start + b['runs']):
            raise ValueError(f"{b['scenario']}: invalid or duplicate invariant seed {seed}")
        if type(row.get('violations')) is not int or not 0 <= row['violations'] < 2**64:
            raise ValueError(f"{b['scenario']}: invalid invariant count for seed {seed}")
        if 'self_overlap_ticks' in row or 'self_overlap_eligible_ticks' in row:
            hits = row.get('self_overlap_ticks')
            eligible = row.get('self_overlap_eligible_ticks')
            if type(hits) is not int or type(eligible) is not int or not 0 <= hits <= eligible < 2**64:
                raise ValueError(f"{b['scenario']}: invalid internal overlap counts for seed {seed}")
        seen.add(seed)


def has_side_means(battle):
    sides = battle.get('sides')
    return bool(sides) and all(side.get(k) is not None for side in sides for k in SIDE_MEANS)


def outcome_scoring(battle):
    return battle.get('scoring_version') in OUTCOME_VERSIONS


def result_checks(battle):
    """Check kinds isolated in both the target bound and the comparison."""
    if battle.get('scoring_version') == WINNER_METADATA_VERSION:
        return ('army_breaks',)
    return ('winner', 'army_breaks')


def check_outcomes(battle):
    # Audit each chunk before pooling. Opposite errors can cancel in a mean.
    if outcome_scoring(battle):
        try:
            audit(battle)
        except (KeyError, TypeError, ValueError) as exc:
            raise ValueError(f"{battle['scenario']} invalid score data ({exc})") from exc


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
    if 'fidelity_score' in first:
        result['fidelity_score'] = weighted((b['fidelity_score'], n) for b, n in parts)
    if outcome_scoring(first):
        if any(set(b['outcome_checks']) != set(first['outcome_checks']) for b in chunks):
            raise ValueError(f'{name}: different outcome_checks in eval chunks')
        result['outcome_checks'] = first['outcome_checks']
        result['run_scores'] = [row for b in chunks for row in b['run_scores']]
        # The minimum of two means can exceed the mean of the per-seed minima.
        for key in ('weighted_fidelity', 'fidelity'):
            result[key] = mean(row[key] for row in result['run_scores'])
    elif 'fidelity' in first:
        result['fidelity'] = weighted((b['fidelity'], n) for b, n in parts)
    wins = collections.Counter()
    for b in chunks:
        wins.update(b.get('winners', {}))
    result['winners'] = dict(wins)
    if all(has_side_means(b) for b in chunks):
        # Means pool by run count. The side loss median cannot be pooled from chunk medians.
        sides = group_rows(parts, 'sides', 'id')
        result['sides'] = [dict(id=side, **{k: weighted((r[k], n) for r, n in group) for k in SIDE_MEANS})
                           for side, group in sides.items()]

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
    # Retain the individual observations across gaps and unchecked chunks.
    result['invariant_violations'] = [r for b in chunks for r in b.get('invariant_violations') or []] or None
    check_outcomes(result)
    return result


def merge(battles):
    """Pool disjoint eval chunks, retaining only statistics the report can reconstruct."""
    by = collections.defaultdict(list)
    for b in battles:
        if type(b.get('runs')) is not int or b['runs'] <= 0:
            raise ValueError(f"{b['scenario']}: expected a positive run count")
        if 'seed0' in b and (type(b['seed0']) is not int or b['seed0'] < 0 or b['seed0'] + b['runs'] >= 2**64):
            raise ValueError(f"{b['scenario']}: invalid seed0 or run range")
        check_outcomes(b)
        validate_invariants(b)
        for c in b.get('checkpoints', []):
            validate_times(c, b['runs'])
            counts = c.get('z_n', {})
            if not isinstance(counts, dict) or any(type(n) is not int or not 0 <= n <= b['runs'] for n in counts.values()):
                raise ValueError(f"{b['scenario']}: invalid observation counts for {c['id']}")
            d = c.get('position_error_m')
            if d and (any(type(d.get(k)) is not int or d[k] < 0 for k in ('observed', 'missing'))
                      or d['observed'] + d['missing'] != b['runs'] or counts.get('relation', 0) > d['observed']):
                raise ValueError(f"{b['scenario']}: inconsistent position coverage for {c['id']}")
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
        label = 'map (unscored)' if k == 'map' else k
        labels.append(f'{label} {value}{coverage}')
    return ', '.join(labels)


def relational(c):
    return isinstance((c.get('test') or {}).get('relation'), dict)


def measured(c):
    if 'measured' in c:
        return (c['measured'] or '').replace('|', '/')
    d = c.get('position_error_m')
    if d:
        if not d['observed']:
            return 'No positions observed'
        label = 'Unscored map distance, mean' if relational(c) else 'Mean'
        return '%s %.1f m, max %.1f m (seed %s), %d missing' % (label, d['mean'], d['max'], d['worst_seed'], d['missing'])
    return '–'


def overlap_counts(battles):
    return {(b['scenario'], row['seed']): (row['self_overlap_ticks'], row['self_overlap_eligible_ticks'])
            for b in battles for row in b.get('invariant_violations') or [] if 'self_overlap_ticks' in row}


def overlap_rate(counts):
    hits = sum(h for h, _ in counts)
    eligible = sum(e for _, e in counts)
    return f'{hits:,}/{eligible:,} ({hits / eligible:.2%})' if eligible else 'no eligible formation-ticks'


def overlap_comparison(base, variant, names):
    before, after = [overlap_counts([battles[k] for k in names]) for battles in (base, variant)]
    if not before and not after:
        return []
    lines = ['### Internal overlap', '',
             'An eligible formation has at least two live cells in close order outside square. '
             'Count a tick once if any pair overlaps by more than 0.25 m. '
             'Only seeds measured in both runs contribute. Eligibility can change with survival and formation.', '',
             '| Battle | Paired seeds / runs | Base | Variant |', '|---|---:|---:|---:|']
    pairs = sorted(before.keys() & after.keys())
    for name in [*names, None]:
        use = [p for p in pairs if name is None or p[0] == name]
        total = sum(base[k]['runs'] for k in names) if name is None else base[name]['runs']
        a, b = [overlap_rate([data[p] for p in use]) if use else 'unobserved' for data in (before, after)]
        lines.append(f"| {name or '**Pooled**'} | {len(use)}/{total} | {a} | {b} |")
    return [*lines, '']


def invariant_summary(battles):
    """Keep the full invariant audit separate from the score's sampled flags."""
    checked = failed = total = runs = 0
    details = []
    for b in battles:
        rows = b.get('invariant_violations') or []
        runs += b['runs']
        checked += len(rows)
        failures = sorted((r['seed'], r['violations']) for r in rows if r['violations'])
        if failures:
            failed += len(failures)
            total += sum(count for _, count in failures)
            seeds = ', '.join(f'seed {seed} ({count})' for seed, count in failures)
            details.append(f"- **{b['scenario']}** — {seeds}")
    summary = f'Every-tick invariant checks covered {checked}/{runs} runs.'
    if failed:
        summary += f" **{failed} failed** with {total} violation{'s' if total != 1 else ''}."
        summary += ' Counts appear beside each failing seed.\n\n' + '\n'.join(details)
    elif checked:
        summary += ' No violations occurred in the checked runs.'
    else:
        summary += ' Run eval with `BSIM_EVAL_INV=1` to record these checks.'
    counts = overlap_counts(battles)
    if counts:
        summary += (f'\n\nInternal overlap over 0.25 m affected {overlap_rate(list(counts.values()))} '
                    f'across {len(counts)}/{runs} runs. This counts eligible formation-ticks separately from violations.')
    return summary


def limiting_checks(b):
    counts = collections.Counter()
    for row in b['run_scores']:
        if row['outcome_ceiling'] < row['weighted_fidelity']:
            values = row['outcome_closeness']
            limit = min(values.values(), default=1)
            counts.update(k for k, value in values.items() if value == limit)
    return counts


def outcome_summary(b):
    rows = b['run_scores']
    limited = sum(r['outcome_ceiling'] < r['weighted_fidelity'] for r in rows)
    loss = mean(r['weighted_fidelity'] - r['fidelity'] for r in rows)
    lines = [f"Mean uncapped score **{b['weighted_fidelity']:.2f}**. Outcome ceilings reduced "
             f"{limited} of {len(rows)} runs, costing **{loss:.2f}** points per run on average."]
    if not b['outcome_checks']:
        return lines + ['No outcome checks are configured.']
    lines += ['', '| Outcome checkpoint | Mean closeness | Lowest closeness | Seed at low | Runs limiting fidelity |',
              '|---|---:|---:|---:|---:|']
    counts = limiting_checks(b)
    for key in b['outcome_checks']:
        values = [r['outcome_closeness'][key] for r in rows]
        low = min(values)
        seed = rows[values.index(low)]['seed']
        lines.append(f'| `{key}` | {mean(values):.3f} | {low:.3f} | {seed} | {counts[key]} |')
    return lines + ['', 'Tied limits count for each checkpoint. The tables below show uncapped point allocations.']


def battle_section(b, top):
    L = []
    L.append('### %s (%s): fidelity %.1f' % (b.get('name', b['scenario']), b['scenario'], b['fidelity']))
    L.append('')
    cs = b.get('constant_share')
    if outcome_scoring(b):
        L.extend(outcome_summary(b))
        L.extend(['', f'Excluding contact and physical checks gives {old_score(b):.1f} uncapped points.'])
    else:
        L.append('%d runs. Excluding contact and physical checks gives %.1f points.' % (b['runs'], old_score(b)))
    if cs is not None and b['runs'] > 1:
        L.append('Checks with constant closeness across these runs carry %.0f%% of the weighted allocation.' % cs)
    if b.get('winners'):
        L.append('Winner counts are ' + ', '.join('%s %d' % p for p in sorted(b['winners'].items())) + '.')
        if b.get('scoring_version') == WINNER_METADATA_VERSION:
            L.append('These counts have no effect on the score.')
    if has_side_means(b):
        for side in b['sides']:
            L.append(f"Mean per run for {side['id']} was {side['killed_mean']:.1f} killed and "
                     f"{side['captured_mean']:.1f} captured, including {side['surrendered_mean']:.1f} who surrendered.")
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
        L.append('**Sampled hard flags per run** — ' + ', '.join('%s %.3g' % kv for kv in sorted(b['hard_violations'].items())) + '.')
        L.append('')
    L.append(invariant_summary([b]))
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
        L.append('Commands show mean z over their keyframes and sampled hard flags per run attributed to their bodies.')
        L.append('')
        components = ['pos', 'facing', 'front', 'depth']
        if any(c.get('disp_z', {}).get('relation') is not None for c in cmds[:8]):
            components.insert(1, 'relation')
        L.append('| command | pts | ' + ' | '.join(components) + ' | contact | sampled hard / run | facing away |')
        L.append('|' + '---|' * (5 + len(components)))
        f = lambda v: '-' if v is None else '%.2f' % abs(v)
        for c in cmds[:8]:
            d = c.get('disp_z', {})
            fa = c.get('phys', {}).get('facing')
            values = ' | '.join(f(d.get(key)) for key in components)
            L.append('| %s | %.1f | %s | %s | %.3g | %s |' % (c['command'], c['points_lost'], values, f(c.get('contact_z')), c.get('phys_hard', 0), '-' if fa is None else '%.0f%%' % (100 * fa)))
        L.append('')
    return '\n'.join(L)


def position_section(battles):
    """Keep map distances for relational checks separate from absolute position errors."""
    rows, relations = [], []
    for name, battle in sorted(battles.items()):
        positions = []
        for c in battle['checkpoints']:
            if c['aspect'] == 'setup':
                continue
            d = c.get('position_error_m')
            if relational(c):
                n = c.get('z_n', {}).get('relation')
                observed = f"{n}/{battle['runs']}" if n is not None else 'unknown'
                missing = d['missing'] if d else '–'
                unavailable = d['observed'] - n if d and n is not None else '–'
                distances = f"{d['mean']:.1f} | {d['max']:.1f}" if d and d['observed'] else '– | –'
                relations.append(f"| {name} | `{c['id']}` | {observed} | {missing} | {unavailable} | {distances} |")
            elif d:
                positions.append((c['id'], d))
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
    lines = []
    if rows:
        lines.extend(['### Position errors', '',
                      'Each absolute position checkpoint contributes once per run. Setup is excluded. '
                      'Mean and maximum distance use observed locations only. Missing locations receive zero position credit.',
                      '', '| battle | observed / expected | missing | mean (m) | max (m) | largest error | seed |',
                      '|---|---|---|---|---|---|---|', *rows, ''])
    if relations:
        lines.extend(['### Relational positions', '',
                      'These checks score a spatial relation or sector. Distances to the original map coordinates are '
                      'unscored diagnostics for observed locations. A missing relation with a known location can mean '
                      'a missing reference or only fugitives remaining on either side.',
                      '', '| battle | checkpoint | relation observed / expected | missing subject | located but relation unavailable | map mean (m) | map max (m) |',
                      '|---|---|---|---|---|---|---|', *relations, ''])
    return lines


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
    capped = version in OUTCOME_VERSIONS
    if capped:
        raw = mean(b['weighted_fidelity'] for b in B.values())
        noun = 'battle' if len(fid) == 1 else 'battles'
        L += [f'Mean battle fidelity **{mean(fid):.1f}** over {len(fid)} {noun}. The uncapped mean was '
              f'**{raw:.1f}**. Outcome ceilings cost **{raw - mean(fid):.1f}** points per battle on average.', '',
              'Each run earns the lower of its weighted score and 100 times its lowest configured outcome '
              'closeness. With no outcome checks the ceiling is 100. Each battle averages its runs. '
              'Aspect losses and alternative weights below are uncapped.']
    else:
        L.append('Mean battle fidelity **%.1f** over %d battles (without the contact and physical aspects: %.1f).' % (sum(fid) / len(fid), len(fid), sum(old) / len(old)))
    cs = [b['constant_share'] for b in B.values() if 'constant_share' in b and b['runs'] > 1]
    if cs:
        L.append('')
        L.append('Checks with constant closeness across the sampled seeds carry %.0f%% of the weighted allocation on average (range %.0f–%.0f%%).' % (sum(cs) / len(cs), min(cs), max(cs)))
    L.append('')
    asp = collections.defaultdict(list)
    for b in B.values():
        for a in b['aspects']:
            asp[a['aspect']].append((a['closeness'], a['weight'], a['points_lost']))
    L.append('| aspect | mean closeness | | weight (range over battles) | battles | points lost per suite battle |')
    L.append('|---|---|---|---|---|---|')
    for k in sorted(asp, key=lambda a: ASPECT_ORDER.index(a) if a in ASPECT_ORDER else 99):
        v = asp[k]
        m = sum(x[0] for x in v) / len(v)
        lo, hi = min(x[1] for x in v), max(x[1] for x in v)
        L.append('| %s | %.1f | `%s` | %s | %d | %.1f |' % (k, m, bar(m), ('%.2g' % lo) if lo == hi else '%.2g-%.2g' % (lo, hi), len(v), sum(x[2] for x in v) / len(B)))
    L.append('')
    L.append(invariant_summary(sorted(B.values(), key=lambda b: b['scenario'])))
    L.append('')
    L.append('Scored physical checks sample overlaps, crossings and interpenetrations once per minute and teleports every tick. A crossing can also count as an overlap.')
    L.append('')
    extra = 'uncapped | ceiling cost | ' if capped else ''
    L.append('| battle | fidelity | ' + extra + 'without contact or physical | ' + ' | '.join(k for k in ASPECT_ORDER if k in asp) + ' | sampled hard flags / run |')
    L.append('|' + '---|' * (4 + 2 * capped + len([k for k in ASPECT_ORDER if k in asp])))
    for name, b in sorted(B.items(), key=lambda kv: -kv[1]['fidelity']):
        a = {x['aspect']: x['closeness'] for x in b['aspects']}
        hv = sum(b.get('hard_violations', {}).values())
        scores = [b['fidelity']]
        if capped:
            scores.extend([b['weighted_fidelity'], b['weighted_fidelity'] - b['fidelity']])
        scores.append(old_score(b))
        L.append(f"| {name} | " + ''.join(f'{s:.1f} | ' for s in scores) +
                 ' | '.join('%.0f' % a[k] if k in a else '-' for k in ASPECT_ORDER if k in asp) + ' | %.3g |' % hv)
    L.append('')
    L.extend(order_section(B))
    L.extend(position_section(B))
    allc = [(c['points_lost'], n, c) for n, b in B.items() for c in b['checkpoints']]
    allc.sort(key=lambda x: -x[0])
    L.append('Largest checkpoint losses in weighted points before any outcome ceiling')
    L.append('')
    L.append('| pts | battle | aspect | checkpoint | measured |')
    L.append('|---|---|---|---|---|')
    for p, n, c in allc[:top]:
        L.append('| %.1f | %s | %s | `%s` | %s |' % (p, n, c['aspect'], c['id'], measured(c)[:140]))
    L.append('')
    return '\n'.join(L)


def observation_counts(c):
    """Some absolute position checks report a distance without a z component."""
    counts = dict(c.get('z_n', {}))
    if c.get('position_error_m'):
        counts.setdefault('map' if relational(c) else 'pos', c['position_error_m']['observed'])
    if relational(c):
        counts.setdefault('relation', None)
    for key in c.get('z', {}):
        counts.setdefault(key, None)
    return counts


def comparison_notes(name, base, variant, checks):
    notes = []
    runs = base['runs']
    if not base.get('scoring_version'):
        notes.append('**Unverified** — both reports lack a scoring version.')
    before, after = [{r['seed']: r['violations'] for r in b.get('invariant_violations') or []}
                     for b in (base, variant)]
    if len(before) != runs or len(after) != runs:
        notes.append(f'**Unverified** — every-tick checks covered {len(before)}/{runs} base and '
                     f'{len(after)}/{runs} variant runs. Paired seeds total {len(before.keys() & after.keys())}.')
    for seed, count in sorted(after.items()):
        if not count:
            continue
        detail = f"seed {seed} ({count} violation{'s' if count != 1 else ''})"
        if before.get(seed) == 0:
            notes.append(f'**New invariant failure** on {detail}.')
        elif seed not in before:
            notes.append(f'Invariant failure on {detail}. The base was unchecked.')
        elif count > before[seed]:
            notes.append(f'Invariant violations increased on seed {seed} from {before[seed]} to {count}.')
        else:
            notes.append(f'Invariant failure persists on {detail}.')
    for cid, ((b, _), (v, _)) in sorted(checks.items()):
        bc, vc = observation_counts(b), observation_counts(v)
        for key in sorted(bc.keys() | vc.keys()):
            old, new = bc.get(key), vc.get(key)
            if old is None or new is None:
                notes.append(f'**Unverified** — `{cid}` lacks {key} observation counts.')
            elif new < old:
                component = 'map position (diagnostic)' if key == 'map' else key
                notes.append(f'**Lost observation coverage** for `{cid}` {component} from {old}/{runs} to {new}/{runs}.')
    return [f'- **{name}** — {note}' for note in notes]


def full_credit_bound(battle, checks):
    """Upper bound with the given checks perfected and all other observations fixed."""
    points = {c['id']: c['weight_points'] for c in checks}
    outcomes = set(battle.get('outcome_checks', ()))
    unknown = [c for c in checks if c['id'] not in outcomes]
    gain = sum(c['weight_points'] * (1 - c['closeness']) for c in unknown)
    if not outcome_scoring(battle):
        return battle['fidelity'] + gain
    # The CLI reports individual credits only for outcome checks. The
    # remaining gain is bounded both by the total available across seeds
    # and by what each seed could use before reaching its other limits.
    budget = sum(c['weight_points'] for c in unknown)
    known, upper = [], []
    for row in battle['run_scores']:
        values = row['outcome_closeness']
        ceiling = 100 * min((v for k, v in values.items() if k not in points), default=1)
        raw = row['weighted_fidelity'] + sum(points[k] * (1 - v) for k, v in values.items() if k in points)
        known.append(min(raw, ceiling))
        upper.append(min(raw + budget, ceiling))
    # Reconstructing the original f32 ceiling can move the bound by a few ulps.
    return max(battle['fidelity'], min(mean(known) + gain, mean(upper)))


def target_section(battles, target):
    """Measure the deficit per battle without allowing gains elsewhere to offset it."""
    if not 0 < target <= 100:
        raise ValueError('--target must be greater than zero and at most 100')
    ordered = sorted(battles.items(), key=lambda item: (item[1]['fidelity'], item[0]))
    passed = sum(b['fidelity'] >= target for _, b in ordered)
    kinds = result_checks(next(iter(battles.values()), {}))
    credit = 'winner and army break' if 'winner' in kinds else 'army break'
    lines = [f'## Per-battle target of {target:g}', '',
             f'**{passed} of {len(ordered)}** meet the target using unrounded scores across the reported seeds.', '',
             f'The remaining gap assumes full credit for {credit} checks, with every '
             'other result held fixed. This is a lower bound on the improvement needed elsewhere.']
    capped = any(outcome_scoring(b) for b in battles.values())
    if capped:
        lines.append('Each seed keeps its other outcome ceilings. When only mean credit for these checks '
                     'is available, the bound allows the most favorable distribution of gains. '
                     'The largest other loss is measured in uncapped points. Limiting outcomes include all ties.')
    lines += ['A dash indicates missing types or weights, or no remaining loss.', '',
              '| Battle | Runs | Score | Met | Gap | Remaining gap | Largest other loss (points) |'
              + (' Limiting outcomes (runs) |' if capped else ''),
              '|---|---:|---:|---|---:|---:|---|' + ('---|' if capped else '')]
    for name, b in ordered:
        score = b['fidelity']
        gap = max(0, target - score)
        checks = b['checkpoints']
        remaining = largest = '–'
        if checks and all(c.get('weight_points') is not None and
                          (not c['weight_points'] or c['aspect'] == 'physical' or
                           (c.get('test') or {}).get('kind')) for c in checks):
            outcome = []
            other = []
            for c in checks:
                lost = c['weight_points'] * (1 - c['closeness'])
                if (c.get('test') or {}).get('kind') in kinds:
                    outcome.append(c)
                elif lost > 0:
                    other.append((lost, c['id']))
            remaining = format_gap(max(0, target - full_credit_bound(b, outcome)))
            if other:
                loss, cid = max(other)
                largest = f'`{cid}` ({loss:.2f})'
        met = 'yes' if score >= target else 'no'
        row = f"| {name} | {b['runs']} | {score:.3f} | {met} | {format_gap(gap)} | {remaining} | {largest} |"
        if capped:
            limits = limiting_checks(b) if outcome_scoring(b) else {}
            detail = ', '.join(f'`{k}` ({n})' for k, n in sorted(limits.items()))
            row += f" {detail or '–'} |"
        lines.append(row)
    return '\n'.join([*lines, ''])


def format_gap(value):
    return '<0.01' if 0 < value < 0.01 else f'{value:.2f}'


def point_changes(base, variant, names):
    """Explain the configured delta on matched checks, keeping timing and partial credit."""
    kinds = result_checks(base[names[0]])

    def category(cp):
        kind = (cp.get('test') or {}).get('kind')
        if kind in kinds or kind == 'engagement':
            return kind
        return cp['aspect'] if cp['aspect'] in ('losses', 'surrender') else 'other'

    # Older exports lack test kinds. Never report their unidentifiable outcomes as zero.
    capped = outcome_scoring(base[names[0]])
    checks = [cp for n in names for cp in base[n]['checkpoints'] if cp['weight_points']]
    if (any(c['aspect'] != 'physical' and not (c.get('test') or {}).get('kind') for c in checks)
            or not capped and not any(category(c) in kinds for c in checks)):
        return []
    groups = [*kinds, 'losses']
    if any(category(c) == 'surrender' for c in checks):
        groups.append('surrender')
    groups.extend(('engagement', 'other'))
    columns = ['battle', *(k.replace('_', ' ') for k in groups)]
    lines = ['### What changed the score', '']
    excluded = 'winner and breaks' if 'winner' in kinds else 'army breaks'
    if capped:
        columns += ['uncapped total', 'ceiling effect', 'fidelity', f'without {excluded} (uncapped)']
        lines.append('Categories add to the uncapped change. Adding the change due to outcome ceilings '
                     'gives the fidelity change. A positive ceiling effect means fewer points were lost to ceilings.')
    else:
        columns += ['total', f'without {excluded}']
        lines.append('Changes by category add to the total before rounding.')
    removed = 'winner and army break checks together' if 'winner' in kinds else 'army break checks'
    overlap = 'These two checks can share evidence. ' if 'winner' in kinds else ''
    lines += ['Engagement includes every engagement test, even those graded as events. '
              f'The last column removes {removed} and rescales the remaining points to 100 '
              f'within each battle. {overlap}A dash means no points remain.',
              '', '| ' + ' | '.join(columns) + ' |', '|---|' + '---:|' * (len(columns) - 1)]
    rows = []
    for name in names:
        old = {c['id']: c['closeness'] for c in base[name]['checkpoints']}
        changes = collections.Counter()
        rest = []
        for c in variant[name]['checkpoints']:
            group = category(c)
            delta = c['closeness'] - old[c['id']]
            changes[group] += c['weight_points'] * delta
            if group not in kinds:
                rest.append((100 * delta, c['weight_points']))
        parts = [changes[k] for k in groups]
        totals = [sum(parts)]
        if capped:
            change = variant[name]['fidelity'] - base[name]['fidelity']
            totals += [change - totals[0], change]
        rows.append((name, [*parts, *totals, weighted(rest)]))
    if len(rows) > 1:
        means = [sum(col) / len(rows) if None not in col else None
                 for col in zip(*(row for _, row in rows))]
        rows.append(('Mean per battle', means))
    for name, row in rows:
        fields = ['–' if x is None else f'{x:+.3f}' for x in row]
        lines.append(f'| {name} | ' + ' | '.join(fields) + ' |')
    return [*lines, '']


def sensitivity_section(base, variant, names):
    """Use paired, fixed observations. These are sensitivity tests, never extra points."""
    full = all(b.get('fidelity_score') is not None and b['aspects']
               and all('weight_set' in a and 'evidence' in a for a in b['aspects'])
               for n in names for b in (base[n], variant[n]))
    if not full:
        return ['**Weight sensitivity unavailable** — incomplete allocation metadata.', '']

    # Scores are computed with f32 arithmetic. Suppress sign changes at rounding precision.
    def reversed_sign(a, b):
        return min(a, b) < -0.0001 and max(a, b) > 0.0001

    def scores(battle):
        values = audit(battle)
        # Hold the grade/importance allocations fixed and renormalize the surviving share.
        # Avoid rewarding a correct deployment or good physics when checking the record.
        history = [cp for cp in battle['checkpoints'] if cp['aspect'] not in ('physical', 'setup')]
        for grades in ('AB', 'A'):
            values[grades] = weighted((100 * cp['closeness'], cp['weight_points'])
                                      for cp in history if cp['grade'] in grades)
        return values

    capped = outcome_scoring(base[names[0]])
    labels = {'fidelity': 'Configured'}
    lines = ['### Sensitivity of the comparison', '']
    if capped:
        labels['weighted_fidelity'] = 'Uncapped'
        lines.append('Configured uses per-seed ceilings. All other columns are uncapped, '
                     'including the configured weights in the Uncapped column.')
    labels.update(defaults='Default weights', undiscounted='Full weights', nonphysical='No physical',
                  AB='A and B', A='A only')
    lines += ['All entries are changes in points using the same observations. Full weights remove '
             'the sparse-evidence discount. The two grade subsets keep their original relative '
             'point allocations and exclude setup and physical checks. A dash means no eligible points.',
             '', '| battle | ' + ' | '.join(labels.values()) + ' |',
             '|---|' + '---|' * len(labels)]
    rows, trials, warnings = [], [], []

    def display(name, row):
        fields = ['–' if x is None else f'{x:+.4f}' for x in row.values()]
        lines.append(f'| {name} | ' + ' | '.join(fields) + ' |')
        flips = [labels[k] for k, x in row.items() if x is not None and reversed_sign(row['fidelity'], x)]
        if flips:
            warnings.append(f"- **Ranking reversal** for {name} under {', '.join(flips)}.")

    for name in names:
        b, v = base[name], variant[name]
        left, right = scores(b), scores(v)
        row = {k: right[k] - left[k] if left[k] is not None and right[k] is not None else None for k in labels}
        display(name, row)
        rows.append(row)
        for at, ref, ids, adjusted in witness_sensitivity(v, b):
            original = row.get('weighted_fidelity', row['fidelity'])
            trials.append(f"| {name} | {at} | `{ref}` | {len(ids)} | {original:+.4f} | {adjusted:+.4f} |")
            if reversed_sign(original, adjusted):
                warnings.append(f"- **Shared reference reverses the ranking** for {name} at {at} "
                                f"with `{ref}` in {', '.join(ids)}.")
    if len(rows) > 1:
        # Never let a sparse alternative silently change which battles are compared.
        means = {k: sum(r[k] for r in rows) / len(rows) if all(r[k] is not None for r in rows)
                 else None for k in labels}
        display('Mean per battle', means)
        total = sum(r['fidelity'] for r in rows)
        changes = [n for n, r in zip(names, rows)
                   if reversed_sign(means['fidelity'], (total - r['fidelity']) / (len(rows) - 1))]
        if changes:
            warnings.append('- **Suite ranking depends on one battle.** Removing any one of '
                            + ', '.join(changes) + ' reverses the mean change.')
    lines.append('')
    if trials:
        columns = 'uncapped | grouped (uncapped)' if capped else 'configured | grouped'
        lines.extend(['Collapse one group at a time to one mean-weight observation, retaining its '
                      'grade-weighted mean change and the disposition budget. A shared command '
                      'can couple errors even when the sources differ.', '',
                      f'| battle | clock | reference | checks | {columns} |',
                      '|---|---|---|---|---|---|', *trials, ''])
    if warnings:
        lines.extend([*warnings, ''])
    lines.extend(['These checks measure dependence on modelling choices. They cannot establish '
                  'statistical significance or independence of historical accounts.', ''])
    return point_changes(base, variant, names) + lines


def compare_section(B, V, label, allow_partial=False):
    def ranges(row):
        if 'seed_ranges' in row:
            return row['seed_ranges']
        if row.get('seed0') is not None:
            return [(row['seed0'], row['seed0'] + row['runs'])]
        return None

    L = ['## Comparison: %s' % label, '']
    common = sorted(B.keys() & V.keys())
    if B.keys() != V.keys():
        missing = ', '.join(sorted(B.keys() - V.keys())) or 'none'
        extra = ', '.join(sorted(V.keys() - B.keys())) or 'none'
        detail = f'Base only ({missing}). Variant only ({extra}).'
        if not allow_partial:
            raise ValueError(f'comparison needs matching battle sets. {detail} Use --allow-partial to compare shared battles.')
        L.extend([f'**Unverified partial comparison** over {len(common)} shared battles. {detail}', ''])
    if not common:
        raise ValueError('no shared battles for comparison')
    notes = []
    if outcome_scoring(B[common[0]]):
        L.extend(['Base and variant show fidelity after per-seed ceilings. Removing contact and '
                  'physical checks gives an uncapped sensitivity comparison.', ''])
    L.append('| battle | base | variant | delta | base (without contact or physical) | variant (without contact or physical) | delta (excluding both) | delta contact | delta physical |')
    L.append('|---|---|---|---|---|---|---|---|---|')
    sd = so = 0.0
    for k in common:
        b, v = B[k], V[k]
        if b.get('scoring_version') != v.get('scoring_version'):
            raise ValueError(f'{k}: scoring_version differs between reports')
        if outcome_scoring(b) and set(b['outcome_checks']) != set(v['outcome_checks']):
            raise ValueError(f'{k}: outcome_checks differ between reports')
        if not ranges(b) or ranges(b) != ranges(v):
            raise ValueError(f'{k}: comparison needs matching seed ranges')
        pair = [(b, b['runs']), (v, v['runs'])]
        group_rows(pair, 'aspects', 'aspect', ASPECT_FIELDS)
        checks = group_rows(pair, 'checkpoints', 'id', CHECK_FIELDS)
        notes.extend(comparison_notes(k, b, v, checks))
        ab = {a['aspect']: a['closeness'] for a in b['aspects']}
        av = {a['aspect']: a['closeness'] for a in v['aspects']}
        d, do = v['fidelity'] - b['fidelity'], old_score(v) - old_score(b)
        sd += d
        so += do
        L.append('| %s | %.1f | %.1f | %+.1f | %.1f | %.1f | %+.1f | %+.1f | %+.1f |' % (k, b['fidelity'], v['fidelity'], d, old_score(b), old_score(v), do, av.get('contact', 0) - ab.get('contact', 0), av.get('physical', 0) - ab.get('physical', 0)))
    L.append('| **sum** | | | **%+.1f** | | | **%+.1f** | | |' % (sd, so))
    L.append('')
    if notes:
        L.extend(['Review these changes before interpreting a score gain.', '', *notes, ''])
    L.extend(overlap_comparison(B, V, common))
    L.extend(order_section({k: V[k] for k in common}, B))
    L.extend(sensitivity_section(B, V, common))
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
    target = None
    title = 'Fidelity breakdown'
    real_only = '--real-only' in args
    allow_partial = '--allow-partial' in args
    ins, vs, cur = [], [], None
    i = 0
    while i < len(args):
        a = args[i]
        if a == '--target':
            if i + 1 >= len(args):
                raise ValueError('--target needs a score')
            target = float(args[i + 1])
            i += 2
            continue
        if a == '--top':
            top = int(args[i + 1]); i += 2; continue
        if a == '--title':
            title = args[i + 1]; i += 2; continue
        if a in ('--real-only', '--allow-partial'):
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
    if target is not None:
        out.append(target_section(B, target))
    out.append(suite_section(B, top))
    if '--vs' in args:
        if not vs:
            raise ValueError('--vs requires at least one baseline input')
        V = load(vs)
        out.append(compare_section(V, B, 'inputs against --vs (delta = inputs - vs)', allow_partial))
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
