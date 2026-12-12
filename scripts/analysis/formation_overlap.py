#!/usr/bin/env python3
"""Compare parent rectangles, recorded cells and estimated occupied cores on every selected tick.

Record with BSIM_SNAP_OUTLINE=1 and --snap-every equal to the simulation tick.
Times are elapsed seconds. Each pair is split when its class or relief status changes.
Area is summed over cell intersections. If cells of one body overlap each other,
this can double count ground and give fractions over 100%. The core estimate
shrinks loose cells to their men's area, as in lattice.rs loose_core. It is a
geometric diagnostic. Only the engine checks collision rules and exemptions.
"""
import argparse
from collections import namedtuple
import json
import math
from pathlib import Path

if __package__:
    from . import realism_audit as ra
else:
    import realism_audit as ra


GEOMETRIES = ('parent', 'cells', 'core')
TOLERANCE = 0.25
Body = namedtuple('Body', 'element category parent cells core left right')


def finite(x):
    return type(x) in (int, float) and math.isfinite(x)


def rectangle(values):
    if (not isinstance(values, (tuple, list)) or len(values) != 5
            or not all(map(finite, values)) or min(values[3:]) <= 0):
        raise ValueError(f'invalid rectangle {values!r}')
    return ra.box(*values)


def shape(boxes):
    """Conservative world-axis bounds, including cells beyond the fitted parent."""
    x0 = y0 = math.inf
    x1 = y1 = -math.inf
    area = 0.0
    for x, y, fx, fy, rx, ry, w, d in boxes:
        dx, dy = abs(rx)*w + abs(fx)*d, abs(ry)*w + abs(fy)*d
        x0, x1 = min(x0, x-dx), max(x1, x+dx)
        y0, y1 = min(y0, y-dy), max(y1, y+dy)
        area += 4*w*d
    return boxes, area, (x0, x1, y0, y1)


def body(e):
    if not isinstance(e.get('cl'), list) or not e['cl']:
        raise ValueError(f"missing cl for element {e['i']}, record with BSIM_SNAP_OUTLINE=1")
    parent = shape([rectangle([e[k] for k in ('x', 'y', 'f', 'w', 'd')])])
    cells = shape([rectangle(c) for c in e['cl']])
    kind = ra.kind(e)
    cls = 'fleeing' if e['st'] in ra.FLEE else kind if kind in ('solid', 'loose') else 'other'
    core = cells
    if kind == 'loose':
        form = ra.FORMS[e['fm']]
        need = e['m'] * form['elem_w'] * form['elem_d'] / len(e['cl'])
        cores = []
        for x, y, f, w, d in e['cl']:
            scale = min(1.0, max(0.05, math.sqrt(need / max(w*d, 1e-3))))
            cores.append(ra.box(x, y, f, w*scale, d*scale))
        core = shape(cores)
    left, right, _, _ = parent[2]
    x0, x1, _, _ = cells[2]
    return Body(e, cls, parent, cells, core, min(left, x0), max(right, x1))


def measure(a, b):
    """Sum intersections and take the largest positive penetration (-signed gap)."""
    boxes, area, (l, r, t, u) = a
    others, other_area, (x0, x1, y0, y1) = b
    if l >= x1 or r <= x0 or t >= y1 or u <= y0:
        return 0.0, 0.0, 0.0
    total = peak = 0.0
    for p in boxes:
        for q in others:
            if abs(p[0]-q[0]) + abs(p[1]-q[1]) > 2*(p[6]+p[7]+q[6]+q[7]):
                continue
            depth = -ra.sgap(p, q)
            if depth > 1e-9:  # exact contact can acquire round-off under rotation
                total += ra.area_common(p, q)
                peak = max(peak, depth)
    return total, peak, 100 * total / min(area, other_area)


def empty():
    return dict(peak_m2=0.0, peak_m=0.0, peak_pct=0.0, first_s=None, worst_s=None,
                ticks=0, above=0, longest=0)


def observe(stats, measurement, t, step):
    area, depth, pct = measurement
    if area <= 0:
        return
    stats['ticks'] += 1
    if stats['first_s'] is None:
        stats['first_s'] = t
    if area > stats['peak_m2']:
        stats.update(peak_m2=area, worst_s=t)
    stats['peak_m'] = max(stats['peak_m'], depth)
    stats['peak_pct'] = max(stats['peak_pct'], pct)
    if depth > TOLERANCE:
        stats['above'] += 1
        stats['_run'] = stats['_run'] + 1 if stats.get('_last') == t-step else 1
        stats['_last'] = t
        stats['longest'] = max(stats['longest'], stats['_run'])


def sample(rows, elements, t, step):
    seen, bodies = set(), []
    for e in elements:
        if type(e.get('i')) is not int or e['i'] in seen:
            raise ValueError(f'invalid or duplicate element ID at {t} s')
        seen.add(e['i'])
        if not finite(e.get('m')) or e['m'] < 0:
            raise ValueError(f"invalid strength for {e['i']}")
        if e['m'] > 0:
            bodies.append(body(e))
    # Sweep the union of parent and cell extents. A deformed line can turn
    # into a neighbour while its fitted rectangle is still well clear.
    bodies.sort(key=lambda b: b.left)
    for i, a in enumerate(bodies):
        for j in range(i+1, len(bodies)):
            b = bodies[j]
            if b.left >= a.right:
                break
            p, q = (a, b) if a.element['i'] < b.element['i'] else (b, a)
            parent = measure(p.parent, q.parent)
            cells = measure(p.cells, q.cells)
            if not parent[0] and not cells[0]:
                continue
            core = cells if p.core is p.cells and q.core is q.cells else measure(p.core, q.core)
            x, y = p.element, q.element
            ids = (x['i'], y['i'])
            friendly, relief = x['s'] == y['s'], bool(x.get('pl') or y.get('pl'))
            key = ids, p.category, q.category, friendly, relief
            if key not in rows:
                rows[key] = dict(ids=list(ids), classes=[p.category, q.category], friendly=friendly,
                                 relief=relief, **{k: empty() for k in GEOMETRIES})
            for k, m in zip(GEOMETRIES, (parent, cells, core)):
                observe(rows[key][k], m, t, step)


def summarize(pairs):
    """Class counts are pair-ticks. Peaks and longest runs belong to individual pairs."""
    classes = {}
    for row in pairs:
        names = sorted(row['classes'])
        key = (*names, row['friendly'], row['relief'])
        if key not in classes:
            classes[key] = dict(classes=names, friendly=row['friendly'], relief=row['relief'],
                                pairs=0, **{k: empty() for k in GEOMETRIES})
        group = classes[key]
        group['pairs'] += 1
        for k in GEOMETRIES:
            src, dst = row[k], group[k]
            src.pop('_last', None)
            src.pop('_run', None)
            for name in ('ticks', 'above'):
                dst[name] += src[name]
            for name in ('peak_m', 'peak_pct', 'longest'):
                dst[name] = max(dst[name], src[name])
            if src['ticks']:
                if dst['first_s'] is None or src['first_s'] < dst['first_s']:
                    dst['first_s'] = src['first_s']
                if (src['peak_m2'] > dst['peak_m2'] or
                        src['peak_m2'] == dst['peak_m2'] and src['worst_s'] < dst['worst_s']):
                    dst.update(peak_m2=src['peak_m2'], worst_s=src['worst_s'], worst_ids=row['ids'])
    return [classes[key] for key in sorted(classes)]


def window(lines, start, end, step):
    """Read a gapless, inclusive elapsed-time window of CLI snapshot JSON lines."""
    if (any(type(v) is not int for v in (start, end, step)) or step < 1
            or start < 0 or start > end or (end-start) % step):
        raise ValueError('require integer 0 <= start <= end and positive step dividing the interval')
    expected = start
    for line in lines:
        snap = json.loads(line)
        if snap.get('type') != 'snap':
            continue
        t = snap.get('t')
        if not finite(t):
            raise ValueError('invalid snapshot time')
        if t < start or t > end:
            continue
        if t != expected:
            raise ValueError(f'expected snapshot at {expected} s, got {t} s')
        if not isinstance(snap.get('els'), list):
            raise ValueError(f'missing els at {t} s')
        yield expected, snap['els']
        expected += step
    if expected <= end:
        raise ValueError(f'missing snapshot at {expected} s')


def compression_audit(lines, start, end, step=2):
    """Count one observation per formed multi-cell unit per sample, even if many cells overlap."""
    observed = above = deep = 0
    peak, worst = 0.0, None
    for t, elements in window(lines, start, end, step):
        seen = set()
        for e in elements:
            i = e['i']
            if type(i) is not int or i in seen or not finite(e['m']) or e['m'] < 0:
                raise ValueError(f'invalid element {i} at {t} s')
            seen.add(i)
            if ra.kind(e) != 'solid' or e['fm'] in ra.ALL_ROUND:
                continue
            if not isinstance(e.get('cl'), list) or not e['cl']:
                raise ValueError(f'missing cl for {i}, record with BSIM_SNAP_OUTLINE=1')
            boxes = [rectangle(c) for c in e['cl']]
            if len(boxes) < 2:
                continue
            observed += 1
            depth = 0.0
            for j, a in enumerate(boxes):
                for b in boxes[j+1:]:
                    if abs(a[0]-b[0])+abs(a[1]-b[1]) > 2*(a[6]+a[7]+b[6]+b[7]):
                        continue
                    depth = max(depth, -ra.sgap(a,b))
            if depth > peak:
                peak, worst = depth, dict(unit=i, seconds=t)
            above += depth > TOLERANCE
            deep += depth > 2.0
    return dict(start=start, end=end, step=step, eligible=observed, above_025m=above, above_2m=deep,
                fraction=above/observed if observed else None, peak_m=peak, worst=worst)


def audit(lines, start, end, step=2):
    rows = {}
    for t, elements in window(lines, start, end, step):
        sample(rows, elements, t, step)
    pairs = [rows[key] for key in sorted(rows)]
    return dict(frames=(end-start)//step+1, start=start, end=end, step=step,
                pairs=pairs, classes=summarize(pairs))


def report(result):
    print(f"Snapshots checked {result['frames']} at {result['step']} s intervals. Only pairs with a positive intersection appear.")
    print("Cells include loose spacing. Core estimates compressed loose cells. Neither proves a rule violation.")
    print("Peaks are independent. First and worst show first overlap and maximum area in elapsed seconds.")
    print("Counts are pair-ticks. Above and Longest count penetration >0.25 m, Longest for one pair.")
    print("Pair and class                           Geometry    Peak m²   Depth m    Peak %   First   Worst   Ticks   Above Longest")
    for row in result['classes'] + result['pairs']:
        label = '/'.join(row['classes'])
        if 'ids' in row:
            label = '/'.join(map(str, row['ids'])) + ' ' + label
        label += ' friend' if row['friendly'] else ' enemy'
        if row['relief']:
            label += ' relief'
        for k in GEOMETRIES:
            m = row[k]
            if k == 'core' and 'loose' not in row['classes']:
                continue
            first, worst = (m[v] if m[v] is not None else '-' for v in ('first_s', 'worst_s'))
            print(f"{label:<40} {k:<8} {m['peak_m2']:10.3f} {m['peak_m']:9.3f} {m['peak_pct']:9.2f}"
                  f" {first:>7} {worst:>7} {m['ticks']:7} {m['above']:7} {m['longest']:7}")


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--snap', type=Path, required=True)
    parser.add_argument('--start', type=int, required=True)
    parser.add_argument('--end', type=int, required=True)
    parser.add_argument('--step', type=int, default=2)
    parser.add_argument('--json', action='store_true')
    parser.add_argument('--internal', action='store_true',
                        help='report within-unit compression as JSON, normalized by eligible unit samples')
    args = parser.parse_args()
    try:
        with args.snap.open(encoding='utf-8') as stream:
            check = compression_audit if args.internal else audit
            result = check(stream, args.start, args.end, args.step)
        if args.json or args.internal:
            print(json.dumps(result, indent=2))
        else:
            report(result)
    except (OSError, ValueError, TypeError, KeyError) as exc:
        parser.error(str(exc))
