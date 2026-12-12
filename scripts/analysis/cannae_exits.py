#!/usr/bin/env python3
"""Audit Roman infantry in Cannae --snap JSONL files, one file per seed.

Run python3 scripts/analysis/cannae_exits.py b*.snap
Use --units to inspect the time brackets and last positions of individual exits.
The CLI does not store the seed, so name each file with its seed.

An exit falls between the last sighting and the next snapshot. Unclear
departures include possible pursuers, ambiguous corners and disappearances
too far from any edge. A partial recording can miss later returns.
"""
import argparse
import json
import math
from pathlib import Path
import re

if __package__:
    from .position_trace import clock_string, seconds
else:
    from position_trace import clock_string, seconds


SCENARIO = json.loads((Path(__file__).resolve().parents[2] / 'scenarios/cannae.json').read_text(encoding='utf-8'))
START = seconds(SCENARIO['start'])
ROM = next(i for i, side in enumerate(SCENARIO['sides']) if side['id'] == 'rom')
FOOT = {'rom_inf_r': 'legions', 'rom_inf_c': 'legions', 'rom_inf_l': 'legions', 'rom_vel': 'velites'}


def edge(e, gap):
    """Which single map edge was within a run of the last observed centre?"""
    x, y = e['x'], e['y']
    distances = {'north': y, 'south': SCENARIO['map']['height'] - y,
                 'west': x, 'east': SCENARIO['map']['width'] - x}
    # Fastest run per group in ancient.json, plus the snapshot's position rounding.
    reach = (3.8 if e['c'] == 'rom_vel' else 3.0) * gap + 0.05
    possible = [name for name, distance in distances.items() if distance <= reach]
    return possible[0] if len(possible) == 1 else None


def audit(lines):
    """Keep only the final disappearance of each deployment ID. Pursuers can return."""
    deployed, last, absent, surrendered, destroyed = {}, {}, {}, {}, set()
    previous = broke = finish = None
    max_gap = 0
    commands = {}
    for line in lines:
        row = json.loads(line)
        t = row['t']
        if row['type'] == 'event':
            kind = row['kind']
            if kind == 'end':
                finish = t
            elif kind == 'army_broken' and row['side'] == ROM:
                broke = t
            elif kind == 'surrender':
                count = re.search(r'\((\d+) surrendered\)$', row.get('text', ''))
                surrendered[row['el']] = int(count[1]) if count else None
            elif kind == 'destroyed':
                destroyed.add(row['el'])
            continue
        if row['type'] == 'end':
            if previous is None or t < previous:
                raise ValueError('end record precedes the final snapshot')
            # Parent commands already include their descendants. Sum leaf commands only.
            commands = {c['id']: c for c in row.get('commands', []) if c['id'] in FOOT}
            if broke is None:
                broke = next((s.get('broke') for s in row.get('sides', []) if s['id'] == 'rom'), None)
            continue
        if row['type'] != 'snap':
            continue
        if previous is None and t != 0:
            raise ValueError('need the deployment snapshot to include early exits')
        if not math.isfinite(t) or (previous is not None and t <= previous):
            raise ValueError(f'invalid snapshot time {t}')
        seen = set()
        for e in row['els']:
            if e['s'] != 'rom' or e['c'] not in FOOT:
                continue
            i = e['i']
            if i in seen:
                raise ValueError(f'duplicate element {i} at {t} s')
            seen.add(i)
            if previous is None:
                deployed[i] = int(e['m'])
            elif i not in deployed:
                raise ValueError(f'element {i} missing at deployment')
            last[i] = t, e
            absent.pop(i, None)
        for i in deployed.keys() - seen:
            absent.setdefault(i, t)
        if previous is not None:
            max_gap = max(max_gap, t - previous)
        previous = t
    if not deployed or not max_gap:
        raise ValueError('need Roman infantry at deployment and at least two snapshots')

    units = []
    for i, (lo, e) in last.items():
        hi = absent.get(i)
        unit = dict(group=FOOT[e['c']], start=deployed[i], last=int(e['m']), lo=lo, hi=hi, e=e)
        if i in surrendered or e['st'] == 'Surrendered':
            unit.update(fate='surrender', prisoners=surrendered.get(i))
        elif i in destroyed or e['st'] == 'Gone' or e['m'] <= 0:
            unit.update(fate='gone')
        elif hi is None:
            unit.update(fate='present')
        elif e['a'] in ('Pursuing', 'Charging') or not (side := edge(e, hi - lo)):
            unit.update(fate='unclear')
        else:
            # Exit occurs in (lo, hi]. A break at hi may be simultaneous.
            when = ('unknown' if broke is None else 'before' if hi < broke else
                    'after' if lo >= broke else 'overlap')
            state = ('fleeing' if e['st'] in ('Routing', 'Broken') else
                     'withdraw' if e.get('md') == 'Withdraw' else 'other')
            unit.update(fate='exit', edge=side, when=when, state=state)
        units.append(unit)
    return dict(units=units, last=previous, finished=finish == previous, broke=broke, gap=max_gap,
                commands=commands)


def end_strength(run, group):
    ids = {u['e']['c'] for u in run['units'] if u['group'] == group}
    if not ids or not ids.issubset(run['commands']):
        return None
    fields = ('left', 'dispersed', 'present', 'absent', 'off_field', 'killed', 'wounded', 'captured', 'surrendered')
    commands = [run['commands'][c] for c in sorted(ids)]
    return {k: sum(c[k] for c in commands) for k in fields if all(k in c for c in commands)}


def clock(t):
    return clock_string(START + t) if t is not None else 'unobserved'


def report(path, run, details=False):
    def pair(units, key='last'):
        men = [u[key] for u in units]
        return f"{len(men)}/{sum(men) if None not in men else '?'}"

    status = 'end' if run['finished'] else 'partial'
    print(f"\n{path}  {status} {clock(run['last'])}  break {clock(run['broke'])}  max gap {run['gap']:g}s")
    print('group       deployed      exits   fleeing  withdraw     other  surrender   gone present unclear  north  before/overlap/after')
    for group in ('legions', 'velites'):
        units = [u for u in run['units'] if u['group'] == group]
        exits = [u for u in units if u['fate'] == 'exit']
        states = [pair([u for u in exits if u['state'] == s]) for s in ('fleeing', 'withdraw', 'other')]
        prisoners = pair([u for u in units if u['fate'] == 'surrender'], 'prisoners')
        gone, present, unclear = [sum(u['fate'] == s for u in units) for s in ('gone', 'present', 'unclear')]
        north = sum(u['edge'] == 'north' for u in exits)
        timing = '/'.join(str(sum(u['when'] == s for u in exits)) for s in ('before', 'overlap', 'after'))
        print(f"{group:8} {pair(units, 'start'):>11} {pair(exits):>10} {states[0]:>9} {states[1]:>9} {states[2]:>9}"
              f" {prisoners:>10} {gone:6} {present:7} {unclear:7} {north:6}  {timing if run['broke'] is not None else '-'}")
        if details:
            for u in sorted(exits, key=lambda u: u['hi']):
                e = u['e']
                print(f"  ({clock(u['lo'])}, {clock(u['hi'])}] {u['edge']:5} ({e['x']:.1f},{e['y']:.1f})"
                      f" {u['last']:4} {e['st']}/{e.get('md', '?')} {e['n']}")
    if run['commands']:
        print('Command totals at the end of the recording. Left counts ordered departures. Captured includes surrendered.')
        for group in ('legions', 'velites'):
            totals = end_strength(run, group)
            if totals:
                print(f'{group:8}', ' '.join(f'{key}={value:.1f}' for key, value in totals.items()))
            else:
                print(f'{group:8} incomplete command totals')
    else:
        print('No command totals recorded. Final strength after pursuit is unknown for each infantry group.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('snaps', nargs='+', type=Path)
    parser.add_argument('--units', action='store_true', help='show individual exit intervals and last positions')
    args = parser.parse_args()
    print('Pairs give formations/men. Exits are inferred from final disappearances near a single reachable edge.\n'
          'Exit strength, flight and withdrawal reflect the last sample. Strength can change before crossing '
          'and during off-map pursuit.\nSurrender uses rounded event counts (? if missing). Remaining columns '
          'count formations. Timing compares exit intervals with the Roman break.')
    for path in args.snaps:
        try:
            with path.open(encoding='utf-8') as lines:
                report(path, audit(lines), args.units)
        except (KeyError, OSError, TypeError, ValueError) as error:
            parser.error(f'{path} ({error})')


if __name__ == '__main__':
    main()
