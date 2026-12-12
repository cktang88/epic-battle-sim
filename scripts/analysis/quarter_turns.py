#!/usr/bin/env python3
"""Extract stationary quarter turns from BSIM_SNAP_OUTLINE=1 recordings as JSON.

Compare adjacent samples of deep, multi-cell units with an unchanged center,
swapped dimensions and a 90° change of facing. This detects geometry at snap
precision. The maneuver itself and any intervening movement are unobserved.
Each run is independent. The transposed flag requires every cell to keep its
center, swap width and depth and turn with its unit. Peak penetration is
the maximum within-unit SAT depth in metres. Use --step for gap detection.
"""
import argparse
from datetime import datetime, timedelta
from itertools import combinations
import json
from pathlib import Path

if __package__:
    from .formation_overlap import finite, rectangle
    from .realism_audit import FLEE, sgap
else:
    from formation_overlap import finite, rectangle
    from realism_audit import FLEE, sgap


def measure(e, t, clock):
    boxes = [rectangle(cell) for cell in e['cl']]
    depth = max((-sgap(a, b) for a, b in combinations(boxes, 2)), default=0)
    return dict(t=t, clock=clock, i=e['i'], name=e['n'], a=e['a'],
                x=e['x'], y=e['y'], f=e['f'], w=e['w'], d=e['d'], cl=e['cl'],
                peak_m=depth if depth > 1e-9 else 0.0)


def transposed(before, after, angle):
    # Compare multisets at CLI precision. A left turn can reverse cell order.
    expected = sorted((x, y, (round(f*10)+angle) % 3600, d, w) for x, y, f, w, d in before)
    actual = sorted((x, y, round(f*10) % 3600, w, d) for x, y, f, w, d in after)
    return expected == actual


def extract(lines, units=(), step=None, start=None):
    previous, last, last_clock = {}, None, None
    count = 0
    for line in lines:
        snap = json.loads(line)
        if snap.get('type') != 'snap':
            continue
        t, clock = snap['t'], snap['clock']
        if not finite(t) or t < 0 or (last is not None and t <= last):
            raise ValueError(f'invalid or out-of-order time {t}')
        if last is not None and step is not None and t-last != step:
            raise ValueError(f'expected {step} s between samples at {last} and {t}')
        if start:
            precise = start + timedelta(seconds=t)
            if precise.strftime('%H:%M') != clock:
                raise ValueError(f'start clock inconsistent with {clock} at {t} s')
            clock = precise.time().isoformat()
        current = {}
        for b in snap['els']:
            i = b['i']
            if units and i not in units:
                continue
            if i in current:
                raise ValueError(f'duplicate element {i} at {t} s')
            if not b.get('cl'):
                raise ValueError(f'missing cl for {i}, record with BSIM_SNAP_OUTLINE=1')
            current[i] = b
            a = previous.get(i)
            if not a or len(a['cl']) < 2 or a['d'] <= a['w']:
                continue
            if any(e['st'] in FLEE or e['m'] <= 0 for e in (a, b)):
                continue
            if (a['x'], a['y'], a['d'], a['w']) != (b['x'], b['y'], b['w'], b['d']):
                continue
            angle = (round(b['f']*10) - round(a['f']*10) + 1800) % 3600 - 1800
            if abs(angle) == 900:
                yield dict(pre=measure(a, last, last_clock), post=measure(b, t, clock),
                           transposed=transposed(a['cl'], b['cl'], angle))
        previous, last, last_clock = current, t, clock
        count += 1
    if count < 2:
        raise ValueError('need at least two snapshots')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('snaps', nargs='+', type=Path)
    parser.add_argument('--unit', action='append', type=int, help='element ID, repeatable')
    parser.add_argument('--step', type=float, help='require this many seconds between samples')
    parser.add_argument('--start-clock', help='deployment HH:MM:SS for precise local times')
    args = parser.parse_args()
    results = []
    try:
        start = datetime.strptime(args.start_clock, '%H:%M:%S') if args.start_clock else None
        for path in args.snaps:
            with path.open(encoding='utf-8') as lines:
                turns = list(extract(lines, args.unit, args.step, start))
                results.append(dict(snap=str(path), turns=turns))
        print(json.dumps(results, allow_nan=False))
    except (KeyError, OSError, TypeError, ValueError) as error:
        parser.error(str(error))


if __name__ == '__main__':
    main()
