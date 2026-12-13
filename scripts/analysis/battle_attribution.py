#!/usr/bin/env python3
"""Separate engine and scenario effects in matched historical-v3.7 runs.

Pass four eval JSON files in order: baseline, engine only, scenario only, both.
The caller controls which build and scenario produced each file. A change in
the engine effect across scenarios is an interaction, with no unique split.
"""
import argparse
import json
from pathlib import Path
from statistics import mean, median

if __package__:
    from .battle_changes import battles, cell, pairs, section
else:
    from battle_changes import battles, cell, pairs, section


def attribution(base, engine, scenario, both):
    before = battles(base)
    variants = []
    for doc in (engine, scenario, both):
        matched = {}
        for a, b in pairs(before, battles(doc)):
            # Reuse all paired checks, including unchanged weights and identities.
            list(section(a, b))
            matched[a['scenario']] = b
        variants.append(matched)

    lines = [f'# Matched engine and scenario effects, seeds {base["seed0"]+1}–{base["seed0"]+base["runs"]}',
             '', 'Differences are in points. Interaction measures how much the engine effect '
             'changes when the scenario changes. Counts compare the same seeds. '
             'The caller supplies the build and scenario identities. The results do not contain their hashes.', '']
    for name, a in sorted(before.items()):
        rows = [a] + [v[name] for v in variants]
        lines.extend([f'## {cell(name)}', '', '| Score | Baseline | Engine only | Scenario only | Both |',
                      '|---|---:|---:|---:|---:|'])
        metrics = [('Final', 'fidelity'), ('Uncapped', 'weighted_fidelity')]
        for label, key in metrics:
            lines.append(f'| {label} | ' + ' | '.join(f'{r[key]:.2f}' for r in rows) + ' |')
        lines.extend(['', '| Score | Effect | Mean | Median | Better / tied / worse |',
                      '|---|---|---:|---:|---:|'])
        for label, key in metrics:
            values = [[s[key] for s in r['run_scores']] for r in rows]
            for title, weights in [
                ('Engine on original scenario', (-1, 1, 0, 0)),
                ('Engine on revised scenario', (0, 0, -1, 1)),
                ('Scenario on original engine', (-1, 0, 1, 0)),
                ('Scenario on revised engine', (0, -1, 0, 1)),
                ('Interaction', (1, -1, -1, 1)),
                ('Combined change', (-1, 0, 0, 1)),
            ]:
                changes = [sum(x * w for x, w in zip(run, weights)) for run in zip(*values)]
                up, down = sum(x > 1e-6 for x in changes), sum(x < -1e-6 for x in changes)
                counts = f'{up} / {len(changes)-up-down} / {down}' if title != 'Interaction' else '—'
                lines.append(f'| {label} | {title} | {mean(changes):+.2f} | '
                             f'{median(changes):+.2f} | {counts} |')
        lines.append('')
    return '\n'.join(lines)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('baseline', 'engine', 'scenario', 'both'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    try:
        print(attribution(*(json.loads(path.read_text(encoding='utf-8')) for path in vars(args).values())))
    except (OSError, KeyError, TypeError, ValueError) as exc:
        parser.error(str(exc))
