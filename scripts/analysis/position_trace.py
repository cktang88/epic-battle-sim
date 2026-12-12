#!/usr/bin/env python3
"""Compare historical command positions with a battlesim run --snap record as CSV.

Example: python3 scripts/analysis/position_trace.py scenarios/cowpens.json \
    --snap cowpens.jsonl --every 60 > cowpens.csv

Coordinates are metres east and south. Differences are simulation minus reference.
distance_m always measures the map gap. map_role distinguishes an absolute
location from a diagnostic point retained for a spatial relation, setup or
an estimate. relation_kind names the spatial constraint, if any. Use battlesim
eval for credit and reference availability. A disposition requires fighters
even when the map shows a position for fugitives.
By default each row comes from a scenario checkpoint. Optional straight lines
between consecutive positions of the same subject are estimates, labelled
inferred and diagnostic. These rows never affect evaluation. The comparison
stops at the recording boundaries and never crosses a missing position or
a recorded switch between fighting bodies and fugitives. Use --snap-every 60
when recording to match the evaluation cadence. Coarser samples may hide a rout.
For older snapshots, element states identify which bodies supply the centre.
Rounded coordinates and headcounts approximate any unrecorded centroid.
Comparisons without a recorded leader position stay blank.
"""
import argparse
from bisect import bisect_left, bisect_right
from collections import Counter, defaultdict, namedtuple
import csv
import json
import math
from pathlib import Path
import sys


Sample = namedtuple('Sample', ['point', 'formed'])


def seconds(clock):
    parts = clock.split(':')
    if len(parts) > 3:
        raise ValueError(f'expected HH:MM or HH:MM:SS, got {clock!r}')
    h, m, s = map(float, parts + ['0'] * (3 - len(parts)))
    if not (math.isfinite(h) and h >= 0 and 0 <= m < 60 and 0 <= s < 60):
        raise ValueError(f'invalid clock time {clock!r}')
    return h * 3600 + m * 60 + s


def clock_string(t):
    h, rest = divmod(t, 3600)
    m, s = divmod(rest, 60)
    return f'{int(h):02}:{int(m):02}:{s:06.3f}'.rstrip('0').rstrip('.')


def observations(scenario, command):
    start = seconds(scenario.get('start', '06:00'))
    tracks = defaultdict(list)
    for check in scenario.get('checkpoints', []):
        kind = check['kind']
        if kind not in ('disposition', 'position') or check.get('pos') is None:
            continue
        if command is not None and check['command'] != command:
            continue
        key = (check['command'], 'leader' if check.get('leader') else 'command')
        t = seconds(check['at']) - start
        tracks[key].append((t, check['id'], check.get('aspect') or kind, check['pos']))
    if not tracks:
        raise ValueError('no matching position checkpoints')
    return start, tracks


def members(commands):
    """Include direct elements and all subordinate commands, as in World::record."""
    result = {}

    def visit(node):
        ids = {node['id']}
        for child in node.get('children', []):
            ids.update(visit(child))
        result[node['id']] = ids
        return ids

    for root in commands:
        visit(root)
    return result


def command_sample(info, elements, ids):
    point = info.get('cmd_pos')
    formed = info.get('cmd_formed')
    # An explicit null is an absence. Keep current recordings authoritative.
    if 'cmd_pos' in info and (point is None or formed is not None):
        return point, formed

    # Legacy recordings may have the unrounded centroid without the basis
    # flag. Recover the basis from the same bodies used for the approximation.
    active = [e for e in elements if e['c'] in ids and e['m'] > 0
              and e['st'] not in ('Surrendered', 'Gone')]
    fighting = [e for e in active if e['st'] not in ('Routing', 'Broken')]
    bodies = fighting or active
    if bodies and formed is None:
        formed = bool(fighting)
    if bodies and 'cmd_pos' not in info:
        total = sum(e['m'] for e in bodies)
        point = tuple(sum(e[k] * e['m'] for e in bodies) / total for k in ('x', 'y'))
    return point, formed


def read_samples(lines, groups, tracks):
    times = []
    series = {key: [] for key in tracks}
    for line in lines:
        snap = json.loads(line)
        if snap['type'] != 'snap':
            continue
        t = snap['t']
        if times and t < times[-1]:
            raise ValueError('snapshots are out of time order')
        # Older CLI recordings can repeat the final sample.
        duplicate = bool(times) and t == times[-1]
        if not duplicate:
            times.append(t)
        for (command, subject), values in series.items():
            info = snap.get('cmds', {}).get(command, {})
            if subject == 'leader':
                point, formed = info.get('leader_pos'), None
            else:
                point, formed = command_sample(info, snap.get('els', ()), groups[command])
            if isinstance(point, dict):
                point = point['x'], point['y']
            if duplicate:
                values.pop()
            values.append(Sample(point, formed))
    if not times:
        raise ValueError('no snapshots found')
    return times, series


def lerp(a, b, f):
    return tuple(x + f * (y - x) for x, y in zip(a, b))


def continuous(values, lo, hi):
    """Require a position at each sample and a consistent centroid basis."""
    basis = values[lo].formed
    return all(s.point is not None and s.formed == basis for s in values[lo:hi + 1])


def sample(times, values, t):
    i = bisect_left(times, t)
    if i == len(times) or t < times[0]:
        return 'outside_recording', None
    if times[i] == t:
        point = values[i].point
        return ('snapshot', point) if point is not None else ('missing', None)
    if not continuous(values, i - 1, i):
        return 'missing', None
    f = (t - times[i - 1]) / (times[i] - times[i - 1])
    return 'interpolated', lerp(values[i - 1].point, values[i].point, f)


def comparisons(anchors, times, values, every, midpoints):
    """Do not draw a segment through missing samples or ambiguous endpoint times."""
    anchors.sort()
    seen = Counter(t for t, *_ in anchors)
    for i, (t, ident, aspect, pos) in enumerate(anchors):
        yield t, 'checkpoint', aspect, ident, ident, pos
        if not (every or midpoints) or i + 1 == len(anchors):
            continue
        end, other, _, dest = anchors[i + 1]
        if seen[t] != 1 or seen[end] != 1 or t < times[0] or end > times[-1]:
            continue
        lo, hi = bisect_right(times, t) - 1, bisect_left(times, end)
        if not continuous(values, lo, hi):
            continue
        offsets = [(end - t) * 0.5] if midpoints else range(every, math.ceil(end - t), every)
        for offset in offsets:
            yield t + offset, 'inferred', 'diagnostic', ident, other, lerp(pos, dest, offset / (end - t))


def trace(scenario, lines, output, *, command=None, every=None, midpoints=False):
    start, tracks = observations(scenario, command)
    relations = {c['id']: c['relation']['kind'] for c in scenario['checkpoints'] if c.get('relation')}
    times, series = read_samples(lines, members(scenario['oob']), tracks)
    writer = csv.writer(output, lineterminator='\n')
    writer.writerow(['battle', 'command', 'subject', 'elapsed_s', 'clock', 'reference',
                     'aspect', 'from_id', 'to_id', 'reference_x_m', 'reference_y_m',
                     'sim_sample', 'sim_x_m', 'sim_y_m', 'dx_m', 'dy_m', 'distance_m',
                     'map_role', 'relation_kind', 'centroid_basis'])
    for key, anchors in sorted(tracks.items()):
        values = series[key]
        for t, ref, aspect, a, b, pos in comparisons(anchors, times, values, every, midpoints):
            status, point = sample(times, values, t)
            relation = relations.get(a) if ref == 'checkpoint' else None
            if ref == 'inferred':
                role = 'estimate'
            elif aspect == 'setup':
                role = 'setup'
            else:
                role = 'diagnostic' if relation else 'absolute'
            basis = 'missing'
            measurement = [None] * 5
            if point is not None:
                # Interpolation requires the same basis at both bracketing samples.
                formed = values[bisect_left(times, t)].formed
                basis = 'leader' if key[1] == 'leader' else {True: 'fighting', False: 'fugitives', None: 'unknown'}[formed]
                dx, dy = point[0] - pos[0], point[1] - pos[1]
                measurement = [*point, dx, dy, math.hypot(dx, dy)]
            writer.writerow([scenario['name'], *key, t, clock_string(start + t),
                             ref, aspect, a, b, *pos, status, *measurement, role, relation, basis])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('scenario', type=Path)
    parser.add_argument('--snap', type=Path, required=True, help='JSONL from battlesim run --snap')
    parser.add_argument('--cmd', help='limit to one command ID')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--midpoints', action='store_true', help='add one estimate per supported interval')
    mode.add_argument('--every', type=int, metavar='SECONDS', help='add estimates at this interval from each anchor')
    args = parser.parse_args()
    if args.every is not None and args.every <= 0:
        parser.error('--every must be positive')
    try:
        scenario = json.loads(args.scenario.read_text(encoding='utf-8'))
        with args.snap.open(encoding='utf-8') as source:
            trace(scenario, source, sys.stdout, command=args.cmd, every=args.every, midpoints=args.midpoints)
    except (OSError, ValueError, KeyError) as exc:
        parser.error(str(exc))


if __name__ == '__main__':
    main()
