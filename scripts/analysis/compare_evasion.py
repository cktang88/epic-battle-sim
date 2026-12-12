#!/usr/bin/env python3
"""Compare Helot withdrawals in two Thermopylae recordings sampled every tick."""
import argparse
from pathlib import Path

if __package__:
    from . import cowpens_replay as film, movement_review as review
else:
    import cowpens_replay as film
    import movement_review as review

from PIL import Image, ImageDraw


CUT = review.Cut('The Helots',11460,11760,4,(1240,366),310,2,2,'')


def reversals(run):
    previous = None
    count = 0
    for t in range(CUT.start,CUT.end+1,CUT.every):
        e = run[t][CUT.unit]
        if 'Helots' not in e['n']:
            raise ValueError('expected Helots at ID 4')
        if previous and previous['a'] == e['a'] == 'Evading':
            if abs((e['f']-previous['f']+180)%360-180) > 165:
                count += 1
        previous = e
        yield t, count


def frames(pair, counts):
    bg = review.base('thermopylae',CUT)
    trails = [[],[]]
    for t in counts[0]:
        im = Image.new('RGB',(film.W,film.H),film.NAVY)
        draw = ImageDraw.Draw(im)
        text = film.label
        text(draw,(32,28),'THERMOPYLAE    /    SEED 1    /    HELOTS',film.GOLD,17,'Sans-Bold')
        text(draw,(32,77),'A reversal during withdrawal',film.IVORY,38,'Serif-Bold')
        text(draw,(1504,30),'2 s per sample     /     same scale',film.MUTED,17,'Sans','rm')
        text(draw,(1504,77),review.clock('thermopylae',t),film.IVORY,35,'SansMono-Bold','rm')
        for i,run in enumerate(pair):
            x = 32+i*746
            e = run[t][CUT.unit]
            trails[i].append(review.position(e))
            view = review.draw_map(film,CUT,bg,run[t],trails[i],[])
            draw.rounded_rectangle((x,119,x+726,665),10,'#19384a')
            text(draw,(x+17,148),('Before    /    Attack refresh redirects the unit',
                                 'After    /    The unit finishes evading')[i],film.IVORY,21,'Sans-Bold')
            im.paste(view.resize((726,394),Image.Resampling.LANCZOS),(x,178))
            text(draw,(x+18,601),e['a'].upper(),film.GOLD,19,'Sans-Bold')
            text(draw,(x+708,601),f"Facing   {round(e['f'])%360}°",film.IVORY,19,'SansMono-Bold','rm')
            text(draw,(x+18,640),'Reversals while evading',film.MUTED,19)
            text(draw,(x+708,639),str(counts[i][t]),film.IVORY,24,'SansMono-Bold','rm')
        text(draw,(32,699),'Purple marks the Helots. The white edge shows their front. Blue and red mark the other Greeks and Persians.',film.MUTED,19)
        text(draw,(32,750),'The attack order updates every 90 seconds.',film.IVORY,27,'Sans-Bold')
        text(draw,(32,790),'The counter includes turns over 165° only when the unit is evading on both ticks. It excludes the return to an advance.',film.IVORY,20)
        x = 32+1472*(t-CUT.start)/(CUT.end-CUT.start)
        draw.line((32,834,1504,834),'#456373',5)
        draw.line((32,834,x,834),film.GOLD,5)
        yield im, 60 if t == CUT.end else 22 if t == CUT.start else 3


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ('before','after','video'):
        p.add_argument(name,type=Path)
    args = p.parse_args()
    pair = [review.read(s,[CUT]) for s in (args.before,args.after)]
    counts = [dict(reversals(run)) for run in pair]
    print('Turns while evading',*[m[CUT.end] for m in counts])
    film.encode(args.video,frames(pair,counts))


if __name__ == '__main__':
    main()
