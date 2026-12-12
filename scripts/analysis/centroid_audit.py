#!/usr/bin/env python3
"""Rank apparent command movement against individual movements in a CLI --snap recording.

The diagnostic compares consecutive snapshots, including subordinate commands.
The largest subunit displacement uses all element IDs with positions at both
ends, including fugitives. Entered and left describe the fighting population.
Changes in membership, headcounts and rounding can move a command centre.
When no fighters remain, the recorded centre can instead follow fugitives.
"""
import argparse
from collections import namedtuple
import heapq
import json
import math
from pathlib import Path

if __package__:
    from . import position_trace as trace
else:
    import position_trace as trace


Frame = namedtuple('Frame', 'time centre positions fighting')


def point(value):
    if isinstance(value, dict):
        value = value.get('x'), value.get('y')
    if (isinstance(value, (list, tuple)) and len(value) == 2
            and all(type(v) in (int, float) and math.isfinite(v) for v in value)):
        return tuple(value)
    return None


def frames(lines, command, members):
    """Keep the last copy of a repeated timestamp, as in position_trace."""
    pending = None
    for line in lines:
        snap = json.loads(line)
        if snap['type'] != 'snap':
            continue
        t = snap['t']
        if type(t) not in (int, float) or not math.isfinite(t) or t < 0:
            raise ValueError('invalid snapshot time')
        if pending is not None:
            if t < pending.time:
                raise ValueError('snapshots are out of time order')
            if t > pending.time:
                yield pending

        elements = [e for e in snap.get('els') or () if e and e.get('c') in members]
        positions, fighting, seen = {}, set(), set()
        for e in elements:
            ident = e.get('i')
            if ident is None:
                continue
            if ident in seen:
                raise ValueError(f'duplicate element ID {ident} at {t} s')
            seen.add(ident)
            xy = point(e)
            if xy is not None:
                positions[ident] = xy
            if e['m'] > 0 and e['st'] not in ('Routing', 'Broken', 'Surrendered', 'Gone'):
                fighting.add(ident)

        info = (snap.get('cmds') or {}).get(command, {})
        centre = point(info.get('cmd_pos')) if info is not None else None
        # Only reconstruct a legacy centre from a complete set of locations.
        # A recorded null is authoritative, even if the elements remain visible.
        if info is not None and 'cmd_pos' not in info and len(positions) == len(elements):
            centre, _ = trace.command_sample(info, elements, members)
        pending = Frame(t, centre, positions, fighting)
    if pending is None:
        raise ValueError('no snapshots found')
    yield pending


def intervals(samples):
    previous = None
    for current in samples:
        a, b = previous, current
        previous = current  # Never bridge an unavailable centre.
        if a is None or a.centre is None or b.centre is None:
            continue
        common = a.positions.keys() & b.positions.keys()
        if not common:
            continue
        largest = max(math.dist(a.positions[i], b.positions[i]) for i in common)
        centre = math.dist(a.centre, b.centre)
        yield dict(start_s=a.time, end_s=b.time, centre_m=centre, common=len(common),
                   max_subunit_m=largest, excess_m=centre - largest,
                   entered=sorted(b.fighting - a.fighting), left=sorted(a.fighting - b.fighting))


def audit(scenario, lines, command, top=10):
    """Return the top intervals by signed excess in metres, earliest first on ties."""
    if type(top) is not int or top < 1:
        raise ValueError('top must be positive')
    groups = trace.members(scenario['oob'])
    if command not in groups:
        raise ValueError(f'unknown command {command}')
    samples = frames(lines, command, groups[command])
    return heapq.nlargest(top, intervals(samples), key=lambda row: (row['excess_m'], -row['start_s']))


def report(scenario, command, rows):
    start = trace.seconds(scenario.get('start', '06:00'))
    print(f'Centroid diagnostic for {command}, including descendants')
    print('Excess = centre displacement minus the largest movement among subunits seen at both ends (m).')
    print('Entered and left list fighting element IDs. Membership, headcounts and rounding affect the result.')
    print('When no fighters remain the centre can follow fugitives. Their departures are absent from Left.')
    if not rows:
        print('No consecutive centres with matching subunit positions.')
        return
    print('From          To             Centre  Common  Max unit    Excess  Entered  Left')
    for row in rows:
        times = [trace.clock_string(start + row[k]) for k in ('start_s', 'end_s')]
        print(f"{times[0]:<13} {times[1]:<13} {row['centre_m']:8.2f} {row['common']:7} "
              f"{row['max_subunit_m']:9.2f} {row['excess_m']:+9.2f}  {str(row['entered']):<7}  {row['left']}")


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('scenario', type=Path)
    parser.add_argument('--snap', required=True, type=Path)
    parser.add_argument('--cmd', required=True, help='command ID from the scenario')
    parser.add_argument('--top', type=int, default=10)
    parser.add_argument('--json', action='store_true', help='emit rows with elapsed seconds and unrounded distances')
    args = parser.parse_args()
    try:
        scenario = json.loads(args.scenario.read_text(encoding='utf-8'))
        with args.snap.open(encoding='utf-8') as stream:
            rows = audit(scenario, stream, args.cmd, args.top)
        if args.json:
            print(json.dumps(rows, indent=2))
        else:
            report(scenario, args.cmd, rows)
    except (OSError, ValueError, KeyError, TypeError) as exc:
        parser.error(str(exc))
