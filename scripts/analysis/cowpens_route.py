#!/usr/bin/env python3
"""Compare default and experimental post-pursuit routes in the Cowpens seed 2 replay."""
import argparse
import json
from pathlib import Path
import math
from PIL import Image, ImageDraw

if __package__:
    from . import cowpens_replay as film
else:
    import cowpens_replay as film

START, TURN, ATTACK, END = 2340, 2442, 2610, 4214
CONTACT, ROUT, ADVANCE = 2616, 3958, 3992
WINDOW_START, WINDOW_END = 3900, 4500
ZOOM, WEST = 0.66, 535
VIA = (860, 1300)
INK = '#5b2078'
W, H, TOP, PW = film.W, film.H, film.TOP, film.PW
NAVY, IVORY, MUTED, GOLD = film.NAVY, film.IVORY, film.MUTED, film.GOLD
label = film.label
HOLDS = {TURN: 3, ATTACK: 4, 2892: 3, ADVANCE: 3, 4200: 3, END: 4}


def pos(e):
    return e['x'], e['y']


def point(x, y):
    return (x-WEST)*ZOOM, (y-film.NORTH)*ZOOM


def check(pair):
    a, b = pair
    if any(a[t] != b[t] for t in a if t < TURN):
        raise ValueError('these replays diverged before the pursuit ended')
    if pos(a[TURN][1][27]) == pos(b[TURN][1][27]):
        raise ValueError('the recorded paths did not split when the pursuit ended')
    for frames in pair:
        if frames[TURN-2][1][27]['a'] != 'Pursuing' or frames[TURN][1][27]['a'] != 'Moving':
            raise ValueError('company 3 did not leave pursuit as expected')
    if any(a[t][0] != 'Withdraw' or b[t][0] != ('Withdraw' if t < ATTACK else 'Attack') for t in a):
        raise ValueError('Howard’s orders differ from the recorded experiment')
    if math.dist(pos(a[2892][1][27]), VIA) > 2 or b[END][1][27]['st'] != 'Routing':
        raise ValueError('waypoint approach or final company state changed')
    if next((t for t in b if any(k == 13 for k, _ in b[t][1][27]['k'])), None) != CONTACT:
        raise ValueError('expected encounter with Howard’s company is missing')
    if next((t for t in b if b[t][1][27]['st'] == 'Routing'), None) != ROUT:
        raise ValueError('the British company broke at a different time')


def first_advance(run):
    """First three of the four original companies over 10 m south of their order-time positions."""
    initial = run[ATTACK][1]
    for t, (_, els, _) in run.items():
        if t >= ATTACK and sum(els[i]['y'] - initial[i]['y'] > 10 for i in film.FORMED) >= 3:
            return t
    return None


def check_window(run):
    """Keep the plotted raw contacts independent of the judge's lull allowance."""
    hits = []
    for t in range(WINDOW_START, WINDOW_END + 1, 2):
        els = run[t][1]
        for e in els.values():
            if e['c'] == 'howard':
                hits.extend((t, e['i'], k) for k, _ in e['k']
                            if k in els and els[k]['c'] in ('brline', '71st'))
    expected = [(t, 13, 27) for t in range(WINDOW_START, ROUT + 1, 2)] + [(END, 13, 27)]
    if hits != expected or run[END][1][27]['st'] != 'Routing':
        raise ValueError('the contact timeline has changed')


def us_loss(path, trial=False):
    last = '{}'
    with path.open(encoding='utf-8') as src:
        for line in src:
            last = line
    result = json.loads(last)
    if result.get('type') != 'end' or result.get('t') != 5400:
        raise ValueError('the loss comparison requires the complete battle')
    if trial:
        grade = next(c for c in result['checkpoints'] if c['id'] == 'k_bayonet')
        if not grade['pass'] or not math.isclose(grade['value'], 0.35, abs_tol=1e-6):
            raise ValueError('the trial engagement score has changed')
    us = next(side for side in result['sides'] if side['id'] == 'us')
    return us['lost'] / us['men0']


def draw_panel(ground, frames, t):
    im = ground.copy()
    draw = ImageDraw.Draw(im, 'RGBA')
    for (x,y), text in [(VIA,'Waypoint'), ((880,860),'Objective')]:
        x,y = point(x,y)
        draw.ellipse((x-10,y-10,x+10,y+10),outline=NAVY,width=2)
        draw.line((x-15,y,x+15,y),NAVY,2)
        draw.line((x,y-15,x,y+15),NAVY,2)
        label(draw, (x-22,y),text,NAVY,17,'Sans-Bold','rm')
    trail = [point(*pos(frames[s][1][27])) for s in range(START, t+1, 2)]
    for j in range(1, len(trail), 6):
        draw.line(trail[j:j+4], '#6d2f8380', 1)

    def palette(e):
        if e['i'] == 27:
            return INK
        if e['s'] == 'br':
            return film.RED
        return film.BLUE if e['c'] == 'howard' else film.OTHER

    film.draw_units(im, frames[t][1].values(), ZOOM, WEST, film.NORTH, palette)
    x,y = trail[-1]
    draw.ellipse((x-22,y-22,x+22,y+22),outline=INK,width=1)
    if t == ATTACK and frames[t][0] == 'Attack':
        # Stay on the same tick. No fabricated in-between positions.
        draw.rounded_rectangle((345, 268, 704, 490), radius=9, fill=IVORY, outline=NAVY, width=2)
        label(draw, (525, 294), '5× detail   /   recorded cells', NAVY, 18, 'Sans-Bold', 'mm')
        zoom = 5 * ZOOM
        centre = (1061, 744)
        film.draw_units(im, [frames[t][1][i] for i in (27, 13)], zoom,
                        centre[0]-525/zoom, centre[1]-390/zoom, palette)
        label(draw, (374, 420), '71st', INK, 17, 'Sans-Bold')
        label(draw, (579, 355), 'Virginia', film.BLUE, 17, 'Sans-Bold')
    if t in HOLDS:
        text = 'Company 3'
        if t == 2892:
            text = 'At the waypoint' if frames[t][0]=='Withdraw' else 'At Howard’s line'
        x1, y1 = x+67, y+65 if y<380 else y-65
        draw.line((x+16,y+(15 if y1>y else -15),x1,y1),INK,2)
        draw.rounded_rectangle((x1,y1-17,x1+175,y1+17),radius=5,fill=INK)
        label(draw,(x1+87,y1),text,IVORY,17,'Sans-Bold','mm')
    return im


def captions(t):
    if t < TURN:
        return 'A British company pursues', 'Follow the purple marker. The 71st’s third company has left its ordered approach to follow a fleeing unit.'
    if t < ATTACK:
        return '07:25:42   /   The pursuit ends', 'The default sends the company south toward the waypoint. The trial lets it rejoin the attack near the objective.'
    if t < 2892:
        return '07:28:30   /   Howard responds', 'On the right, the British approach the re-formed line. Howard orders an attack six seconds before contact.'
    if t < 3000:
        return '07:33:12   /   The cost of retracing the route', 'On the left, company 3 has returned nearly half a kilometre to the waypoint. On the right, it is still at the line.'
    if t < 3900:
        return 'The advance stalls', 'Howard has issued the order in the trial. Most of the line still holds its ground. Watch the blue companies.'
    if t < ADVANCE:
        return 'The British company gives way', 'On the right, company 3 begins to rout at 07:50:58. Watch the blue companies as the gap opens.'
    if t < 4080:
        return '07:51:32   /   The line moves', 'It took 23 minutes for three of the four blue companies to advance more than 10 m south of their positions at the order.'
    if t == END:
        return '07:55:14   /   One more contact', 'The engine records one tick of contact during pursuit. The positions shown are from the end of that tick.'
    return 'The cost across the full battle', 'The line advances in the trial. By battle end, US losses reach 21.4% on the right, up from 10.5% on the left.'


def timeline():
    """Plot the checked 07:50–08:00 trial window in elapsed seconds."""
    im = Image.new('RGB', (W, H), NAVY)
    d = ImageDraw.Draw(im)
    label(d, (56, 56), 'COWPENS     /     TRIAL B     /     SEED 2', GOLD, 20, 'Sans-Bold')
    label(d, (54, 129), 'What counted as a countercharge?', IVORY, 51, 'Serif-Bold')
    label(d, (56, 201), 'The engine recorded contact for one pair during the ten-minute scoring window.', MUTED, 28)

    def x(seconds):
        return 65 + seconds * (W - 130) / 600

    for y, heading, measure, color, ranges in (
        (332, 'Recorded contact', '31 two-second samples', '#62bfff', [(0, 60), (314, 316)]),
        (533, 'Contact credited by the judge', '7 min 12 s', GOLD, [(0, 238), (300, 494)]),
    ):
        label(d, (65, y-50), heading, IVORY, 25, 'Sans-Bold')
        label(d, (W-65, y-50), measure, color, 26, 'Sans-Bold', 'rm')
        d.rectangle((x(0), y, x(600), y+38), '#26475b')
        for start, stop in ranges:
            d.rectangle((x(start), y, x(stop), y+38), color)
        for i in range(0, 601, 60):
            d.line((x(i), y+38, x(i), y+47), MUTED, 2)
            label(d, (x(i), y+72), film.clock(WINDOW_START+i)[:5], MUTED, 17, 'SansMono', 'mm')
    d.line((65, 660, W-65, 660), '#466270', 2)
    label(d, (65, 723), 'The judge counts the whole minute of contact and allows a three-minute lull.', IVORY, 27)
    label(d, (65, 779), 'The last contact was during pursuit. This score alone cannot establish a coordinated charge.', MUTED, 25)
    return im


def frames(pair):
    ground = film.basemap(scale=ZOOM,west=WEST,lines=False)
    for t in pair[0]:
        if t > END:
            break
        fast = 3000 <= t < 3900
        if fast and t%10:
            continue
        im = Image.new('RGB',(W,H),NAVY)
        d = ImageDraw.Draw(im)
        label(d,(32,26),'MOVEMENT REVIEW     /     17 JAN 1781     /     SEED 2',GOLD,17,'Sans-Bold')
        label(d,(30,72),'Cowpens   /   The return from pursuit',IVORY,38,'Serif-Bold')
        speed = '200×   ·   10 s per frame' if fast else '40×   ·   2 s per frame'
        label(d,(W-32,29),'PAUSED' if t in HOLDS else speed,MUTED,18,'Sans','rm')
        label(d,(W-32,72),film.clock(t),IVORY,37,'SansMono-Bold','rm')
        for j,(run,name) in enumerate(zip(pair,('A    Restore the waypoint','B    Resume near the objective'))):
            x=32+746*j
            d.rounded_rectangle((x,107,x+PW,TOP+8),radius=10,fill='#1b3b4e')
            label(d,(x+16,134),name,IVORY,21,'Sans-Bold')
            state = run[t][0].upper()
            label(d,(x+PW-16,134),'HOWARD   '+state,GOLD if state=='ATTACK' else '#a7e2e4',17,'Sans-Bold','rm')
            im.paste(draw_panel(ground,run,t),(x,TOP))
        for x,c,text in [(34,'#d69bff','71st company 3'),(248,'#ff817b','Other British'),
                         (432,'#61b1ff','Howard'),(577,'#7bbebf','Other US')]:
            d.rounded_rectangle((x,701,x+20,710),radius=2,fill=c)
            label(d,(x+28,705),text,IVORY,17)
        label(d,(W-32,705),'Dots show skirmishers     ·     Faded units are fleeing',MUTED,17,'Sans','rm')
        head, sub = captions(t)
        label(d,(33,754),head,IVORY,27,'Sans-Bold')
        label(d,(33,792),sub,'#c8dce5',22)
        d.line((35,833,W-35,833),'#466270',5)
        end = 35+(W-70)*(t-START)/(END-START)
        d.line((35,833,end,833),GOLD,5)
        for event in HOLDS:
            x = 35+(W-70)*(event-START)/(END-START)
            d.line((x,824,x,842),IVORY,2)
        d.ellipse((end-6,827,end+6,839),fill=GOLD)
        yield im, HOLDS.get(t,0)*film.FPS or 1
    yield timeline(), 8 * film.FPS


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('default', type=Path)
    parser.add_argument('trial', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    paths = (args.default, args.trial)
    recordings = [film.snapshots(path, START, WINDOW_END, require_geometry=True) for path in paths]
    check(recordings)
    check_window(recordings[1])
    if [first_advance(run) for run in recordings] != [None, ADVANCE]:
        raise ValueError('the timing of the American advance changed')
    if [round(100 * us_loss(path, trial=(path == args.trial)), 1) for path in paths] != [10.5, 21.4]:
        raise ValueError('end-of-battle losses changed')
    film.encode(args.output, frames(recordings))


if __name__ == '__main__':
    main()
