#!/usr/bin/env python3
"""Trace turns, local command and camp arrivals from Leuctra --snap-every 2 recordings."""
import argparse
import json
import math
from pathlib import Path

if __package__:
    from . import leuctra_audit as battle
else:
    import leuctra_audit as battle


STEP = battle.SCENARIO['dt']
MAP = battle.SCENARIO['map']
POSTS = {'King Cleombrotus': 'chief', 'Deinon the polemarch': 'guard'}


def standing(e):
    return e['m'] > 0 and e['st'] not in ('Routing', 'Broken', 'Gone', 'Surrendered')


def contact(a, b):
    return (any(j == b['i'] for j, _ in a['k']) or any(j == a['i'] for j, _ in b['k']))


def angle(a, b):
    # The CLI rounds each bearing to a tenth of a degree.
    return round(abs((a['f'] - b['f'] + 180) % 360 - 180), 1)


def inside(e, p):
    """Geometric proxy for proximity only. The engine rolls risk when applying losses."""
    theta = math.radians(e['f'])
    x, y = p[0] - e['x'], p[1] - e['y']
    return (abs(x * math.cos(theta) + y * math.sin(theta)) <= e['w'] / 2
            and abs(x * math.sin(theta) - y * math.cos(theta)) <= e['d'] / 2)


def destination(order):
    target = order.get('tg') or ''
    if order.get('k') != 'Withdraw' or ',' not in target:
        return None
    x, y = map(float, target.split(','))
    if battle.in_camp((x, y)):
        return 'camp'
    if not (0 <= x <= MAP['width'] and 0 <= y <= MAP['height']):
        return 'off_map'
    return 'field'


def measure(rows, sequence):
    """Use the event chronology from leuctra_audit, retaining just two earlier headings."""
    result = dict(turn_s=0, reversals=0, guard_contact_s=0, chief_in_guard_s=0)
    previous = earlier = None
    vacancies = {}
    last = -STEP
    flight = sequence.get('guard', math.inf)
    for row in rows:
        # leader_pos is the appointed man. A successor can be in command
        # while this field stays null. Neither a wound nor a rumour removes him.
        if row['type'] == 'event':
            if row['kind'] in ('leader_killed', 'leader_fled'):
                for name, post in POSTS.items():
                    if row['text'].startswith(name + ' '):
                        result.setdefault(post + '_vacant', row['t'])
                        vacancies[row['cmd']] = post
            elif row['kind'] == 'leader_succeeds' and row['cmd'] in vacancies:
                result.setdefault(vacancies.pop(row['cmd']) + '_restored', row['t'])
            continue
        if row['type'] != 'snap':
            continue
        t, cmds = row['t'], row['cmds']
        if t != last + STEP:
            raise ValueError(f'need --snap-every {STEP} from deployment, expected {last + STEP}s, got {t}s')
        last = t
        # Each of these four commands has exactly one body in the Leuctra scenario.
        bodies = {e['c']: e for e in row['els'] if standing(e)}
        outer = bodies.get('lac_right')
        band = bodies.get('sacred_band')
        if 'band' not in result and outer and band and contact(outer, band):
            result.update(band=t, band_cohesion=round(outer['C'], 2))
        if 'band' not in result and outer and cmds['lac_right']['k'] == 'Move':
            result.setdefault('extension', t)
        if 'extension' in result and 'band' not in result and outer and previous:
            step = angle(previous, outer)
            if 0 < step < 90:
                result['turn_s'] += STEP
            if (t > result['extension'] and step > 90 and earlier
                    and angle(earlier, previous) > 90 and angle(earlier, outer) <= 30):
                result['reversals'] += 1
                result.setdefault('first_reversal', dict(
                    t=t - STEP, headings=[round(e['f'], 1) for e in (earlier, previous, outer)],
                    net_m=round(math.hypot(outer['x'] - earlier['x'], outer['y'] - earlier['y']), 1)))
        earlier, previous = previous, outer

        guard = bodies.get('spartiates')
        column = bodies.get('theban_column')
        if 0 < t < flight and guard and column and contact(guard, column):
            result['guard_contact_s'] += STEP
            chief = cmds['spartan_army']['leader_pos']
            if chief and 'chief_vacant' not in result and inside(guard, chief):
                result['chief_in_guard_s'] += STEP

        for e in row['els']:
            cmd = e['c']
            if e['m'] <= 0 or not battle.in_camp((e['x'], e['y'])):
                continue
            if cmd == 'spartan_cav':
                if standing(e):
                    result.setdefault('horse_formed', t)
                elif e['st'] == 'Broken' or (e['st'] == 'Routing' and e['a'] == 'Fleeing'):
                    result.setdefault('horse_fleeing', t)
            if not standing(e) or e['md'] != 'Withdraw':
                continue
            target = destination(cmds[cmd])
            if cmd == 'spartan_allies' and target == 'camp':
                result.setdefault('allies_arrived', t)
            elif cmd in battle.WING and t > flight and target:
                result.setdefault('right_to_' + target, t)
    if last < 0:
        raise ValueError('no snapshots')
    return result


def audit(path):
    # A second streaming pass keeps exact events and the independent retention
    # rules in one place, including the distinction between repulse and rout.
    with path.open(encoding='utf-8') as stream:
        sequence = battle.audit(stream)
        stream.seek(0)
        data = measure(map(json.loads, stream), sequence)
    for key in ('last', 'partial', 'wheel', 'guard', 'break', 'camp_order', 'diverted',
                'camp_1430', 'stand', 'lost_stand', 'retention'):
        if key in sequence:
            data[key] = sequence[key]
    return data


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('snap', type=Path, nargs='+')
    args = parser.parse_args()
    for path in args.snap:
        try:
            print(json.dumps(dict(file=str(path), **audit(path)), sort_keys=True))
        except (OSError, ValueError, KeyError, TypeError) as exc:
            parser.error(f'{path} ({exc})')
