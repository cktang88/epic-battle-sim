#!/usr/bin/env python3
"""Compare two readings of Norman wing order with a Hastings --snap recording.

This is an unscored diagnostic. See docs/research/audit/competing_accounts.md.
"""
import argparse
from bisect import bisect_left
import json
import math
from pathlib import Path

if __package__:
    from . import position_trace as trace
else:
    import position_trace as trace


SCENARIO = Path(__file__).resolve().parents[2] / 'scenarios' / 'hastings.json'
COMMANDS = ('breton', 'centre', 'franco')
# Freeze the comparison before examining the recording. Exclude the 09:00 setup.
CLOCKS = ('10:15', '12:00', '15:30')
CLAIMS = ('centre_between', 'william_of_poitiers', 'carmen')
NOTE = ('Clocks are reconstructed. 10:15 represents the early assault. Later rows extend '
        'the same wing order and may compare different phases. No fidelity points are assigned.')


def compare(scenario, lines):
    """Keep each interpretation fixed across all three reconstructed clocks."""
    start = trace.seconds(scenario['start'])
    groups = trace.members(scenario['oob'])
    anchors = {(cp['command'], cp['at']) for cp in scenario['checkpoints']
               if cp['kind'] == 'disposition' and cp.get('aspect') != 'setup'
               and cp.get('facing') == 0}
    if any((cmd, at) not in anchors for cmd in COMMANDS for at in CLOCKS):
        raise ValueError('expected north-facing Hastings disposition checkpoints')

    breaks = {}

    def recording():
        for line in lines:
            if '"end"' in line:
                record = json.loads(line)
                if record['type'] == 'end':
                    breaks.update((s['id'], s['broke']) for s in record.get('sides', [])
                                  if 'broke' in s)
            yield line

    tracks = [(cmd, 'command') for cmd in COMMANDS]
    times, series = trace.read_samples(recording(), groups, tracks)
    rows = []
    for at in CLOCKS:
        t = trace.seconds(at) - start
        i = bisect_left(times, t)
        bracket = []
        if i < len(times) and times[i] == t:
            bracket = [t]
        elif 0 < i < len(times):
            bracket = [times[i - 1], times[i]]
        positions, samples = {}, {}
        for (cmd, _), values in series.items():
            status, point = trace.sample(times, values, t)
            if point is not None:
                if values[i].formed is not True:
                    status = 'fugitives' if values[i].formed is False else 'unknown_basis'
                elif not math.isfinite(point[0]):
                    raise ValueError(f'non-finite east coordinate for {cmd} at {at}')
                else:
                    positions[cmd] = point[0]
            samples[cmd] = status

        def offset(cmd):
            if cmd in positions and 'centre' in positions:
                return positions[cmd] - positions['centre']
            return None

        b, f = offset('breton'), offset('franco')
        # Missing or exactly tied centroids cannot establish strict wing order.
        if b is None or f is None or b == 0 or f == 0:
            between = wp = carmen = None
        else:
            wp, carmen = b < 0 < f, f < 0 < b
            between = min(b, f) < 0 < max(b, f)
        rows.append(dict(clock=at, elapsed_s=t, sample_times_s=bracket, samples=samples,
                         sides_already_broken=sorted(k for k, v in breaks.items() if v is not None and v <= t),
                         breton_east_m=b, franco_east_m=f, centre_between=between,
                         william_of_poitiers=wp, carmen=carmen))

    def consistent(claim):
        states = [r[claim] for r in rows]
        if False in states:
            return False
        return None if None in states else True

    return dict(note=NOTE, start=scenario['start'], break_times_s=breaks, rows=rows,
                all_clocks={key: consistent(key) for key in CLAIMS})


def report(result):
    def answers(row):
        words = {True: 'yes', False: 'no', None: 'unknown'}
        return ' '.join(f'{words[row[key]]:>8}' for key in CLAIMS)

    def metres(x):
        return f'{x:+10.4g}' if x is not None else '         -'

    lines = ['Hastings, metres east of the Norman centre. Negative is Norman left.',
             'William of Poitiers (WP) places the Bretons left. The Carmen reading places them right.',
             'Both require the centre between the wings. Inspect small offsets for near ties.',
             result['note'], 'Clock     Breton     Franco  Between       WP   Carmen  Sample and phase']
    for row in result['rows']:
        samples = row['samples']
        detail = (next(iter(samples.values())) if len(set(samples.values())) == 1 else
                  ', '.join(f'{cmd} {status}' for cmd, status in samples.items()))
        if len(row['sample_times_s']) == 2:
            detail += ' over ' + '–'.join(f'{t:g}' for t in row['sample_times_s']) + ' s'
        if row['sides_already_broken']:
            start = trace.seconds(result['start'])
            broken = [f"{k} {trace.clock_string(start + result['break_times_s'][k])}"
                      for k in row['sides_already_broken']]
            detail += ', after army break (' + ', '.join(broken) + ')'
        elif not result['break_times_s']:
            detail += ', army break history unavailable'
        lines.append(f"{row['clock']} {metres(row['breton_east_m'])} {metres(row['franco_east_m'])} "
                     f"{answers(row)}  {detail}")
    lines.append(f"All clocks combined         {answers(result['all_clocks'])}")
    return '\n'.join(lines)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--snap', required=True, type=Path, help='Hastings JSONL from battlesim run --snap')
    parser.add_argument('--json', action='store_true', help='retain full precision and per-command sample status')
    args = parser.parse_args()
    try:
        with args.snap.open(encoding='utf-8') as stream:
            result = compare(json.loads(SCENARIO.read_text(encoding='utf-8')), stream)
        print(json.dumps(result, indent=2) if args.json else report(result))
    except (ValueError, KeyError, TypeError, OSError) as exc:
        parser.error(str(exc))
