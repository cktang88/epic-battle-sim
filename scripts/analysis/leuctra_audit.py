#!/usr/bin/env python3
"""Compare Leuctra --snap JSONL recordings with the narrative sequence, without scoring."""
import argparse
import json
from collections import Counter
from pathlib import Path

if __package__:
    from . import position_trace as trace
else:
    import position_trace as trace


SCENARIO = json.loads((Path(__file__).resolve().parents[2] / 'scenarios/leuctra.json').read_text(encoding='utf-8'))
START = trace.seconds(SCENARIO['start'])
END = SCENARIO['duration_h'] * 3600
CAMP_SAMPLE = trace.seconds('14:30') - START
CAMP = next(z for z in SCENARIO['zones'] if z['id'] == 'spartan_camp')
BOEOTIAN = next(i for i, side in enumerate(SCENARIO['sides']) if side['id'] == 'boeotian')
GROUPS = trace.members(SCENARIO['oob'])
WING = GROUPS['spartan_army']
CAMP_GROUP = {cmd: root['id'] if root['side'] == 'spartan' else 'boeotian'
              for root in SCENARIO['oob'] for cmd in GROUPS[root['id']]}
LEADERS = {'King Cleombrotus': 'king', 'Deinon the polemarch': 'deinon', 'Pelopidas': 'pelopidas'}


def in_camp(point):
    return all(abs(x - c) <= size / 2 for x, c, size in zip(point, CAMP['c'], CAMP['size']))


def camp_sample(elements):
    """Count present fighting bodies by centre, independently of retained zone ownership."""
    men = Counter()
    for e in elements:
        if e.get('m', 0) <= 0 or e['st'] in ('Routing', 'Broken', 'Gone', 'Surrendered'):
            continue
        if in_camp((e['x'], e['y'])):
            men[CAMP_GROUP[e['c']]] += e['m']
    return men


def right_holds(men):
    # Same strict three-quarter majority as World::current_control. Require
    # survivors of the king's wing in addition to control by the Spartan side.
    spartan = men['spartan_army'] + men['spartan_allies'] + men['spartan_cav']
    return men['spartan_army'] > 0 and spartan > 3 * men['boeotian']


def versus_flight(s, t):
    if s['partial']:
        return 'partial'
    if 'guard' not in s:
        return 'no flight'
    if t is None:
        return 'absent'
    if t > s['guard']:
        return 'after'
    if 'guard_since' in s:
        # With no rout event, flight began somewhere between two samples.
        if s['guard_since'] is None or t > s['guard_since']:
            return 'unresolved'
    return 'same tick' if t == s['guard'] else 'before'


def camp_retention(s):
    if s['partial']:
        return 'partial'
    if 'guard' not in s:
        return 'no flight'
    if 'stand' not in s:
        return 'no stand'
    if 'lost_stand' in s:
        return 'lost'
    if s.get('last_taken') == s['stand']:
        return 'unresolved'
    return 'last sample only' if s['stand'] == s['last'] else 'held'


def audit(lines):
    """Stream events and sampled contacts. Ignore the end record's checkpoint results."""
    seen, commands = {}, {}
    first = last = end = guard_seen = None
    repulsed = set()
    for line in lines:
        row = json.loads(line)
        if row['type'] == 'event':
            t = row['t']
            kind = row['kind']
            if kind in ('leader_wounded', 'leader_killed'):
                name = LEADERS.get(row['text'].partition(' is ')[0])
                if name:
                    seen.setdefault((name, kind.removeprefix('leader_')), t)
            elif kind in ('rout', 'broke_before_contact') and commands.get(row['el']) == 'spartiates':
                seen.setdefault('guard', t)
            elif kind == 'repulsed':
                repulsed.add(row['el'])
            elif kind == 'zone' and row['side'] == BOEOTIAN and row['text'].endswith(' take spartan_camp'):
                seen.setdefault('taken', t)
                seen['last_taken'] = t
                if 'stand' in seen and t > seen['stand']:
                    seen.setdefault('lost_stand', t)
            continue
        if row['type'] == 'end':
            end = row.get('t')
            seen['winner'] = row.get('winner', '–') or 'draw'
            for side in row.get('sides', []):
                if side['id'] == 'spartan':
                    seen['dead'] = side.get('killed')
                    seen['break'] = side.get('broke')
            continue
        if row['type'] != 'snap':
            continue
        t = row['t']
        if last is not None and t < last:
            raise ValueError('snapshots are out of time order')
        if first is None:
            first = t
        last = t
        els = {e['i']: e for e in row['els']}
        commands.update((i, e['c']) for i, e in els.items())
        cmds = row.get('cmds', {})
        right = cmds.get('lac_right', {})
        if right.get('k') == 'Attack' and right.get('tg') == 'theban_column':
            seen.setdefault('wheel', t)
        allies = cmds.get('spartan_allies', {})
        if allies.get('k') == 'Withdraw':
            seen.setdefault('withdraw', t)
            goal = allies.get('tg') or ''
            if ',' in goal:
                x, y = map(float, goal.split(','))
                if in_camp((x, y)):
                    seen.setdefault('camp_order', t)
                elif 'camp_order' in seen and y > SCENARIO['map']['height']:
                    seen.setdefault('diverted', t)

        for cmd in ('spartan_army', 'spartan_allies'):
            pos, formed = trace.command_sample(cmds.get(cmd, {}), els.values(), GROUPS[cmd])
            seen[cmd] = ('absent' if pos is None else 'unknown' if formed is None else 'fleeing' if not formed else
                         'camp' if in_camp(pos) else 'outside')
        for e in els.values():
            if e['c'] == 'spartiates' and 'guard' not in seen:
                # A controlled repulse also uses Routing. Modern snapshots
                # distinguish Moving from Fleeing. Events cover older files.
                if e['st'] != 'Routing':
                    repulsed.discard(e['i'])
                if e['st'] == 'Broken' or (e['st'] == 'Routing' and e['i'] not in repulsed
                                           and e.get('a', 'Fleeing') == 'Fleeing'):
                    seen['guard'], seen['guard_since'] = t, guard_seen
                elif e['st'] != 'Routing' or e['i'] in repulsed:
                    guard_seen = t
            for j, _ in e.get('k', []):
                if j not in els:
                    continue
                a, b = e, els[j]
                if b['c'] in ('theban_column', 'sacred_band', 'boeotian_cav'):
                    a, b = b, a
                if a['c'] == 'boeotian_cav' and b['c'] == 'spartan_cav':
                    seen.setdefault('horse', t)
                if a['c'] not in ('theban_column', 'sacred_band') or b['c'] not in WING:
                    continue
                seen['last_camp' if in_camp((b['x'], b['y'])) else 'last_field'] = t
                if a['c'] == 'theban_column' and b['c'] == 'spartiates':
                    seen.setdefault('column', t)
                    seen.setdefault('guard_cohesion', b.get('C'))
                if a['c'] == 'sacred_band' and b['c'] == 'lac_right':
                    seen.setdefault('band', t)
                    seen.setdefault('cohesion', b.get('C'))

        men = camp_sample(els.values())
        seen['camp_last'] = men
        if t == CAMP_SAMPLE:
            seen['camp_1430'] = men
        if 'guard' in seen and t > seen['guard']:
            if right_holds(men):
                seen.setdefault('stand', t)
            elif 'stand' in seen:
                seen.setdefault('lost_stand', t)

    if first is None or 'theban_column' not in commands.values():
        raise ValueError('expected Leuctra snapshots including the Theban column')
    # A run stopped with --until also emits an end record. A cropped file
    # can retain that record while missing the last frame or deployment.
    seen['partial'] = first != 0 or last < END or last != end
    seen['last'] = last
    first_hit = min((seen['king', k] for k in ('wounded', 'killed') if ('king', k) in seen), default=None)
    seen['king_order'] = versus_flight(seen, first_hit)
    seen['deinon_order'] = versus_flight(seen, seen.get(('deinon', 'killed')))
    seen['retention'] = camp_retention(seen)
    return seen


def flags(s):
    if s['partial']:
        yield 'partial recording'
    if 'horse' in s and 'column' in s:
        if s['horse'] > s['column']:
            yield 'horse contact observed after column'
        elif s['horse'] == s['column']:
            yield 'horse and column order unresolved'
    if 'wheel' in s and 'band' in s:
        if s['wheel'] < s['band']:
            yield 'wheel ordered before observed Band contact'
        elif s['wheel'] == s['band']:
            yield 'wheel and Band contact order unresolved'
    if s['king_order'] in ('absent', 'after'):
        yield 'guard fled before any recorded king casualty'
    if s['deinon_order'] in ('absent', 'after'):
        yield 'no Deinon death by guard flight'
    if ('pelopidas', 'killed') in s:
        yield 'Pelopidas killed'
    if 'diverted' in s:
        yield 'allied camp order replaced by an off-map goal'
    if 'taken' in s:
        yield 'Boeotians took camp'


def report(runs):
    def clock(t):
        return '–' if t is None else trace.clock_string(START + t)

    def contact(s, key, cohesion):
        value = s.get(cohesion)
        return clock(s.get(key)) + (f' ({value:.2f})' if value is not None else '')

    def strength(men):
        if men is None:
            return '–'
        return ' / '.join(f'{men[k]:.0f}' for k in ('spartan_army', 'spartan_allies', 'spartan_cav', 'boeotian'))

    complete = [s for _, s in runs if not s['partial']]
    flights = [s for s in complete if 'guard' in s]
    summary = f'Complete runs {len(complete)}/{len(runs)}. Guard flight was observed in {len(flights)}.'
    if flights:
        summary += (f' The king was wounded or killed before flight in {sum(s["king_order"] == "before" for s in flights)}/{len(flights)}'
                    f' of those runs. Deinon died before flight in {sum(s["deinon_order"] == "before" for s in flights)}/{len(flights)}.'
                    f' The right held camp after flight through the end in {sum(s["retention"] == "held" for s in flights)}/{len(flights)}.')
    lines = ['# Leuctra replay audit (unscored)', '',
             summary, '',
             'The first observed contacts show Spartan cohesion in parentheses. Guard denotes the model’s '
             '700 Spartiates. Times use the scenario clock. Brief contacts and orders can fall between '
             'samples. Dashes mean no observation.', '',
             '| Run | Winner | Horse | Column vs guard | Band vs outer right | Wheel order | Spartan side dead |',
             '|---|---|---|---|---|---|---|']
    for name, s in runs:
        dead = '–' if s.get('dead') is None else f"{s['dead']:.0f}"
        lines.append('| ' + ' | '.join([name, s.get('winner', '–'), clock(s.get('horse')),
                     contact(s, 'column', 'guard_cohesion'), contact(s, 'band', 'cohesion'),
                     clock(s.get('wheel')), dead]) + ' |')
    lines.extend(['', 'W and K denote recorded wounds and deaths. The order columns compare the first king '
                  'casualty and Deinon’s death with guard flight. Same-tick events have no known order. '
                  'Without a rout event, the first fleeing sample only bounds the time of flight. '
                  'Controlled repulses are excluded. '
                  'Allied withdrawal is the first observed withdrawal order.', '',
                  '| Run | Cleombrotus | Deinon | Pelopidas | Guard flight | King vs flight | Deinon vs flight | '
                  'Allied withdrawal | Army break |', '|---|---|---|---|---|---|---|---|---|'])
    for name, s in runs:
        def fate(who):
            return ', '.join(k[0].upper() + ' ' + clock(s[who, k])
                             for k in ('wounded', 'killed') if (who, k) in s) or '–'

        lines.append('| ' + ' | '.join([name, *(fate(k) for k in ('king', 'deinon', 'pelopidas')),
                     clock(s.get('guard')), s['king_order'], s['deinon_order'],
                     clock(s.get('withdraw')), clock(s.get('break'))]) + ' |')
    lines.extend(['', 'Camp counts give rounded fighting strength by body centre in this order — Spartan right, '
                  'allies, Spartan cavalry, Boeotians. A stand requires a sample strictly after guard flight '
                  'with men of the right inside camp and over 75% of all fighters there on the Spartan side. '
                  'Held means this continued at every later sample through the end with no recorded Boeotian '
                  'takeover. A single final sighting cannot show retention.', '',
                  '| Run | Men at 14:30 | Men at last sample | First stand after flight | First lapse | Retention |',
                  '|---|---|---|---|---|---|'])
    for name, s in runs:
        lines.append('| ' + ' | '.join([name, strength(s.get('camp_1430')), strength(s['camp_last']),
                     *(clock(None if s['partial'] else s.get(k)) for k in ('stand', 'lost_stand')),
                     s['retention']]) + ' |')
    lines.extend(['', 'Last contacts between the Theban column or Band and the Spartan right use the '
                  'Spartan body centre. The right and allied locations here use command centres at the last sample.', '',
                  '| Run | Last outside camp | Last in camp | Camp taken | Last sample | '
                  'Right | Allies | Sequence notes |', '|---|---|---|---|---|---|---|---|'])
    for name, s in runs:
        lines.append('| ' + ' | '.join([name, *(clock(s.get(k)) for k in
                     ('last_field', 'last_camp', 'taken', 'last')), s['spartan_army'],
                     s['spartan_allies'], ', '.join(flags(s)) or '–']) + ' |')
    lines.extend(['', 'Xenophon, *Hellenica* 6.4.13–15, places the king’s evacuation alive and Deinon’s '
                  'death before the guard gives way, then a retreat to camp. Diodorus 15.55–56 places '
                  'the king’s death in the fighting. Plutarch, *Pelopidas* 23–24, has Pelopidas catch '
                  'the extending wing and survive. Flight, wounds and orders are proxies for these events.'])
    return '\n'.join(lines)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('snap', type=Path, nargs='+', help='Leuctra JSONL files from battlesim run --snap')
    args = parser.parse_args()
    runs = []
    for path in args.snap:
        try:
            with path.open(encoding='utf-8') as stream:
                runs.append((path.name.replace('|', r'\|'), audit(stream)))
        except (OSError, ValueError, KeyError, TypeError) as exc:
            parser.error(f'{path} ({exc})')
    print(report(runs))
