#!/usr/bin/env python3
"""Check one historical-v2 through historical-v3.7 'battlesim eval --json' file and reweight its observations.

Inputs are the recorded grades, aspect assignments, configured weights, pass rates
and checkpoint closeness. No scenario files or replay are needed.
"""
import argparse
from collections import defaultdict
import json
import math
from pathlib import Path
from statistics import mean


WINNER_METADATA_VERSION = 'historical-v3.7'
OUTCOME_VERSIONS = ('historical-v3.6', WINNER_METADATA_VERSION)
VERSIONS = ('historical-v2', 'historical-v3', 'historical-v3.1', 'historical-v3.2',
            'historical-v3.3', 'historical-v3.4', 'historical-v3.5', *OUTCOME_VERSIONS)
GRADES = {'A': 3, 'B': 2, 'C': 1}
DEFAULTS = dict(disposition=3, contact=3, physical=2, setup=0,
                objective=1, position=1, event=1, losses=1, surrender=1, leaders=1)


def number(value):
    return type(value) in (int, float) and math.isfinite(value)


def verify(row, field, expected):
    # The CLI emits f32 values, including sums over all checks in an aspect.
    if not number(row.get(field)) or not math.isclose(row[field], expected, abs_tol=0.00005):
        name = row.get('id') or row.get('aspect') or row.get('scenario') or f"seed {row['seed']}"
        raise ValueError(f"{name} {field} is {row.get(field)}, expected {expected:.8g}")


def index(rows, field):
    items = {r[field]: r for r in rows}
    if not items or len(items) != len(rows):
        raise ValueError(f'empty list or duplicate {field}')
    return items


def verify_outcomes(battle, checks):
    """Check the nonlinear step on each seed, including gaps in a pooled report."""
    ids = battle.get('outcome_checks')
    if (not isinstance(ids, list) or not all(isinstance(k, str) and k in checks for k in ids)
            or len(set(ids)) != len(ids)):
        raise ValueError('outcome_checks must list distinct checkpoint IDs')
    rows, runs = battle.get('run_scores'), battle['runs']
    if type(runs) is not int or runs < 1 or not isinstance(rows, list) or len(rows) != runs:
        raise ValueError('expected one run_scores entry per seed')
    if 'seed_ranges' in battle:
        ranges = battle['seed_ranges']
        if 'seed0' in battle or not isinstance(ranges, list):
            raise ValueError('ambiguous or invalid seed_ranges')
    else:
        offset = battle.get('seed0')
        if type(offset) is not int:
            raise ValueError('missing or invalid seed0')
        ranges = [(offset, offset + runs)]
    last = count = 0
    for pair in ranges:
        if not isinstance(pair, (list, tuple)) or len(pair) != 2:
            raise ValueError('invalid seed range')
        start, stop = pair
        if type(start) is not int or type(stop) is not int or not last <= start < stop < 2**64:
            raise ValueError('invalid or overlapping seed ranges')
        count += stop - start
        last = stop
    if count != runs:
        raise ValueError('seed ranges disagree with runs')

    outcome_ids = set(ids)
    other = sum(c['weight_points'] for key, c in checks.items() if key not in outcome_ids)
    seeds = (s for start, stop in ranges for s in range(start + 1, stop + 1))
    for seed, row in zip(seeds, rows):
        if not isinstance(row, dict) or type(row.get('seed')) is not int or row['seed'] != seed:
            raise ValueError(f'run_scores out of order or missing seed {seed}')
        values = row.get('outcome_closeness')
        if (not isinstance(values, dict) or values.keys() != outcome_ids
                or any(not number(v) or not 0 <= v <= 1 for v in values.values())):
            raise ValueError(f'seed {seed} invalid outcome_closeness for outcome_checks')
        ceiling = 100 * min(values.values(), default=1)
        verify(row, 'outcome_ceiling', ceiling)
        # Unobserved check credits can range from zero to their full allocation.
        known = sum(checks[k]['weight_points'] * v for k, v in values.items())
        raw = row.get('weighted_fidelity')
        if not number(raw) or not max(0, known - 0.00005) <= raw <= known + other + 0.00005:
            raise ValueError(f'seed {seed} weighted_fidelity conflicts with checkpoint allocations')
        verify(row, 'fidelity', min(raw, ceiling))
        if not 0 <= row['outcome_ceiling'] <= 100 or not 0 <= row['fidelity'] <= 100:
            raise ValueError(f'seed {seed} outcome ceiling or fidelity outside [0, 100]')
    for key in ids:
        verify(checks[key], 'closeness', mean(r['outcome_closeness'][key] for r in rows))
    verify(battle, 'weighted_fidelity', mean(r['weighted_fidelity'] for r in rows))
    final = mean(r['fidelity'] for r in rows)
    verify(battle, 'fidelity', final)
    return final


def audit(battle):
    """Reconstruct allocations from grades, counting evidence once across all seeds."""
    version = battle.get('scoring_version')
    groups = defaultdict(list)
    aspects = index(battle['aspects'], 'aspect')
    checks = index(battle['checkpoints'], 'id')
    passed = 0
    for cid, cp in checks.items():
        if version == WINNER_METADATA_VERSION:
            test = cp.get('test')
            if test is not None and not isinstance(test, dict):
                raise ValueError(f'{cid} has invalid test metadata')
            if test and test.get('kind') == 'winner':
                raise ValueError(f'{version} excludes winner checkpoint {cid!r} even at zero weight')
        if cp['grade'] not in GRADES or any(not number(cp[k]) or not 0 <= cp[k] <= 1 for k in ('closeness', 'pass')):
            raise ValueError(f'{cid} has an invalid grade, closeness or pass rate')
        grade = GRADES[cp['grade']]
        verify(cp, 'weight', grade)
        passed += grade * cp['pass']
        groups[cp['aspect']].append((cp, grade))
    if groups.keys() != aspects.keys() or not groups.keys() <= DEFAULTS.keys():
        raise ValueError('unknown or inconsistent aspects')

    evidence = {a: sum(g for _, g in entries) for a, entries in groups.items()}
    configured, effective, defaults, credit = {}, {}, {}, {}
    for name, entries in groups.items():
        row = aspects[name]
        weight = row['weight_set']
        if not number(weight) or weight < 0:
            raise ValueError(f'invalid weight_set for {name}')
        factor = min(1, evidence[name] / 6)
        configured[name] = weight
        effective[name] = weight * factor
        defaults[name] = DEFAULTS[name] * factor
        credit[name] = sum(g * cp['closeness'] for cp, g in entries) / evidence[name]
        verify(row, 'n', len(entries))
        verify(row, 'evidence', evidence[name])
        verify(row, 'weight', effective[name])
        verify(row, 'closeness', 100 * credit[name])

    total = sum(effective.values())
    fidelity = 0
    for name, entries in groups.items():
        budget = 100 * effective[name] / total if total else 0
        verify(aspects[name], 'points_lost', budget * (1 - credit[name]))
        for cp, grade in entries:
            points = budget * grade / evidence[name]
            verify(cp, 'weight_points', points)
            verify(cp, 'points_lost', points * (1 - cp['closeness']))
            fidelity += points * cp['closeness']
    if version in OUTCOME_VERSIONS:
        verify(battle, 'weighted_fidelity', fidelity)
        scores = dict(fidelity=verify_outcomes(battle, checks), weighted_fidelity=battle['weighted_fidelity'])
    else:
        verify(battle, 'fidelity', fidelity)
        scores = dict(fidelity=fidelity)
    # Legacy pass rate includes setup, even when its fidelity weight is zero.
    legacy = 100 * passed / sum(evidence.values())
    verify(battle, 'fidelity_score', legacy)

    def score(weights):
        total = sum(weights.values())
        return 100 * sum(w * credit[a] for a, w in weights.items()) / total if total else 0

    return dict(scores, defaults=score(defaults), undiscounted=score(configured),
                nonphysical=score({a: w for a, w in effective.items() if a != 'physical'}),
                legacy=legacy)


def report(doc):
    offset, runs = doc['seed0'], doc['runs']
    version = doc['scoring_version']
    if version not in VERSIONS:
        raise ValueError('expected ' + ', '.join(VERSIONS[:-1]) + ' or ' + VERSIONS[-1])
    if type(offset) is not int or type(runs) is not int or offset < 0 or runs < 1 or offset + runs >= 2**64:
        raise ValueError('invalid seed0 or runs')
    results = {}
    for name, battle in index(doc['battles'], 'scenario').items():
        if 'seed_ranges' in battle or any(battle.get(key) != doc[key] for key in ('seed0', 'runs', 'scoring_version')):
            raise ValueError(f'{name} disagrees with eval metadata')
        try:
            results[name] = audit(battle)
        except ValueError as exc:
            raise ValueError(f'{name} {exc}') from exc
    seeds = f'seed {offset + 1}' if runs == 1 else f'seeds {offset + 1}–{offset + runs}'
    width = max(18, max(map(len, results)))
    lines = [f'{version} weights verified, {seeds}']
    labels = ['Fidelity']
    if version in OUTCOME_VERSIONS:
        labels.append('Uncapped')
        lines.append('Fidelity averages scores after each seed’s outcome ceiling. '
                     'Uncapped uses configured weights. All alternative weights are uncapped.')
    labels.extend(['Defaults', 'Full', 'No phys', 'Legacy %'])
    lines.extend(['Same observations with engine defaults, full weights regardless of evidence, or physical omitted.',
                  'Legacy is the grade-weighted pass rate including setup.',
                  f'{"Battle":<{width}}' + ''.join(f'{label:>11}' for label in labels)])
    for name, row in results.items():
        lines.append(f'{name:<{width}}' + ''.join(f'{v:11.4f}' for v in row.values()))
    if len(results) > 1:
        averages = [mean(column) for column in zip(*(r.values() for r in results.values()))]
        lines.append(f'{"Mean per battle":<{width}}' + ''.join(f'{v:11.4f}' for v in averages))
    return '\n'.join(lines)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('eval_json', type=Path)
    args = parser.parse_args()
    try:
        print(report(json.loads(args.eval_json.read_text(encoding='utf-8'))))
    except (KeyError, OSError, TypeError, ValueError) as exc:
        parser.error(str(exc))
