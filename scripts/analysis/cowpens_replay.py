#!/usr/bin/env python3
"""Render a matched pair of Cowpens seed 2 recordings from the CLI, without a browser.

The captions are specific to this recorded experiment. Validate the two traces
before displaying the interpretation. Each advancing frame uses one full tick.
Requires Pillow, NumPy, DejaVu fonts and ffmpeg with libx264.
"""
import argparse
from functools import lru_cache
import json
import math
from pathlib import Path
import subprocess

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
START, LAST, DECISION = 1980, 2760, 2280  # elapsed seconds from 06:45
FPS, RALLY = 20, 2650
W, H = 1536, 864
PW, PH, TOP = 726, 518, 162
SCALE, WEST, NORTH = 0.8, 718, 604
NAVY, IVORY, MUTED, GOLD = '#0e2432', '#faf7ed', '#afc5cd', '#ffd17d'
BLUE, AMBER, RED, OTHER = '#005794', '#a65b00', '#b63232', '#457a7f'
FORMED = (9, 10, 11, 13)
DETACHED = 8
FOCUS = (*FORMED, DETACHED, 12)


@lru_cache(None)
def font(size, face='Sans'):
    return ImageFont.truetype(f'DejaVu{face}.ttf', size)


def label(d, xy, value, color, size=20, face='Sans', anchor='lm'):
    d.text(xy, value, fill=color, font=font(size, face), anchor=anchor)


def point(x, y):
    return (x - WEST) * SCALE, (y - NORTH) * SCALE


def clock(t):
    t = int(t) + 6 * 3600 + 45 * 60
    return f'{t//3600:02d}:{t//60%60:02d}:{t%60:02d}'


def check_geometry(path, t, elements):
    """Reject incomplete recordings before ffmpeg can overwrite an existing video."""
    for e in elements:
        if e['m'] <= 0 or e['st'] in ('Surrendered', 'Gone'):
            continue
        field, size = ('dots', 2) if e['fm'] == 'skirmish' else ('cl', 5)
        pieces = e.get(field)
        if (not isinstance(pieces, list) or not pieces
                or any(not isinstance(p, list) or len(p) != size
                       or not all(type(v) in (int, float) and math.isfinite(v) for v in p)
                       for p in pieces)):
            raise ValueError(
                f"{path} at {clock(t)} ({t:g} s), unit {e['i']} has missing or invalid {field}. "
                "Rebuild the release CLI and record again with BSIM_SNAP_OUTLINE=1 "
                "and --snap-loose-dots using scripts/analysis/record_cowpens.sh."
            )


def snapshots(path, start=START, last=LAST, *, require_geometry=False):
    frames = {}
    with open(path, encoding='utf-8') as src:
        for line in src:
            row = json.loads(line)
            if row['type'] != 'snap':
                continue
            t = row['t']
            if t > last:
                break
            if t >= start:
                if t != int(t) or t in frames:
                    raise ValueError(f'duplicate snapshot at {t}')
                if require_geometry:
                    check_geometry(path, t, row['els'])
                frames[int(t)] = (row['cmds']['howard']['k'], {e['i']: e for e in row['els']}, row['cmds']['howard']['cmd_pos'])
    if list(frames) != list(range(start, last+1, 2)):
        raise ValueError(f'expected uninterrupted 2 s snapshots through {clock(last)}')
    return frames


def verify(pair):
    for t in pair[0]:
        if t < DECISION and pair[0][t] != pair[1][t]:
            raise ValueError(f'controls diverged early at {clock(t)}')
        for i, frames in enumerate(pair):
            order, els, centre = frames[t]
            expected = 'Hold' if t < 2100 else ('Attack' if not i and t >= DECISION else 'Withdraw')
            if order != expected or any(els[k]['c'] != 'howard' for k in FOCUS):
                raise ValueError(f'unexpected replay at {clock(t)} in panel {i+1}')
    revised = pair[1]
    for frames in pair:
        if (frames[RALLY-2][1][12]['st'], frames[RALLY][1][12]['st']) != ('Routing','Rallying'):
            raise ValueError('the recorded rally is absent')
    if round(math.dist(revised[RALLY-2][2], revised[RALLY][2])) != 71:
        raise ValueError('the centre shift differs from the recorded 71 m')
    for k in FOCUS:
        if any(revised[RALLY-2][1][k][a] != revised[RALLY][1][k][a] for a in ('x','y')):
            raise ValueError('observed company movement during the change of membership')
    # The labels refer to the same formations throughout the clip.
    now = pair[0][DECISION-2][1]
    if 'left' not in now[8]['n'] or 'Legion infantry 2' not in now[19]['n']:
        raise ValueError('unexpected company identities')
    if max(abs(now[i]['y'] - 740) for i in FORMED) > 5 or now[8]['y'] < 920:
        raise ValueError('the re-formation does not match the documented recording')


def basemap(scale=SCALE, west=WEST, lines=True):
    def project(x, y):
        return (x-west)*scale, (y-NORTH)*scale
    scene = json.loads((ROOT/'scenarios/cowpens.json').read_text())
    m = scene['map']
    dem = m['dem']
    heights = np.fromfile(ROOT/'scenarios'/dem['file'], dtype='<u2').reshape(dem['ny'], dem['nx'])
    heights = heights * dem['scale'] + dem['offset']
    y, x = np.mgrid[:PH, :PW] / (scale * dem['cell'])
    y, x = y + NORTH / dem['cell'], x + west / dem['cell']
    j, i = y.astype(int), x.astype(int)
    u, v = x-i, y-j
    z = ((1-u)*heights[j,i] + u*heights[j,i+1])*(1-v) + ((1-u)*heights[j+1,i] + u*heights[j+1,i+1])*v
    dy, dx = np.gradient(z)
    shade = np.clip(0.5 + (z-z.mean())/24 + 3*(dx+dy), 0, 1)
    low, high = np.array([182, 201, 183]), np.array([251, 241, 210])
    rgb = low + shade[:,:,None]*(high-low)
    # Line thickness follows the slope to keep 2 m contours legible.
    gap = np.abs((z+1)%2 - 1)
    rgb -= (np.clip(1-gap/(np.hypot(dx, dy)+0.001), 0, 1)*28)[:,:,None]
    im = Image.fromarray(rgb.astype('uint8'))
    d = ImageDraw.Draw(im, 'RGBA')
    road = next(f for f in m['features'] if f['terrain'] == 'road')
    d.line([project(*p) for p in road['pts']], '#8c76554a', width=6)
    d.line([project(*p) for p in road['pts']], '#fffae895', width=3)
    for x in range(600, 1800, 100):
        d.line([project(x, NORTH), project(x, 1500)], '#2036461d')
    for y in range(600, 1500, 100):
        d.line([project(west, y), project(1800, y)], '#2036461d')
    for y, name in ([(740, 'Re-form'), (850, 'Original line')] if lines else []):
        x0, y0 = project(1010, y)
        for x in range(round(x0), round(project(1340,y)[0]), 13):
            d.line((x, y0, x+8, y0), '#17384799', 2)
        label(d, (14, y0), name, '#304b54', 16, 'Sans-Bold')
    d.line((22, PH-25, 22, PH-18, 22+100*scale, PH-18, 22+100*scale, PH-25), NAVY, 3)
    label(d, (65, PH-38), '100 m', NAVY, 16, 'Sans-Bold', 'mm')
    return im


def color(e):
    if e['s'] == 'br':
        return RED
    if e['i'] == DETACHED:
        return AMBER
    return BLUE if e['c'] == 'howard' else OTHER


def draw_units(im, elements, scale, west, north, palette=color):
    """Paint measured cells and moving skirmishers, with no minimum block depth.

    Supersample only each visible body's bounding box. Drawing an inclusive
    polygon at video resolution adds a whole pixel to a two-rank line.
    """
    sub = 8
    for e in elements:
        if e['m'] <= 0 or e['st'] in ('Surrendered', 'Gone'):
            continue
        ink = palette(e)
        opacity = 118 if e['st'] in ('Routing', 'Broken') else 255
        if e['fm'] == 'skirmish':
            if 'dots' not in e:
                raise ValueError('record loose infantry with --snap-loose-dots')
            # These are individual viewer markers, not a continuous front.
            d = ImageDraw.Draw(im, 'RGBA')
            r = max(0.6, 0.45 * scale)
            for x, y in e['dots']:
                x, y = (x-west)*scale, (y-north)*scale
                d.ellipse((x-r, y-r, x+r, y+r), fill=ink+f'{opacity:02x}')
            continue
        if not e.get('cl'):
            raise ValueError('record cell geometry with BSIM_SNAP_OUTLINE=1')
        polygons = []
        for x, y, f, w, depth in e['cl']:
            x, y = (x-west)*scale, (y-north)*scale
            angle = math.radians(f)
            co, si = math.cos(angle), math.sin(angle)
            u, v = w*scale/2, depth*scale/2
            polygons.append([(x + a*co + b*si, y + a*si - b*co)
                             for a, b in [(-u, -v), (u, -v), (u, v), (-u, v)]])
        xs, ys = zip(*(pt for polygon in polygons for pt in polygon))
        left, top = max(0, math.floor(min(xs))), max(0, math.floor(min(ys)))
        right, bottom = min(im.width, math.ceil(max(xs))), min(im.height, math.ceil(max(ys)))
        if right <= left or bottom <= top:
            continue
        mask = Image.new('L', ((right-left)*sub, (bottom-top)*sub))
        draw = ImageDraw.Draw(mask)
        for polygon in polygons:
            draw.polygon([((x-left)*sub-0.5, (y-top)*sub-0.5) for x, y in polygon], fill=opacity)
        im.paste(ink, (left, top, right, bottom), mask.reduce(sub))


def panel(base, frames, t):
    im = base.copy()
    d = ImageDraw.Draw(im, 'RGBA')
    order, els, centre = frames[t]
    for k in (*FOCUS, 19, 27):
        last = None
        for tick in range(max(t-70, START), t+1, 2):
            e = frames[tick][1].get(k)
            if e is None:
                last = None
                continue
            now = point(e['x'], e['y'])
            if last:
                alpha = int(175 * (70-t+tick) / 70)
                d.line([last, now], color(e)+f'{alpha:02x}', 1)
            last = now
    draw_units(im, els.values(), SCALE, WEST, NORTH)
    if 2160 <= t <= 2370:
        for k, name, shift in ((8, 'Virginia left', 36), (19, 'British Legion', -40)):
            e = els.get(k)
            if not e:
                continue
            x, y = point(e['x'], e['y'])
            x2 = min(x+60, PW-150)
            d.line((x+10, y, x2, y+shift), NAVY, 2)
            d.rounded_rectangle((x2-3,y+shift-15,x2+139,y+shift+15), radius=5, fill=NAVY)
            label(d, (x2+68, y+shift), name, IVORY, 16, 'Sans-Bold', 'mm')
    if t == DECISION-2:
        # Show true width and depth at five times the panel scale. On the
        # overview alone, minimum symbol thickness could look like contact.
        d.rounded_rectangle((18,259,318,466), radius=10,fill=IVORY,outline=NAVY,width=2)
        label(d,(168,286),'5× detail   /   recorded cells',NAVY,18,'Sans-Bold','mm')
        label(d,(168,332),'British Legion', RED, 16,'Sans-Bold','mm')
        zoom = 5 * SCALE
        draw_units(im, [els[8], els[19]], zoom, 1302-168/zoom, 934-377/zoom)
        label(d,(168,422),'Virginia left', AMBER,16,'Sans-Bold','mm')
        x,y = point(1301,934)
        d.ellipse((x-24, y-24, x+24, y+24), outline=NAVY, width=3)
        x1,y1 = point(1148,693)
        d.rounded_rectangle((x1-137,y1-16,x1+137,y1+16),radius=6,fill=NAVY)
        label(d,(x1,y1),'Four companies in place',IVORY,18,'Sans-Bold','mm')
    if t == RALLY:
        before = frames[t-2][2]
        a,b = point(*before)
        x,y = point(*centre)
        d.line((a,b,x,y),IVORY,8)
        d.line((a,b,x,y),NAVY,4)
        d.ellipse((a-7,b-7,a+7,b+7),fill=IVORY,outline=NAVY,width=3)
        d.ellipse((x-7,y-7,x+7,y+7),fill=NAVY,outline=IVORY,width=2)
        d.line((x,y,x+40,y),NAVY,2)
        d.rounded_rectangle((x+38,y-18,x+260,y+18),radius=5,fill=NAVY)
        label(d,(x+149,y),f'Centre shift   {math.dist(centre, before):.0f} m',IVORY,18,'Sans-Bold','mm')
    return im


def caption(t):
    if t < 2100:
        return 'Before the withdrawal', 'Four companies hold the crest. Virginia left is still south of the line.'
    if t < 2190:
        return '07:20   /   Howard orders a withdrawal', 'Watch the four blue companies move back together, then turn to face south.'
    if t < DECISION-2:
        return 'The line re-forms', 'Virginia left is still returning. A British company is directly in its path.'
    if t == DECISION-2:
        return 'Two seconds before the order check', 'The order uses formation boxes. It measures a gap of 189 m at the line and only 3 m at Virginia left.'
    if t < 2400:
        return '07:23   /   The orders diverge', 'On the left, the detached company triggers the advance. On the right, the line waits.'
    if t == RALLY:
        return 'Why the centre jumps', 'A distant company rallies. On the right, all six companies stay still while their reported centre moves 71 m.'
    if t < 2580:
        return 'The lines separate', 'The earlier rule sends the line across the crest. Virginia left returns toward the revised line.'
    return 'What the fix leaves open', 'Five companies hold the revised line. The coordinated countercharge Howard described has yet to occur.'


def compose(base, pair, t):
    im = Image.new('RGB', (W,H), NAVY)
    d = ImageDraw.Draw(im)
    label(d, (32,26), 'MOVEMENT REVIEW     /     17 JAN 1781     /     SEED 2', GOLD, 17, 'Sans-Bold')
    label(d, (30,72), 'Cowpens   /   Howard’s withdrawal', IVORY, 38, 'Serif-Bold')
    label(d, (W-32,29), 'PAUSED' if t in (DECISION-2,RALLY,LAST) else '40×   ·   2 s per frame', MUTED, 18, 'Sans', 'rm')
    label(d, (W-32,72), clock(t), IVORY, 37, 'SansMono-Bold', 'rm')
    for j,(name,frames) in enumerate(zip(('A    Any company can trigger', 'B    Only companies in place'),pair)):
        x = 32 + j*746
        d.rounded_rectangle((x,107,x+PW,TOP+8),radius=10,fill='#1b3b4e')
        label(d, (x+18,134), name, IVORY, 22, 'Sans-Bold')
        state = frames[t][0].upper()
        label(d, (x+PW-17,134), 'ORDER   '+state, GOLD if state == 'ATTACK' else '#a7e2e4', 18, 'Sans-Bold','rm')
        im.paste(panel(base, frames, t), (x,TOP))
    for x,c,name in [(34,'#61b1ff','Howard'),(171,GOLD,'Virginia left'),(346,'#7bbebf','Other US'),(493,'#ff817b','British')]:
        d.rounded_rectangle((x,701,x+20,710),radius=2,fill=c)
        label(d,(x+28,705),name,IVORY,17)
    label(d,(W-32,705),'Dots show skirmishers     ·     Faded units are fleeing     ·     70 s trails',MUTED,17,'Sans','rm')
    head, sub = caption(t)
    label(d,(33,754),head,IVORY,27,'Sans-Bold')
    label(d,(33,792),sub,'#c8dce5',22)
    d.line((35,833,W-35,833),'#466270',5)
    end = 35 + (W-70)*(t-START)/(LAST-START)
    d.line((35,833,end,833),GOLD,5)
    for tick in (2100,DECISION):
        x = 35+(W-70)*(tick-START)/(LAST-START)
        d.line((x,824,x,842),IVORY,2)
    d.ellipse((end-6,827,end+6,839),fill=GOLD)
    return im


def encode(path, frames):
    cmd = ['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{W}x{H}',
           '-framerate',str(FPS),'-i','-','-an','-c:v','libx264','-threads','2','-preset','veryfast',
           '-crf','17','-pix_fmt','yuv420p','-movflags','+faststart',str(path)]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as encoder:
        for image, count in frames:
            frame = image.tobytes()
            for _ in range(count):
                encoder.stdin.write(frame)
    if encoder.returncode:
        raise SystemExit(encoder.returncode)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('line', type=Path)
    parser.add_argument('revised', type=Path)
    parser.add_argument('video', type=Path)
    args = parser.parse_args()
    pair = [snapshots(path, require_geometry=True) for path in (args.line, args.revised)]
    verify(pair)
    base = basemap()
    holds = {DECISION-2: 4*FPS, RALLY: 5*FPS, LAST: 2*FPS}
    encode(args.video, ((compose(base, pair, t), holds.get(t, 1)) for t in pair[0]))


if __name__ == '__main__':
    main()
