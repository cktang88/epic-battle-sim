#!/usr/bin/env python3
"""Check one historical-v2 through historical-v3.5 'battlesim eval --json' file and reweight its observations.

Inputs are the recorded grades, aspect assignments, configured weights, pass rates
and checkpoint closeness. No scenario files or replay are needed.
"""
import argparse
from collections import defaultdict
import json
import math
from pathlib import Path
from statistics import mean


VERSIONS = ('historical-v2', 'historical-v3', 'historical-v3.1', 'historical-v3.2',
            'historical-v3.3', 'historical-v3.4', 'historical-v3.5')
GRADES = {'A': 3, 'B': 2, 'C': 1}
DEFAULTS = dict(disposition=3, contact=3, physical=2, setup=0,
                objective=1, position=1, event=1, losses=1, surrender=1, leaders=1)


def verify(row, field, expected):
    # The CLI emits f32 values, including sums over all checks in an aspect.
    if not math.isclose(row[field], expected, abs_tol=0.00005):
        name = row.get('id') or row.get('aspect') or row['scenario']
        raise ValueError(f"{name} {field} is {row[field]}, expected {expected:.8g}")


def index(rows, field):
    items = {r[field]: r for r in rows}
    if not items or len(items) != len(rows):
        raise ValueError(f'empty list or duplicate {field}')
    return items


def audit(battle):
    """Reconstruct allocations from grades, counting evidence once across all seeds."""
    groups = defaultdict(list)
    aspects = index(battle['aspects'], 'aspect')
    checks = index(battle['checkpoints'], 'id')
    passed = 0
    for cid, cp in checks.items():
        if cp['grade'] not in GRADES or not (0 <= cp['closeness'] <= 1 and 0 <= cp['pass'] <= 1):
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
        if not math.isfinite(weight) or weight < 0:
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
    verify(battle, 'fidelity', fidelity)
    # Legacy pass rate includes setup, even when its fidelity weight is zero.
    legacy = 100 * passed / sum(evidence.values())
    verify(battle, 'fidelity_score', legacy)

    def score(weights):
        total = sum(weights.values())
        return 100 * sum(w * credit[a] for a, w in weights.items()) / total if total else 0

    return dict(fidelity=fidelity, defaults=score(defaults), undiscounted=score(configured),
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
        if any(battle[key] != doc[key] for key in ('seed0', 'runs', 'scoring_version')):
            raise ValueError(f'{name} disagrees with eval metadata')
        try:
            results[name] = audit(battle)
        except ValueError as exc:
            raise ValueError(f'{name} {exc}') from exc
    seeds = f'seed {offset + 1}' if runs == 1 else f'seeds {offset + 1}–{offset + runs}'
    width = max(18, max(map(len, results)))
    lines = [f'{version} weights verified, {seeds}',
             'Same observations with engine defaults, full weights regardless of evidence, or physical omitted.',
             'Legacy is the grade-weighted pass rate including setup.',
             f'{"Battle":<{width}} {"Fidelity":>10} {"Defaults":>10} {"Full":>10} {"No phys":>10} {"Legacy %":>10}']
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
