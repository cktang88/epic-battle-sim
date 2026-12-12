#!/usr/bin/env python3
"""Review a real CLI trace at several scales, without a browser or interpolated positions.

The default cuts are the seed 1 investigations in movement_review.md. Every value
beside the map comes from the supplied trace. A gap or a missing subject fails
before encoding. Use --table to check the windows without Pillow or FFmpeg.
"""
import argparse
import json
import math
from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class Cut:
    title: str
    start: int
    end: int
    unit: int
    centre: tuple
    width: int
    every: int
    hold: int
    prompt: str
    compression: bool = False


CUTS = {
    'thermopylae': [
        Cut('The mountain path', 4800, 10788, 35, (1400, 1540), 680, 12, 1,
            'Watch the rear of the column. How much ground does a unit marked Moving actually cover?'),
        Cut('The descent order', 10788, 11388, 35, (1600, 1500), 1010, 12, 2,
            'Follow the same unit as the column receives a new order at 09:00.'),
        Cut('The Helots turn back', 11460, 11760, 4, (1225, 361), 340, 12, 6,
            'Watch the white front edge as the Helots alternate between moving and evading.'),
        Cut('The eastern approach', 14004, 14304, 31, (2435, 410), 630, 12, 6,
            'Compare the length of the path with the distance from the starting point.'),
    ],
    'cannae': [
        Cut('Approach to the crescent', 0, 3600, 50, (2570, 1690), 2360, 12, 1,
            'Follow the first Roman line as the two screens separate and the centre closes.'),
        Cut('Horse near the river', 2988, 4476, 135, (1830, 956), 680, 12, 1,
            'The clock returns to the right of the Roman line. Watch the three neighbouring squadrons.'),
        Cut('The Numidian screen', 7788, 7920, 216, (5250, 2190), 390, 12, 9,
            'Watch the outlined cells of units 216 and 220. A loose formation includes gaps between riders.'),
        Cut('The infantry press', 7920, 10800, 50, (2560, 1800), 2270, 12, 1,
            'Watch the Libyans on both flanks. Which units close in as the centre begins to split?'),
        Cut('The Roman left', 11064, 11436, 84, (2815, 2200), 350, 12, 6,
            'Watch the white front edge and cohesion. The turn counter uses changes over 165° between samples.'),
        Cut('Fugitives near the centre', 15972, 16368, 24, (2650, 1240), 1430, 12, 4,
            'The panel counts fleeing allies within 10 m of the tracked centre, including the tracked unit.'),
    ]
}
FOLDS = {
    'thermopylae': [
        Cut('Inside a Persian column',11640,11976,16,(1100,377),150,12,5,
            'The Median unit reports full cohesion. Watch the shared ground inside its own ranks.',True),
        Cut('A column doubles back',16416,16524,33,(2145,390),152,12,10,
            'Follow the purple cells of one unit in the pass. Pink marks where two of its cells share ground.',True),
    ],
    'cannae': [
        Cut('A Roman line folds',6228,6660,25,(2478,1940),200,12,5,
            'Four cells briefly occupy just two distinct positions. The surrounding blue blocks belong to other units.',True),
        Cut('A quarter turn',8700,9000,40,(2335,1965),215,12,6,
            'Watch the depth of the Roman block as it changes facing. Measurements use the recorded cells.',True),
    ],
}
WIDTH, HEIGHT = 1080, 586
INK, HIGHLIGHT, STRIPE = '#462990', '#bdacff', '#ebbe68'
COLOURS = dict(rom='#115e88', car='#b33727', greek='#115e88', persian='#b33727')
KEY = dict(cannae=('Romans', 'Carthaginians'), thermopylae=('Greeks', 'Persians'))
GROUND = dict(sea='#89b9ce', river='#89b9ce', stream='#89b9ce', grass='#f3ebd2', forest='#b8c9b4',
              cliff='#b5a58d', shallows='#bed3d0', marsh='#c5d3bd', road='#e5cc9c', wall='#615e56')
ROOT = Path(__file__).resolve().parents[2]


def position(e):
    return e['x'], e['y']


def fleeing(e):
    return e['st'] in ('Routing', 'Broken')


def nearby(e, units):
    return [q for q in units if q['s'] == e['s'] and fleeing(q) and math.dist(position(e), position(q)) <= 10]


def compression(unit):
    """Map every shared patch and report the largest pairwise area fraction."""
    if __package__:
        from . import realism_audit as geom
    else:
        import realism_audit as geom
    boxes = [geom.box(*p) for p in unit['cl']]
    patches, fraction, pair = [], 0.0, None
    for i, a in enumerate(boxes):
        for j in range(i+1, len(boxes)):
            b = boxes[j]
            if geom.sgap(a,b) >= -1e-6:
                continue
            patches.append(geom.common_polygon(a,b))
            # Round-off on equal rotated cells can add a few trillionths.
            share = min(1.0, geom.area_common(a,b) / (4*min(a[6]*a[7],b[6]*b[7])))
            if share > fraction:
                fraction, pair = share, (i, j)
    return dict(fraction=fraction, pair=pair, patches=patches)


def clock(scene, t):
    start = 23400 if scene == 'cannae' else 21600
    h, s = divmod(t+start, 3600)
    return f'{h:02}:{s//60:02}:{s%60:02}'


def read(path, cuts, *, on_sample=None):
    need = {t for c in cuts for t in range(c.start, c.end+1, c.every)}
    last, previous = max(need), -1
    frames = {}
    with path.open() as stream:
        for line in stream:
            row = json.loads(line)
            if row['type'] != 'snap':
                continue
            t = row['t']
            if t > last:
                break
            if t not in need:
                continue
            if t in frames:
                raise ValueError(f'duplicate snapshot at {t} s')
            if t < previous:
                raise ValueError(f'out-of-order snapshot at {t} s')
            previous = t
            units = {}
            for e in row['els']:
                if e['m'] <= 0 or e['st'] in ('Surrendered', 'Gone'):
                    continue
                if e['i'] in units or not e.get('cl'):
                    raise ValueError(f"duplicate ID or missing cells at {t} s for {e['i']}, use BSIM_SNAP_OUTLINE=1")
                if (not isinstance(e['cl'], list)
                        or any(not isinstance(cell, list) or len(cell) != 5
                               or not all(type(z) in (float, int) and math.isfinite(z) for z in cell)
                               or min(cell[3:]) <= 0 for cell in e['cl'])):
                    raise ValueError(f"malformed cells at {t} s for {e['i']}")
                # Keep the review bounded even on large 7-hour scenarios.
                units[e['i']] = {k: e[k] for k in ('i','n','s','x','y','f','m','C','st','a','fm','cl','md','k')}
            if on_sample is not None:
                on_sample(row)
            frames[int(t)] = units
    for c in cuts:
        for t in range(c.start, c.end+1, c.every):
            if t not in frames or c.unit not in frames[t]:
                raise ValueError(f'missing snapshot or unit {c.unit} at {t} s')
    return frames


def measure(c, frames):
    path, turns = 0, 0
    first = previous = None
    for t in range(c.start, c.end+1, c.every):
        unit = frames[t][c.unit]
        if previous is not None:
            path += math.dist(position(previous), position(unit))
            turns += abs((unit['f']-previous['f']+180)%360-180) > 165
        else:
            first = position(unit)
        previous = unit
        group = nearby(unit, frames[t].values()) if fleeing(unit) else []
        stats = dict(path=path, net=math.dist(first, position(unit)), turns=turns, count=len(group),
                     strength=sum(e['m'] for e in group))
        if c.compression:
            stats.update(compression(unit))
        yield t, stats


def project(c, x, y):
    return ((x-c.centre[0])*WIDTH/c.width+WIDTH/2, (y-c.centre[1])*WIDTH/c.width+HEIGHT/2)


def base(scene, c):
    from PIL import Image, ImageDraw
    terrain = json.loads((ROOT/'scenarios'/f'{scene}.json').read_text())['map']
    im = Image.new('RGB', (WIDTH, HEIGHT), '#e8e1cc')
    draw = ImageDraw.Draw(im, 'RGBA')
    scale = WIDTH/c.width
    for f in terrain['features']:
        ink = GROUND[f['terrain']]
        if f['shape'] == 'rect':
            x,y = project(c, *f['c'])
            w,h = (v*scale/2 for v in f['size'])
            draw.rectangle((x-w,y-h,x+w,y+h), ink)
        else:
            pts = [project(c,*p) for p in f['pts']]
            if f['shape'] == 'poly':
                draw.polygon(pts, ink)
            elif f['shape'] == 'line':
                draw.line(pts, ink, max(1,round(f['width']*scale)), joint='curve')
    spacing = 100 if scale < 2 else 50
    for x in range(0,terrain['width'],spacing):
        xx,_ = project(c,x,0)
        draw.line((xx,0,xx,HEIGHT),'#172e431c')
    for y in range(0,terrain['height'],spacing):
        _,yy = project(c,0,y)
        draw.line((0,yy,WIDTH,yy),'#172e431c')
    x,y = project(c,terrain['width'],terrain['height'])
    if y < HEIGHT:
        draw.rectangle((0, y, WIDTH, HEIGHT), '#d8d2c7')
        draw.line((0, y, WIDTH, y),'#615e56',2)
    return im


def draw_map(film, c, bg, units, trail, patches, *, highlight=None):
    from PIL import Image, ImageDraw
    ss = 3
    layer = Image.new('RGBA', (WIDTH*ss, HEIGHT*ss))
    d = ImageDraw.Draw(layer)
    fronts = []
    # Draw the selected unit last. Outlined cells denote a screen or a rout.
    if highlight is None:
        highlight = {c.unit}
    for e in sorted(units.values(), key=lambda q: q['i'] in highlight):
        selected = e['i'] in highlight
        color = INK if selected else COLOURS[e['s']]
        outline = e['fm'] in ('skirmish','cav_loose','open_order') or fleeing(e)
        for x,y,b,w,h in e['cl']:
            x,y = project(c,x,y)
            w,h = w*WIDTH/(2*c.width), h*WIDTH/(2*c.width)
            if x+w+h < 0 or x-w-h > WIDTH or y+w+h < 0 or y-w-h > HEIGHT:
                continue
            co,si = math.cos(math.radians(b)),math.sin(math.radians(b))
            points = [(ss*(x+co*u+si*v),ss*(y+si*u-co*v)) for u,v in ((-w,h),(w,h),(w,-h),(-w,-h))]
            d.polygon(points, color+('38' if outline else 'ed'),
                      outline=color if outline else '#11222c58', width=ss if outline else 1)
            if selected:
                fronts.append(points[:2])
    for patch in patches:
        if len(patch) >= 3:
            d.polygon([tuple(v*ss for v in project(c,*p)) for p in patch], '#ff357b')
    for edge in fronts:
        d.line(edge, '#ffffff', max(2,ss*2))
    im = bg.copy()
    layer = layer.reduce(ss)
    im.paste(layer, (0,0), layer)
    d = ImageDraw.Draw(im,'RGBA')
    track = [project(c,*p) for p in trail]
    if len(track)>1:
        d.line(track, '#532981a0', 2)
    if track:
        x,y = track[-1]
        d.ellipse((x-6,y-6,x+6,y+6),INK,film.IVORY,2)
    length = 10 if c.width < 300 else 50 if c.width < 850 else 200
    end = 20 + length*WIDTH/c.width
    d.line((20,HEIGHT-22,20,HEIGHT-15,end,HEIGHT-15,end,HEIGHT-22),film.NAVY,3)
    film.label(d,(20,HEIGHT-38),f'{length} m',film.NAVY,16,'Sans-Bold')
    return im


def compose(film, scene, c, idx, t, frames, stats, trail, bg):
    from PIL import Image, ImageDraw
    unit = frames[t][c.unit]
    im = Image.new('RGB',(film.W,film.H),film.NAVY)
    d = ImageDraw.Draw(im)
    label = film.label
    label(d,(32,30),f'MOVEMENT REVIEW     /     {scene.upper()}     /     {idx:02}',STRIPE,17,'Sans-Bold')
    label(d,(30,77),c.title,film.IVORY,37,'Serif-Bold')
    label(d,(1504,31),f'{c.every} s samples   /   {c.every*stride(c)} s per frame',film.MUTED,18,'Sans','rm')
    label(d,(1504,78),clock(scene,t),film.IVORY,35,'SansMono-Bold','rm')
    im.paste(draw_map(film,c,bg,frames[t],trail,stats.get('patches',())),(32,122))
    d.rounded_rectangle((1130,122,1504,708),radius=10,fill='#17374a')
    label(d,(1153,155),f'TRACKING    /    {c.unit}',HIGHLIGHT,17,'Sans-Bold')
    label(d,(1152,195),unit['n'].replace(' (flank column)',''),film.IVORY,21,'Sans-Bold')
    info = [('Order mode',unit['md']),('Action',unit['a']),('State',unit['st']),('Cohesion',f"{unit['C']:.0%}"),
            ('Facing',f"{round(unit['f'])%360}°"),('Contacts',str(len(unit['k'])))]
    for j,(key,value) in enumerate(info):
        label(d,(1153,245+j*35),key,film.MUTED,18)
        label(d,(1481,245+j*35),value,film.IVORY,19,'Sans-Bold','rm')
    d.line((1152,453,1482,453),'#456373',2)
    label(d,(1153,489),'SINCE   '+clock(scene,c.start),STRIPE,16,'Sans-Bold')
    metrics = [('Sampled path', f"{stats['path']:.1f} m"),('Displacement',f"{stats['net']:.1f} m")]
    if c.compression:
        metrics += [('Cell pair', ' / '.join(map(str,stats['pair'])) if stats['pair'] else '—'),
                    ('Shared area',f"{stats['fraction']:.1%}")]
    elif fleeing(unit):
        metrics += [('Fleeing within 10 m',str(stats['count'])),('Men in those units',f"{stats['strength']:,.0f}")]
    else:
        metrics += [('Turns over 165°',str(stats['turns'])),('Strength',f"{unit['m']:,.0f}")]
    for j,(key,value) in enumerate(metrics):
        label(d,(1153,535+j*43),key,film.MUTED,18)
        label(d,(1481,535+j*43),value,film.IVORY,22,'SansMono-Bold','rm')
    for x,k,col in zip([33,232,486],(*KEY[scene], 'Tracked unit'),('#68b7eb','#ff8270',HIGHLIGHT)):
        d.rectangle((x,734,x+19,744),col)
        label(d,(x+28,739),k,film.IVORY,18)
    if c.compression:
        label(d,(1503,739),'Pink shows overlap   ·   Percentage of the smaller cell in the worst pair', '#ff94b8',18,'Sans-Bold','rm')
    else:
        label(d,(1503,739),'Outlined cells show loose or fleeing units    ·    White marks the tracked front',film.MUTED,17,'Sans','rm')
    label(d,(32,789),c.prompt,film.IVORY,21,'Sans-Bold')
    d.line((32,833,1504,833),'#456373',5)
    d.line((32,833,32+1472*(t-c.start)/(c.end-c.start),833),STRIPE,5)
    return im


def stride(c):
    # Compress the long wait on the ridge. Still measure every source sample.
    return 5 if c.end-c.start > 4800 else 1


def render(scene, cuts, frames, film):
    for idx,c in enumerate(cuts,1):
        bg = base(scene,c)
        trail = []
        for t,stats in measure(c,frames):
            trail.append(position(frames[t][c.unit]))
            if (t-c.start) % (stride(c)*c.every) and t != c.end:
                continue
            im = compose(film,scene,c,idx,t,frames,stats,trail,bg)
            yield im, (3*film.FPS if t == c.end else film.FPS if t == c.start else c.hold)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('scene',choices=CUTS)
    p.add_argument('snap',type=Path)
    p.add_argument('video',type=Path,nargs='?')
    p.add_argument('--table',action='store_true')
    p.add_argument('--folds',action='store_true',help='highlight overlap inside the tracked unit')
    args = p.parse_args()
    if not args.video and not args.table:
        p.error('supply a video path or --table')
    cuts = (FOLDS if args.folds else CUTS)[args.scene]
    frames = read(args.snap,cuts)
    if args.table:
        for c in cuts:
            samples = list(measure(c,frames))
            end = {k:v for k,v in samples[-1][1].items() if k != 'patches'}
            if c.compression:
                end['peak_share'] = max(s['fraction'] for _,s in samples)
            print(json.dumps(dict(unit=c.unit, start=c.start, end=c.end, samples=len(samples), **end,
                                  max_nearby=max(s['count'] for _,s in samples))))
    if args.video:
        if __package__:
            from . import cowpens_replay as film
        else:
            import cowpens_replay as film
        film.encode(args.video, render(args.scene,cuts,frames,film))


if __name__ == '__main__':
    main()
