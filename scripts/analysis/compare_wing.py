#!/usr/bin/env python3
"""Compare Cannae's eastern wheel in matching seed 1 CLI recordings.

Measure the Roman face in contact. Also count the subset in which both
opponents are still fighting in the recorded state. These are observations
every 12 s after combat. A change of state on that tick can affect the subset.
"""
import argparse
from pathlib import Path

if __package__:
    from . import movement_review as review
else:
    import movement_review as review


CUT = review.Cut('The eastern Libyans', 4620, 11520, 208, (3050, 2030), 620, 12, 1, '')
EAST, LEFT = 'car_lib_e', 'rom_inf_l'


def contact_summary(row):
    wing = {e['i']: e for e in row['els'] if e['c'] == EAST}
    cmd = row['cmds'][EAST]
    if CUT.unit not in wing or row['cmds']['car_army']['pe'] != 0 or cmd['pe'] not in (0, 1):
        raise ValueError('expected the Cannae eastern wing and its single scripted order')
    touch, flank, active = set(), set(), set()
    for roman in row['els']:
        if roman['c'] != LEFT:
            continue
        for other, face in roman['k']:
            if other not in wing:
                continue
            pair = (other, roman['i'])
            touch.add(pair)
            if face == 1:
                flank.add(pair)
                if all(e['m'] > 0 and e['st'] not in ('Broken', 'Routing', 'Gone', 'Surrendered')
                       for e in (roman, wing[other])):
                    active.add(pair)
    return dict(wing=set(wing), order=cmd['k'], pending=cmd['pe'],
                touch=len(touch), flank=len(flank), active=len(active))


def read(path):
    summary = {}

    def observe(row):
        summary[int(row['t'])] = contact_summary(row)

    frames = review.read(path, [CUT], on_sample=observe)
    return frames, summary


def render(pair):
    from PIL import Image, ImageDraw
    if __package__:
        from . import cowpens_replay as film
    else:
        import cowpens_replay as film
    bg = review.base('cannae', CUT)
    text = film.label
    for t in range(CUT.start, CUT.end+1, CUT.every):
        im = Image.new('RGB', (film.W, film.H), film.NAVY)
        draw = ImageDraw.Draw(im)
        text(draw, (32, 30), 'CANNAE    /    SEED 1    /    ROMAN LEFT', film.GOLD, 17, 'Sans-Bold')
        text(draw, (32, 78), 'The eastern Libyans', film.IVORY, 38, 'Serif-Bold')
        text(draw, (1504, 30), '12 s per sample     /     same scale', film.MUTED, 17, 'Sans', 'rm')
        text(draw, (1504, 77), review.clock('cannae', t), film.IVORY, 35, 'SansMono-Bold', 'rm')
        for i, (frames, stats) in enumerate(pair):
            x = 32 + i*746
            s = stats[t]
            view = review.draw_map(film, CUT, bg, frames[t], [], [], highlight=s['wing'])
            draw.rounded_rectangle((x, 119, x+726, 679), 10, '#19384a')
            text(draw, (x+18, 148), ('Original', 'Revised')[i], film.IVORY, 22, 'Sans-Bold')
            order = 'Wheel pending' if s['pending'] else 'Wheel triggered'
            text(draw, (x+708, 148), f"{order}    /    {s['order'].upper()}", film.GOLD, 20, 'Sans-Bold', 'rm')
            im.paste(view.resize((726, 394), Image.Resampling.LANCZOS), (x, 178))
            for j, (k, label) in enumerate((('touch', 'In contact'), ('flank', 'On Roman flank'),
                                             ('active', 'Flank, both fighting'))):
                mid = x + 121 + 242*j
                text(draw, (mid, 603), label, film.MUTED, 18, 'Sans', 'mm')
                text(draw, (mid, 645), str(s[k]), film.IVORY, 28, 'SansMono-Bold', 'mm')
        text(draw, (32, 720), 'Purple marks the eastern Libyans. White marks their fronts. Blue shows Romans and red shows other Carthaginians.',
             film.IVORY, 20, 'Sans-Bold')
        text(draw, (32, 767), 'Counts are pairs of eastern Libyan and Roman left infantry across the field. A touch can be frontal or involve fleeing troops.',
             film.MUTED, 19)
        text(draw, (32, 797), 'The last count excludes pairs with a broken or routing unit at the time of the snapshot.', film.MUTED, 19)
        draw.line((32, 834, 1504, 834), '#456373', 5)
        draw.line((32, 834, 32+1472*(t-CUT.start)/(CUT.end-CUT.start), 834), film.GOLD, 5)
        # Pause on the command change, first contact, army break and both kinds of flank contact.
        yield im, {CUT.start: 32, 4968: 35, 5076: 45, 8640: 35, 9288: 55, 11376: 65, CUT.end: 45}.get(t, 1)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for key in ('original', 'revised'):
        p.add_argument(key, type=Path)
    p.add_argument('video', type=Path, nargs='?')
    args = p.parse_args()
    pair = [read(path) for path in (args.original, args.revised)]
    for path, (_, stats) in zip((args.original, args.revised), pair):
        print(path.name, len(stats), 'samples')
        for key in ('touch', 'flank', 'active'):
            times = [t for t, s in stats.items() if s[key]]
            when = review.clock('cannae', times[0]) if times else 'absent'
            print(key, when, len(times), 'samples,', sum(stats[t][key] for t in times), 'pair-samples')
    if args.video:
        if __package__:
            from . import cowpens_replay as film
        else:
            import cowpens_replay as film
        film.encode(args.video, render(pair))


if __name__ == '__main__':
    main()
