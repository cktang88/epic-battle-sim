#!/usr/bin/env python3
"""Film the closed-line passage fixture on two settings from 4 s CLI snapshots.

The map is rotated so that the two lines approach each other horizontally.
The destination for each unit is the starting centre translated 400 m. This
deliberately does not rely on any goal revisions or arrival labels in the AI.
"""
import argparse
from itertools import combinations
import math
from pathlib import Path

from PIL import Image, ImageDraw

if __package__:
    from . import cowpens_replay as film, movement_review as review, realism_audit as geom
else:
    import cowpens_replay as film
    import movement_review as review
    import realism_audit as geom

CUT = review.Cut('Passing a closed line', 0, 1800, 0, (), 0, 4, 1, '')
COLOURS = ('#12628c', '#955216')


def targets(runs):
    goals = {}
    for i in range(8):
        x = (716.5 if i < 4 else 726.5) + 33 * (i % 4)
        y = 900 if i < 4 else 1300
        name = ('North ' if i < 4 else 'South ') + str(i % 4 + 1)
        for run in runs:
            if any(i not in units or units[i]['n'] != name for units in run.values()):
                raise ValueError(f'missing {name} in the passage fixture')
            if math.dist((x, y), review.position(run[0][i])) > 0.1:
                raise ValueError(f'unexpected deployment for {name}')
        goals[i] = (x, 2200-y)
    return goals


def panel(units, goals):
    # The same scale along both axes, rasterized at three times the output size.
    im = Image.new('RGB', (726*3, 386*3), '#f9f3df')
    draw = ImageDraw.Draw(im)

    def point(x, y):
        return (3*(363 + 1.5*(y-1100)), 3*(193 - 1.5*(x-771)))

    for y in range(900, 1301, 50):
        draw.line([point(655, y), point(887, y)], '#dfdac9', width=3)
    for x in range(671, 872, 50):
        draw.line([point(x, 883), point(x, 1317)], '#dfdac9', width=3)
    draw.line([point(655, 1100), point(887, 1100)], '#928f81', width=4)
    for x, y in goals.values():
        outline = [point(*p) for p in geom.corners(geom.box(x, y, 0, 33, 11.8))]
        draw.polygon(outline, fill='#d1d2c8', outline='#8c9085', width=3)
    furthest, waiting, folded = 0.0, 0, 0
    for i, goal in goals.items():
        e = units[i]
        dist = math.dist(review.position(e), goal)
        furthest = max(furthest, dist)
        waiting += e['a'] == 'Idle' and dist <= math.hypot(33, 11.8) / 2
        boxes = [geom.box(*cell) for cell in e['cl']]
        collision = any(geom.sgap(a,b) < -0.25 for a,b in combinations(boxes,2))
        folded += collision
        for cell in boxes:
            vertices = [point(*p) for p in geom.corners(cell)]
            draw.polygon(vertices, fill='#c42a65' if collision else COLOURS[i//4],
                         outline='#233947', width=2)
            draw.line(vertices[:2], '#fffdfa', width=4)
    return im.reduce(3), waiting, furthest, folded


def frames(runs, goals):
    text = film.label
    for t in range(CUT.start, CUT.end+1, CUT.every):
        im = Image.new('RGB', (film.W, film.H), film.NAVY)
        d = ImageDraw.Draw(im)
        text(d, (32, 31), 'MOVEMENT TEST     /     CLOSED LINES     /     SEED 1', film.GOLD, 17, 'Sans-Bold')
        text(d, (32, 80), 'Can eight units exchange places?', film.IVORY, 39, 'Serif-Bold')
        text(d, (1504, 31), 'Elapsed time     /     4 s per sample', film.MUTED, 17, 'Sans', 'rm')
        text(d, (1504, 80), f'{t//60:02}:{t%60:02}', film.IVORY, 35, 'SansMono-Bold', 'rm')
        for k, run in enumerate(runs):
            x = 32 + k*746
            picture, waiting, furthest, folded = panel(run[t], goals)
            d.rounded_rectangle((x, 126, x+726, 662), 12, '#1b3a4b')
            text(d, (x+17, 155), ('Default march', 'Trial    /    rank spacing')[k], film.IVORY, 22, 'Sans-Bold')
            text(d, (x+705, 155), '50 m grid', film.MUTED, 17, 'Sans', 'rm')
            im.paste(picture, (x, 183))
            text(d, (x+17, 598), f'Settled near destination    {waiting} / 8', film.IVORY, 20, 'Sans-Bold')
            text(d, (x+705, 598), f'Farthest away    {furthest:.1f} m', film.IVORY, 20, 'Sans', 'rm')
            text(d, (x+17, 636), f'Units with overlapping ranks    {folded}', '#ff94b6' if folded else film.MUTED, 19)
        text(d, (32, 701), 'Blue starts on the left. Ochre starts on the right. Both lines are friendly and have no gaps at deployment.', film.IVORY, 22)
        text(d, (32, 749), 'Pink marks a unit with more than 25 cm of internal overlap. The grey slots show the original destinations.', film.MUTED, 20)
        text(d, (32, 789), 'Settled means recorded as Idle within half a unit diagonal (17.5 m) of the assigned centre.', film.MUTED, 20)
        d.line((32, 832, 1504, 832), '#406174', 5)
        d.line((32, 832, 32+1472*t/CUT.end, 832), film.GOLD, 5)
        yield im, 60 if t == CUT.end else 24 if t == 0 else 2 if t <= 480 else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('default', 'trial', 'video'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    runs = [review.read(path, [CUT]) for path in (args.default, args.trial)]
    goals = targets(runs)
    film.encode(args.video, frames(runs, goals))


if __name__ == '__main__':
    main()
