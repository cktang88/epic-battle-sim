#!/usr/bin/env python3
"""Check Leuctra's frontal exchanges against occupied cells in every two-second snapshot."""
import argparse
import json
from pathlib import Path
from statistics import median

if __package__:
    from . import realism_audit as geom
    from .formation_overlap import rectangle
    from .leuctra_audit import END, SCENARIO
else:
    import realism_audit as geom
    from formation_overlap import rectangle
    from leuctra_audit import END, SCENARIO


STEP = SCENARIO['dt']
PAIRS = {'guard': ('theban_column', 'spartiates'), 'inner': ('theban_column', 'lac_left'),
         'outer': ('sacred_band', 'lac_right')}
SUBJECTS = {cmd for pair in PAIRS.values() for cmd in pair}


def closest(a, b):
    """Minimum signed separating-axis gap and the two local cell indices."""
    left, right = ([rectangle(c) for c in e['cl']] for e in (a, b))
    best = (float('inf'), 0, 0)
    for i, x in enumerate(left):
        for j, y in enumerate(right):
            # The other cell projects at most the sum of its half-extents.
            dx, dy = x[0] - y[0], x[1] - y[1]
            limit = y[6] + y[7] + best[0]
            if (abs(dx*x[2] + dy*x[3]) > x[7] + limit or
                    abs(dx*x[4] + dy*x[5]) > x[6] + limit):
                continue
            best = min(best, (geom.sgap(x, y), i, j))
    return best


def diagnostics(lines):
    """Match a push by tick and names. The lull clock is printed after combat."""
    moves, pauses = {}, set()
    last = None
    for line in lines:
        if line.startswith('give t='):
            head, tail = line.split(' mag ')
            time, names = head[7:].split(' ', 1)
            want, got = tail.split(' want ')[1].split(' share ')[0].split(' got ')
            moves[int(time), names] = float(want), float(got)
        if line.startswith('lull\t'):
            _, t, name, _, left, _ = line.split('\t', 5)
            last = int(t)
            # decide() decrements the timer before the following exchange.
            if float(left) > STEP:
                pauses.add((last + STEP, name))
    if not moves or last is None:
        raise ValueError('expected BSIM_DEBUG_GIVE and BSIM_DEBUG_LULL records')
    return moves, pauses, last


def offset(e):
    """Mean forward offset of the cell centres from the nominal centre."""
    x, y, fx, fy, *_ = geom.obb(e)
    return round(sum((p[0] - x)*fx + (p[1] - y)*fy for p in e['cl']) / len(e['cl']), 2)


def measure(rows, debug=None, at=None):
    counts = {key: dict(nominal=0, exchanges=0, distant_exchanges=0,
                        longest_apart_s=0, box_overlaps=0) for key in PAIRS}
    streak = dict.fromkeys(PAIRS, 0)
    idle = dict.fromkeys(PAIRS, 0)
    gaps = {key: [] for key in PAIRS}
    if debug is not None:
        moves, pauses, log_end = debug
        for result in counts.values():
            result.update(pushes=0, stationary=0, requested_m=0, moved_m=0, pauses=0,
                          unpaused_empty=0, edge=0, over_3m=0, longest_empty_s=0)
    last = -STEP
    end = None
    previous = {}
    for row in rows:
        if row['type'] == 'end':
            end = row['t']
        if row['type'] != 'snap':
            continue
        t = row['t']
        if t != last + STEP or end is not None:
            raise ValueError('record from deployment with --snap-every 2')
        current = {}
        for e in row['els']:
            cmd = e['c']
            if cmd not in SUBJECTS:
                continue
            if cmd in current or not e.get('cl') or 'kw' not in e or 'k' not in e:
                raise ValueError(f'expected one body with BSIM_SNAP_OUTLINE=1 for {cmd} at {t}')
            current[cmd] = e
        if not t and current.keys() != SUBJECTS:
            raise ValueError('expected the five Leuctra formations at deployment')
        for key, (left, right) in PAIRS.items():
            a, b = current.get(left), current.get(right)
            if not a or not b or [b['i'], 0] not in a['k'] or [a['i'], 0] not in b['k'] or not t:
                streak[key] = idle[key] = 0
                continue
            # k and kw describe this tick. Positions and cells are recorded
            # after movement, so compare them with the preceding frame.
            p, q = previous[left], previous[right]
            gap, i, j = closest(p, q)
            box = geom.sgap(geom.obb(p), geom.obb(q))
            width = next((w for foe, _, w in a['kw'] if foe == b['i']), 0)
            result = counts[key]
            result['nominal'] += 1
            result['box_overlaps'] += box < -0.2
            result['exchanges'] += width > 0
            result['distant_exchanges'] += width > 0 and gap > 2.75
            streak[key] = streak[key] + STEP if gap > 5 else 0
            result['longest_apart_s'] = max(streak[key], result['longest_apart_s'])
            if last == at:
                result['sample'] = dict(before_s=last, cells=[i, j], gap_m=round(gap, 2),
                                        box_m=round(box, 2), width_m=round(width, 1),
                                        offsets_m=[offset(p), offset(q)],
                                        headings=[round(e['f'], 1) for e in (p, q)])
            if debug is not None:
                pause = any((t, e['n']) in pauses for e in (a, b))
                result['pauses'] += width == 0 and pause
                empty = width == 0 and not pause and all(e['st'] not in geom.FLEE for e in (p, q))
                idle[key] = idle[key] + STEP if empty else 0
                if empty:
                    gaps[key].append((gap, box))
                    result['unpaused_empty'] += 1
                    result['edge'] += 2.5 <= gap <= 3
                    result['over_3m'] += gap > 3
                    if idle[key] > result['longest_empty_s']:
                        result['longest_empty_s'] = idle[key]
                        result['empty_interval_s'] = [t - idle[key], t]
                move = moves.get((t, f"{b['n']} by {a['n']}"))
                if move:
                    want, got = move
                    result['pushes'] += 1
                    result['stationary'] += got == 0
                    result['requested_m'] += want
                    result['moved_m'] += got
        previous, last = current, t
    if last < 0:
        raise ValueError('no snapshots')
    if debug is not None:
        if log_end != last:
            raise ValueError('diagnostic and replay end times differ')
        for key, result in counts.items():
            if gaps[key]:
                result['empty_median_cell_box_m'] = [round(median(v), 3) for v in zip(*gaps[key])]
            for k in ('requested_m', 'moved_m'):
                result[k] = round(result[k], 3)
    return dict(last=last, partial=end != last or last != END, pairs=counts)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('snap', nargs='+', type=Path)
    parser.add_argument('--at', type=int, help='show geometry at this elapsed second and widths on the next tick')
    parser.add_argument('--debug', action='store_true', help='read companion .debug files for pauses and pushes')
    args = parser.parse_args()
    for path in args.snap:
        try:
            debug = None
            if args.debug:
                with path.with_suffix('.debug').open(encoding='utf-8') as log:
                    debug = diagnostics(log)
            with path.open(encoding='utf-8') as stream:
                result = measure(map(json.loads, stream), debug, args.at)
            print(json.dumps(dict(file=str(path), **result)), flush=True)
        except (OSError, ValueError, KeyError, TypeError) as exc:
            parser.error(f'{path} ({exc})')
