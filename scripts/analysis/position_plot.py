#!/usr/bin/env python3
"""Draw a self-contained SVG from position_trace.py CSV output.

Run position_trace.py with --midpoints or --every to show estimated intervals.
Each command and leader has its own panel, with the same scale on both axes.
Map points and gaps are diagnostics. A relational checkpoint can pass far from
its map point. Use battlesim eval for scoring and observation coverage.
    python3 scripts/analysis/position_plot.py cowpens.csv --cmd militia -o militia.svg
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import csv
from dataclasses import dataclass
import math
from pathlib import Path
import xml.etree.ElementTree as ET


INK, MUTED, LINE = '#172e39', '#52636a', '#d7e1df'
HISTORY, SIM = '#a34017', '#006c68'
WIDTH, HEADER = 1100, 154
LEFT, TOP, RIGHT, BOTTOM = 90, 68, 513, 322
TABLE_LIMIT = 8
MAP_NOTE = 'Map gaps measure straight-line distance to scenario coordinates. A relational check can pass even with a large gap.'
TRACK_NOTE = 'Solid lines join simulation samples. Dotted paths and interpolated points are unscored visual estimates. Missing samples break both tracks.'
MARK_LABELS = {
    'historical': 'Scenario map point',
    'inferred': 'Estimated map point',
    'snapshot': 'Simulation snapshot',
    'interpolated': 'Interpolated simulation',
}


@dataclass
class Point:
    time: float
    clock: str
    source: str
    target: str
    reference: tuple
    status: str
    simulated: tuple | None
    aspect: str
    number: int | None = None


def read_tracks(source, command=None, subject=None):
    tracks = defaultdict(list)
    battles = set()
    for raw in csv.DictReader(source):
        if (command and raw['command'] != command) or (subject and raw['subject'] != subject):
            continue
        battles.add(raw['battle'])
        status = raw['sim_sample']
        if status not in ('snapshot', 'interpolated', 'missing', 'outside_recording'):
            raise ValueError(f'unknown simulation sample {status!r}')
        kind = raw['reference']
        if kind not in ('checkpoint', 'inferred'):
            raise ValueError(f'unknown reference {kind!r}')
        sim = None
        if status in ('snapshot', 'interpolated'):
            sim = float(raw['sim_x_m']), float(raw['sim_y_m'])
        ref = float(raw['reference_x_m']), float(raw['reference_y_m'])
        elapsed = float(raw['elapsed_s'])
        if not all(math.isfinite(x) for x in (elapsed, *ref, *(sim or ()))):
            raise ValueError('positions and time must be finite')
        key = raw['command'], raw['subject']
        tracks[key].append(Point(elapsed, raw['clock'], raw['from_id'], raw['to_id'],
                                 ref, status, sim, raw['aspect'], 0 if kind == 'checkpoint' else None))
    if not tracks:
        raise ValueError('no matching positions')
    if len(battles) != 1:
        raise ValueError('use a single battle per plot')
    for points in tracks.values():
        points.sort(key=lambda p: p.time)
        anchors = [p for p in points if p.number is not None]
        if not anchors:
            raise ValueError('missing historical checkpoints')
        for number, p in enumerate(anchors, start=1):
            p.number = number
    return battles.pop(), tracks


def intervals(points):
    """Only the trace's inferred rows certify continuity between source positions."""
    start = None
    for i, end in enumerate(points):
        if end.number is None:
            continue
        if start is not None and i > start + 1:
            group = points[start:i + 1]
            pair = group[0].source, end.source
            if (all(p.simulated is not None for p in group)
                    and all((p.source, p.target) == pair for p in group[1:-1])
                    and all(a.time < b.time for a, b in zip(group, group[1:]))):
                yield group
        start = i


def node(parent, tag, **attrs):
    return ET.SubElement(parent, tag, {k.replace('_', '-'): str(v) for k, v in attrs.items()})


def text(parent, x, y, label, size=14, color=INK, weight=400, align='start'):
    node(parent, 'text', x=x, y=y, fill=color, font_size=size,
         font_weight=weight, text_anchor=align).text = str(label)


def line(parent, x1, y1, x2, y2, color=LINE, width=1, **attrs):
    return node(parent, 'line', x1=x1, y1=y1, x2=x2, y2=y2,
                stroke=color, stroke_width=width, **attrs)


def marker(parent, x, y, kind, small=False):
    if kind in ('historical', 'inferred'):
        return node(parent, 'circle', cx=x, cy=y, r=3 if small else 8,
                    fill='white', stroke=HISTORY, stroke_width=1.8 if small else 2.7)
    r = 3 if small else 5
    pts = f'{x},{y-r} {x+r},{y} {x},{y+r} {x-r},{y}'
    return node(parent, 'polygon', points=pts, fill=SIM if kind == 'snapshot' else 'white',
                stroke=SIM, stroke_width=1.8)


def axes(panel, points):
    xy = [p.reference for p in points] + [p.simulated for p in points if p.simulated]
    xs, ys = zip(*xy)
    w, h = RIGHT - LEFT, BOTTOM - TOP
    scale = min((w - 76) / max(1, max(xs) - min(xs)), (h - 64) / max(1, max(ys) - min(ys)))
    west = (min(xs) + max(xs) - w / scale) / 2
    north = (min(ys) + max(ys) - h / scale) / 2

    def project(xy):
        return round(LEFT + (xy[0] - west) * scale, 2), round(TOP + (xy[1] - north) * scale, 2)

    # Use a single metre spacing so a square on the map stays square.
    step = 10 ** math.floor(math.log10(58 / scale))
    step *= next(f for f in (1, 2, 5, 10) if f * step * scale >= 58)
    text(panel, RIGHT, 36, f'Grid spacing  {step:g} m', 13, MUTED, 600, 'end')
    node(panel, 'rect', x=LEFT, y=TOP, width=w, height=h, fill='#f8faf8', stroke=LINE)
    for i in range(math.ceil(west / step), math.floor((west + w / scale) / step) + 1):
        x, _ = project((i * step, north))
        line(panel, x, TOP, x, BOTTOM)
        text(panel, x, BOTTOM + 19, f'{i*step:g}', 12, MUTED, align='middle')
    for i in range(math.ceil(north / step), math.floor((north + h / scale) / step) + 1):
        _, y = project((west, i * step))
        line(panel, LEFT, y, RIGHT, y)
        tick = f'{i*step:g}'
        text(panel, LEFT - 10, y + 4, tick, min(12, 59 / len(tick)), MUTED, align='end')
    text(panel, (LEFT + RIGHT) / 2, BOTTOM + 40, 'East (m) →', 13, MUTED, 600, 'middle')
    vertical = node(panel, 'g', transform='translate(34 195) rotate(-90)')
    text(vertical, 0, 0, '← South (m)', 13, MUTED, 600, 'middle')
    return project


def map_labels(panel, labels, additional):
    """Place one key at a shared position, offset from nearby marks and keys."""
    occupied = [(x, y, 9, 9) for x, y, _ in labels]
    occupied.extend((x, y, 4, 4) for x, y in additional)
    for (x, y, color), numbers in labels.items():
        key = ','.join(map(str, numbers))
        width = 10 + 8 * len(key)
        sign = -1 if color == HISTORY else 1
        for radius in (20, 34, 50, 68):
            for dx, dy in ((sign, -1), (sign, 1), (-sign, -1), (-sign, 1), (0, -1), (0, 1)):
                tx, ty = x + dx * (radius + width / 2 - 9), y + dy * radius
                if not (LEFT + width/2 < tx < RIGHT - width/2 and TOP + 10 < ty < BOTTOM - 10):
                    continue
                if any(abs(tx - a) < width / 2 + u + 2 and abs(ty - b) < v + 12 for a, b, u, v in occupied):
                    continue
                occupied.append((tx, ty, width/2, 10))
                line(panel, x, y, tx, ty, color)
                node(panel, 'rect', x=tx-width/2, y=ty-9, width=width, height=18,
                     rx=9 if color == SIM else 3, fill=color)
                text(panel, tx, ty+4, key, 12, 'white', 700, 'middle')
                break
            else:
                continue
            break


def draw_map(panel, points):
    project = axes(panel, points)
    for group in intervals(points):
        for name, color, attr in [('simulation-track', SIM, 'simulated'), ('inferred-track', HISTORY, 'reference')]:
            path = ' '.join(f'{x},{y}' for x, y in (project(getattr(p, attr)) for p in group))
            poly = node(panel, 'polyline', points=path, fill='none', stroke=color, stroke_width=2.3,
                        stroke_linecap='round', stroke_linejoin='round', data_kind=name)
            if name == 'inferred-track':
                poly.set('stroke-dasharray', '1 6')
            label = 'Unscored straight-line estimate' if name == 'inferred-track' else 'Simulation samples'
            node(poly, 'title').text = f'{label} · {group[0].clock} – {group[-1].clock}'
    labels = defaultdict(list)
    estimates, checkpoints = [], []
    for p in points:
        ref = 'historical' if p.number else 'inferred'
        for pos, kind, color in ((p.reference, ref, HISTORY), (p.simulated, p.status, SIM)):
            if pos is None:
                continue
            x, y = project(pos)
            if p.number:
                labels[x, y, color].append(p.number)
                checkpoints.append((p, x, y, pos, kind))
            elif kind != 'inferred' or len(points) <= TABLE_LIMIT:
                # Hundreds of adjacent rings would turn a dotted reference into a solid stripe.
                estimates.append((p, x, y, pos, kind))

    def draw_marks(marks):
        # At a coincident pair the diamond fits inside the ring.
        for p, x, y, pos, kind in sorted(marks, key=lambda v: v[4] in ('snapshot', 'interpolated')):
            shape = marker(panel, x, y, kind, not p.number)
            shape.set('data-kind', kind)
            node(shape, 'title').text = f'{p.clock} · {MARK_LABELS[kind]} · ({pos[0]:.1f}, {pos[1]:.1f}) m'

    draw_marks(estimates)
    map_labels(panel, labels, [(x, y) for _, x, y, _, _ in estimates])
    draw_marks(checkpoints)


def draw_table(panel, points):
    columns = [(555, 'KEY'), (606, 'TIME'), (797, 'MAP POINT'), (941, 'SIMULATION'), (1057, 'MAP GAP')]
    for x, label in columns:
        text(panel, x, 79, label, 12, MUTED, 700, 'start' if x < 700 else 'end')
    line(panel, 551, 90, 1057, 90)
    rows = points if len(points) <= TABLE_LIMIT else [p for p in points if p.number]
    for i, p in enumerate(rows):
        y = 115 + 30*i
        color = INK if p.number else MUTED
        item = node(panel, 'g', data_kind='checkpoint-row' if p.number else 'estimate-row')
        node(item, 'title').text = f'Map point for {p.source}' if p.number else f'Visual estimate between {p.source} and {p.target}'
        if not p.number:
            node(item, 'rect', x=551, y=y-19, width=506, height=28, fill='#f6f6f2')
        identifier = str(p.number) + ('*' if p.aspect == 'setup' else '') if p.number else 'est.'
        text(item, 555, y, identifier, 14, color, 700)
        text(item, 606, y, p.clock, 14, color)
        text(item, 797, y, f'{p.reference[0]:.0f}, {p.reference[1]:.0f}', 14, HISTORY, 600, 'end')
        if p.simulated is None:
            label = 'Outside run' if p.status == 'outside_recording' else 'Missing'
            text(item, 941, y, label, 14, MUTED, 600, 'end')
            text(item, 1057, y, '—', 14, color, align='end')
        else:
            prefix = '≈ ' if p.status == 'interpolated' else ''
            text(item, 941, y, f'{prefix}{p.simulated[0]:.0f}, {p.simulated[1]:.0f}', 14, SIM, 600, 'end')
            text(item, 1057, y, f'{math.dist(p.reference, p.simulated):,.1f} m', 14, color, 600, 'end')
    n = sum(p.number is None for p in points)
    note = 'Coordinates in metres (east, south). Numbers match map labels.'
    if len(points) > TABLE_LIMIT and n:
        note = f'{n} estimates appear only on the map. Coordinates in metres.'
    if any(p.aspect == 'setup' for p in points):
        note += '   * Setup'
    text(panel, 555, max(355, 126 + len(rows)*30), note, 13, MUTED)


def render(source, command=None, subject=None):
    battle, tracks = read_tracks(source, command, subject)
    svg = ET.Element('svg', xmlns='http://www.w3.org/2000/svg', role='img', width=str(WIDTH),
                     attrib={'aria-labelledby': 'title description', 'font-family': 'DejaVu Sans, sans-serif'})
    node(svg, 'title', id='title').text = f'{battle} — scenario map points and simulation samples'
    description = node(svg, 'desc', id='description')
    description.text = (
        'Numbers link scenario map points to simulation samples and table times. '
        f'Each map uses equal east and south scales. {MAP_NOTE} {TRACK_NOTE}')
    node(svg, 'rect', width='100%', height='100%', fill='#f0f3ef')
    text(svg, 35, 30, 'POSITION DIAGNOSTICS', 13, SIM, 700)
    text(svg, 35, 67, battle, min(29, 1440 / max(1, len(battle))), INK, 700)
    for x, kind in [(44, 'historical'), (288, 'snapshot'), (520, 'interpolated')]:
        marker(svg, x, 101, kind)
        text(svg, x+17, 106, MARK_LABELS[kind] + (' (≈)' if kind == 'interpolated' else ''), 14, INK, 600)
    line(svg, 795, 101, 839, 101, HISTORY, 2.5, stroke_dasharray='1 6', stroke_linecap='round')
    text(svg, 852, 106, 'Estimated path (est.)', 14, INK, 600)
    text(svg, 35, 134, MAP_NOTE, 14, MUTED)
    y = HEADER
    for (cmd, kind), points in sorted(tracks.items()):
        description.text += f' {cmd} ({kind}).'
        for p in points:
            if p.number:
                gap = (f'map gap {math.dist(p.reference, p.simulated):.1f} metres'
                       if p.simulated else p.status.replace('_', ' '))
                description.text += f' {p.clock}, {gap}.'
        h = max(380, 151 + 30 * sum(bool(p.number) for p in points))
        panel = node(svg, 'g', transform=f'translate(0 {y})', role='group', aria_label=f'{cmd} {kind}')
        node(panel, 'rect', x=14, y=0, width=1072, height=h, rx=14, fill='white')
        text(panel, 35, 37, cmd, min(22, 445 / max(1, len(cmd))), INK, 700)
        text(panel, 1057, 36, f'{kind.upper()}   /   {points[0].clock} – {points[-1].clock}', 13, MUTED, 600, 'end')
        draw_map(panel, points)
        draw_table(panel, points)
        y += h + 14
    text(svg, 35, y + 12, TRACK_NOTE, 14, MUTED)
    y += 32
    svg.set('height', str(y))
    svg.set('viewBox', f'0 0 {WIDTH} {y}')
    return ET.tostring(svg, encoding='unicode')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('csv', type=Path, help='CSV from position_trace.py')
    parser.add_argument('--cmd', help='restrict to one command ID')
    parser.add_argument('--subject', choices=('command', 'leader'))
    parser.add_argument('-o', '--output', type=Path, help='SVG path (default stdout)')
    args = parser.parse_args()
    try:
        with args.csv.open(encoding='utf-8', newline='') as source:
            svg = render(source, args.cmd, args.subject)
        if args.output:
            args.output.write_text(svg, encoding='utf-8')
        else:
            print(svg)
    except (KeyError, ValueError, OSError, csv.Error) as exc:
        parser.error(str(exc))


if __name__ == '__main__':
    main()
