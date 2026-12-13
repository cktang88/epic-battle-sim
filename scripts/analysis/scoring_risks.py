#!/usr/bin/env python3
"""Audit scoring incentives in a complete v3.7 eval JSON without changing its grades."""
import argparse
from collections import defaultdict
from itertools import combinations
import json
from pathlib import Path
from statistics import mean

if __package__:
    from . import weight_audit
else:
    import weight_audit


def observation(c):
    """Identity of the reading, independent of grade, threshold or display units."""
    t = c.get('test') or {}
    if t.get('kind') == 'losses':
        return ('losses', t.get('side'), t.get('command'), t.get('count') or 'casualties', t.get('at'))
    if t.get('kind') == 'army_breaks':
        return ('army_breaks', t['side'])
    return None


def repeated(checks):
    by = defaultdict(list)
    for c in checks:
        key = observation(c)
        if key and c['weight_points'] > 0:
            by[key].append(c)
    return [rows for rows in by.values() if len(rows) > 1]


def incentives(rows):
    """Run counts whose final score cannot detect improvements or a five-point regression."""
    gaps = [r['weighted_fidelity'] - r['outcome_ceiling'] for r in rows]
    return sum(x > 0 for x in gaps), sum(x >= 5 for x in gaps)


def ranking(rows):
    """Count strict within-battle reversals. Ties in either score are not reversals."""
    count = reversed_pairs = 0
    for a, b in combinations(rows, 2):
        count += 1
        if (a['weighted_fidelity'] - b['weighted_fidelity']) * (a['fidelity'] - b['fidelity']) < 0:
            reversed_pairs += 1
    return reversed_pairs, count


def report(doc):
    weight_audit.report(doc)
    if doc['scoring_version'] != 'historical-v3.7':
        raise ValueError('expected winner-free historical-v3.7')
    battles = sorted(doc['battles'], key=lambda b: b['scenario'])
    all_runs = [r for b in battles for r in b['run_scores']]
    capped, flat = incentives(all_runs)
    lines = [
        '# Scoring risks in historical-v3.7', '',
        f'{capped} of {len(all_runs)} runs hit an outcome limit. In {flat}, the weighted score '
        'could drop five points with no change to final fidelity if the limiting measurements stayed fixed.',
        '', '## Repeated observations', '',
        'These checks read the same loss ledger at the same time or the same army break timestamp. '
        'Absolute counts and fractions of fixed starting strength use the same reading. '
        'Different thresholds may express different claims. Review whether they deserve independent weight. '
        'The points below are allocations before limits, not the score change from deleting a check.',
        '', '| Battle | Checks | Available | Earned |', '|---|---|---:|---:|']
    for b in battles:
        for group in repeated(b['checkpoints']):
            names = ', '.join('`'+c['id']+'`' for c in group)
            possible = sum(c['weight_points'] for c in group)
            earned = sum(c['weight_points'] * c['closeness'] for c in group)
            lines.append(f"| {b['scenario']} | {names} | {possible:.2f} | {earned:.2f} |")
    lines += ['', '## Loss checks outside the limits', '',
              'A proposed extra limit can only lower the mean to at most the mean credit for that check. '
              'The table shows cases where that would cost at least five points. '
              'This is a sensitivity test. Check scope, timing and source quality before adopting a limit.',
              '', '| Battle | Check | Grade | Current | At most | Minimum drop |', '|---|---|---|---:|---:|---:|']
    candidates = []
    for b in battles:
        for c in b['checkpoints']:
            t = c.get('test') or {}
            if (t.get('kind') != 'losses' or t.get('at') or not c['weight_points']
                    or c['id'] in b['outcome_checks'] or t.get('count') == 'surrendered'):
                continue
            bound = c['closeness'] * 100
            drop = b['fidelity'] - bound
            if drop >= 5:
                candidates.append((drop, b['scenario'], c['id'], c['grade'], b['fidelity'], bound))
    for drop, name, cid, grade, score, bound in sorted(candidates, reverse=True):
        lines.append(f'| {name} | `{cid}` | {grade} | {score:.2f} | {bound:.2f} | {drop:.2f} |')
    lines += ['', '## Sensitivity to improvements', '',
              'Counts assume the selected outcomes stay fixed. In a limited run, raising the weighted '
              'score alone cannot raise fidelity. Read the weighted changes and the individual outcomes together.',
              '', '| Battle | Limited runs | Can hide a five-point decline | Runs |', '|---|---:|---:|---:|']
    for b in battles:
        capped, flat = incentives(b['run_scores'])
        lines.append(f"| {b['scenario']} | {capped} | {flat} | {len(b['run_scores'])} |")
    pairs = [ranking(b['run_scores']) for b in battles]
    lines += ['', '## Within-battle rankings', '',
              f'Of {sum(n for _, n in pairs)} pairs of seeds in the same battle, '
              f'{sum(k for k, _ in pairs)} reverse order between weighted and final scores. '
              'A tie on either score does not count as a reversal. These are comparisons of different '
              'battle trajectories, not estimates of a code change.']
    return '\n'.join(lines)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('eval_json', type=Path)
    args = parser.parse_args()
    print(report(json.loads(args.eval_json.read_text(encoding='utf-8'))))
