#!/usr/bin/env python3
"""Compare Leuctra --snap JSONL recordings with the narrative sequence, without scoring."""
import argparse
import json
from pathlib import Path

if __package__:
    from . import position_trace as trace
else:
    import position_trace as trace


SCENARIO = json.loads((Path(__file__).resolve().parents[2] / 'scenarios/leuctra.json').read_text(encoding='utf-8'))
START = trace.seconds(SCENARIO['start'])
CAMP = next(z for z in SCENARIO['zones'] if z['id'] == 'spartan_camp')
BOEOTIAN = next(i for i, side in enumerate(SCENARIO['sides']) if side['id'] == 'boeotian')
GROUPS = trace.members(SCENARIO['oob'])
WING = GROUPS['spartan_army']
LEADERS = {'King Cleombrotus': 'king', 'Deinon the polemarch': 'deinon', 'Pelopidas': 'pelopidas'}


def in_camp(point):
    return all(abs(x - c) <= size / 2 for x, c, size in zip(point, CAMP['c'], CAMP['size']))


def audit(lines):
    """Stream events and sampled contacts. Ignore the end record's checkpoint results."""
    seen, commands = {}, {}
    first = last = None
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
            elif kind == 'zone' and row['side'] == BOEOTIAN and row['text'].endswith(' take spartan_camp'):
                seen.setdefault('taken', t)
            continue
        if row['type'] == 'end':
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
            if e['c'] == 'spartiates' and e['st'] in ('Routing', 'Broken'):
                seen.setdefault('guard', t)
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

    if first is None or 'theban_column' not in commands.values():
        raise ValueError('expected Leuctra snapshots including the Theban column')
    seen['partial'] = first > 0 or 'winner' not in seen
    seen['last'] = last
    return seen


def flags(s):
    if s['partial']:
        yield 'partial recording'
    if 'horse' in s and 'column' in s:
        if s['horse'] > s['column']:
            yield 'horse contact observed after column'
        elif s['horse'] == s['column']:
            yield 'horse and column order unresolved'
    if 'wheel' in s and 'band' in s and s['wheel'] < s['band']:
        yield 'wheel ordered before observed Band contact'
    if 'guard' in s and not s['partial']:
        hits = [s['king', k] for k in ('wounded', 'killed') if ('king', k) in s]
        if not hits or min(hits) > s['guard']:
            yield 'guard fled before any recorded king casualty'
        if s.get(('deinon', 'killed'), float('inf')) > s['guard']:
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

    lines = ['# Leuctra replay audit (unscored)', '',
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
    lines.extend(['', 'W and K denote recorded wounds and deaths. Allied withdrawal is the first observed '
                  'withdrawal order.', '',
                  '| Run | Cleombrotus | Deinon | Pelopidas | Guard flight | Allied withdrawal | Army break |',
                  '|---|---|---|---|---|---|---|'])
    for name, s in runs:
        def fate(who):
            return ', '.join(k[0].upper() + ' ' + clock(s[who, k])
                             for k in ('wounded', 'killed') if (who, k) in s) or '–'

        lines.append('| ' + ' | '.join([name, *(fate(k) for k in ('king', 'deinon', 'pelopidas')),
                     *(clock(s.get(k)) for k in ('guard', 'withdraw', 'break'))]) + ' |')
    lines.extend(['', 'Last contacts between the Theban column or Band and the Spartan right use the '
                  'Spartan body centre. Final locations use the two command centres at the last sample.', '',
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
