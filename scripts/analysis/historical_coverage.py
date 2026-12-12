#!/usr/bin/env python3
"""Audit historical position evidence in the training scenarios, without simulating.

Run with --json for command IDs, observation times and uncertainty details.
An observation of a parent constrains its centroid. It cannot establish the
individual positions of all commands underneath it. A repeated observation
requires two distinct times, even if several checks describe the same moment.
Post-start setup and leader positions are counted separately from command coverage.
"""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
from statistics import median


def seconds(clock):
    parts = clock.split(':')
    if len(parts) == 2:
        parts.append('0')
    hour, minute, second = parts
    return int(hour) * 3600 + int(minute) * 60 + float(second)


def coverage(scenario):
    start = seconds(scenario.get('start', '06:00'))
    duration = scenario['duration_h'] * 3600
    ancestors = {}
    side_commands = defaultdict(set)

    def visit(commands, parents=(), inherited_side='unknown'):
        for command in commands:
            name = command['id']
            side = command.get('side', inherited_side)
            if command.get('units'):
                ancestors[name] = set(parents)
                side_commands[side].add(name)
            visit(command.get('children', []), (*parents, name), side)

    visit(scenario['oob'])
    times = defaultdict(set)
    observations = []
    checks = Counter()
    post_start_excluded = dict(setup=0, leader=0)
    grades = Counter()
    sigmas, tolerances, implicit, outside = [], [], [], []
    for check in scenario.get('checkpoints', []):
        elapsed = {key: seconds(check[key]) - start for key in ('at', 'from', 'to') if check.get(key)}
        for field, t in elapsed.items():
            if not 0 <= t <= duration:
                outside.append(f"{check['id']}.{field}={check[field]}")
        kind = check['kind']
        if kind not in ('position', 'disposition'):
            continue
        if check.get('aspect') == 'setup' or check.get('leader'):
            category = 'setup' if check.get('aspect') == 'setup' else 'leader'
            checks[category] += 1
            if check.get('pos') is not None and 0 < elapsed['at'] <= duration:
                post_start_excluded[category] += 1
        elif check.get('pos') is None:
            checks['shape_only'] += 1
        elif 0 < elapsed['at'] <= duration:
            checks[kind] += 1
            grade = check.get('grade', 'B')
            grades[grade] += 1
            times[check['command']].add(elapsed['at'])
            # Keep point pass bands separate from disposition standard deviations.
            field = 'pos_sd' if kind == 'disposition' else 'tol'
            point = {k: check.get(k) for k in ('id', 'command', 'at', 'pos', field)}
            observations.append(dict(point, grade=grade, kind=kind))
            if field not in check:
                implicit.append(check['id'])
            elif kind == 'disposition':
                sigmas.append(check[field])
            else:
                tolerances.append(check[field])

    direct = ancestors.keys() & times.keys()
    indirect = {name for name, parents in ancestors.items() if parents & times.keys()} - direct
    uncovered = ancestors.keys() - direct - indirect
    by_side = {
        side: dict(unit_commands=len(ids), direct=len(ids & direct),
                   parent_only=len(ids & indirect), uncovered=len(ids & uncovered))
        for side, ids in side_commands.items()
    }
    moments = sorted(set().union(*times.values()))
    boundaries = [0, *moments, duration]
    return dict(
        unit_commands=len(ancestors), direct=sorted(direct),
        repeated=sorted(name for name in direct if len(times[name]) > 1),
        parent_only=sorted(indirect), uncovered=sorted(uncovered),
        by_side=by_side, post_start_excluded=post_start_excluded,
        checks=dict(checks), grades=dict(grades), observations=observations,
        grading_overrides={k: v for k, v in scenario.get('grading', {}).items() if k != 'note'},
        explicit_pos_sd_m=sorted(sigmas), explicit_tol_m=sorted(tolerances),
        implicit_uncertainty=implicit, outside_run=outside,
        elapsed_seconds={name: sorted(ts) for name, ts in sorted(times.items())},
        moments=len(moments), duration_min=duration / 60,
        last_min=moments[-1] / 60 if moments else None,
        longest_gap_min=max(b - a for a, b in zip(boundaries, boundaries[1:])) / 60,
    )


def report(battles):
    print('Training battles, post-start command positions excluding setup and leader checks')
    print('battle           direct  repeat parent-only none    A/B/C  times last/end min  gap min   SD min/med/max m')
    for battle, row in battles.items():
        direct = f"{len(row['direct'])}/{row['unit_commands']}"
        grades = '/'.join(str(row['grades'].get(g, 0)) for g in 'ABC')
        last = '-' if row['last_min'] is None else f"{row['last_min']:g}"
        span = f"{last}/{row['duration_min']:g}"
        sd = row['explicit_pos_sd_m']
        spread = f'{sd[0]:g}/{median(sd):g}/{sd[-1]:g}' if sd else '-'
        print(f"{battle:16} {direct:>6} {len(row['repeated']):7} {len(row['parent_only']):11}"
              f" {len(row['uncovered']):4} {grades:>8} {row['moments']:6} {span:>12}"
              f" {row['longest_gap_min']:8g} {spread:>18}")
        if row['outside_run']:
            print('  Outside run window  ' + ', '.join(row['outside_run']))
        if row['implicit_uncertainty']:
            print('  Default uncertainty  ' + ', '.join(row['implicit_uncertainty']))
    rows = battles.values()
    print(f"\nAcross {len(battles)} battles, {sum(len(r['direct']) for r in rows)} of "
          f"{sum(r['unit_commands'] for r in rows)} commands containing units have direct positions."
          f" Of these, {sum(len(r['repeated']) for r in rows)} have multiple times.")
    print('Parent-only counts commands covered only by a parent centroid. A/B/C counts observations by grade.')
    print('Gaps are measured between observations and at both ends of each run. SD covers explicit dispositions only.')
    print('\nPost-start positions excluded from coverage and command counts by side')
    print('battle           setup leader   side  direct / parent-only / none')
    for battle, row in battles.items():
        excluded = row['post_start_excluded']
        sides = '   '.join(f"{side}  {counts['direct']}/{counts['parent_only']}/{counts['uncovered']}"
                           for side, counts in row['by_side'].items())
        print(f"{battle:16} {excluded['setup']:5} {excluded['leader']:6}   {sides}")
    print(f"Excluded {sum(r['post_start_excluded']['setup'] for r in rows)} setup and "
          f"{sum(r['post_start_excluded']['leader'] for r in rows)} leader positions after the start.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--json', action='store_true', help='include named commands and checkpoint details')
    args = parser.parse_args()
    scenarios = Path(__file__).resolve().parents[2] / 'scenarios'
    battles = {p.stem: coverage(json.loads(p.read_text(encoding='utf-8')))
               for p in sorted(scenarios.glob('*.json'))}
    if args.json:
        print(json.dumps(battles, indent=2))
    else:
        report(battles)


if __name__ == '__main__':
    main()
