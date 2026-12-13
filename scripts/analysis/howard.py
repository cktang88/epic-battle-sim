#!/usr/bin/env python3
"""Summarise Cowpens eval chunks, optionally joining single-run order and event logs."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
from statistics import median

if __package__:
    from . import battle_changes, fidelity_report
else:
    import battle_changes
    import fidelity_report


POSITION_S = 70 * 60  # 07:55 from 06:45
CONTACTS = ('k_71st_right', 'k_washington_dragoons', 'k_dragoons_militia')
ORDERS = ('withdraw', 'counterattack', 'intercept', 'against_line')


def orders(text):
    """The three local orders are immediate. Ignore later AI attacks and army retreats."""
    fired = set(re.findall(r'^ORD fire t=(\d+) idx=\d+ to=(\w+) kind=(\w+) ', text, re.M))
    if not any(cmd == 'brline' for _, cmd, _ in fired):
        raise ValueError('missing initial script trace, record with BSIM_ORDLOG=1')
    result = dict.fromkeys(ORDERS)
    for t, cmd, kind, target in re.findall(
            r'^ORD dist t=(\d+) cmd=(\w+) kind=(\w+) tgt=(.*)$', text, re.M):
        local = (t, cmd, kind) in fired
        if cmd == 'howard' and local and kind == 'Withdraw':
            key = 'withdraw'
        elif cmd == 'howard' and local and kind == 'Attack' and target == 'Some(Named("brline"))':
            key = 'counterattack'
        elif cmd == 'washington' and kind == 'Attack' and target == 'Some(Named("brline"))':
            # Morgan's order takes time to arrive and be processed.
            key = 'against_line'
        elif cmd == 'washington' and local and kind == 'Attack' and target == 'Some(Named("drag_r"))':
            key = 'intercept'
        else:
            continue
        if result[key] is None:
            result[key] = int(t)
    return result


def first_reverse(text):
    """A later rally can lead to a second reverse. Keep the first event and its attribution."""
    if ' [end] ' not in text:
        raise ValueError('incomplete Cowpens event log')
    match = re.search(r'^(\d\d:\d\d) \[(cav_gives_way|broke_before_contact|rout)\] '
                      r'17th Light Dragoons (.*)$', text, re.M)
    if not match:
        return None
    minute, kind, description = match.groups()
    return dict(minute=minute, kind=kind, description=description)


def trace(path, battle):
    if battle['runs'] != 1:
        raise ValueError('--traces needs one run per eval file')
    seed = battle['run_scores'][0]['seed']
    log = path.with_suffix('.log').read_text(encoding='utf-8')
    debug = path.with_suffix('.ord').read_text(encoding='utf-8')
    checks = {c['id']: c for c in battle['checkpoints']}
    passed = bool(checks['dp_howard_charges']['pass'])
    if ('PASS' if passed else 'FAIL') + ' dp_howard_charges ' not in log:
        raise ValueError(f'{path} and event log disagree on the 07:55 result')
    if any(int(s) != seed for s in re.findall(r'^INV s(\d+) ', debug, re.M)):
        raise ValueError(f'{path} and order log disagree on seed')
    return dict(seed=seed, **orders(debug), reverse=first_reverse(log), position_pass=passed,
                **{k: checks[k]['event_times_s'][0] for k in CONTACTS})


def times(values):
    observed = [v for v in values if v is not None]
    return dict(n=len(observed), median_s=median(observed) if observed else None)


def audit(files, traces=False):
    chunks = [battle_changes.battles(json.loads(p.read_text(encoding='utf-8')))['cowpens']
              for p in files]
    battle = fidelity_report.merge(chunks)['cowpens']
    checks = {c['id']: c for c in battle['checkpoints']}
    count = battle['runs']
    result = dict(runs=count, contacts={k: times(checks[k]['event_times_s']) for k in CONTACTS},
                  passes={k: round(count * checks[k]['pass'])
                          for k in (*CONTACTS, 'k_bayonet', 'dp_howard_charges')})
    result['mean_prisoners'] = {
        s['id']: dict(surrendered=s['surrendered_mean'], other=s['captured_mean'] - s['surrendered_mean'])
        for s in battle['sides']}
    if traces:
        rows = sorted((trace(p, b) for p, b in zip(files, chunks)), key=lambda row: row['seed'])
        result['orders'] = {k: times(row[k] for row in rows) for k in ORDERS}
        result['position_pass_without_prior_attack'] = [
            r['seed'] for r in rows if r['position_pass']
            and (r['counterattack'] is None or r['counterattack'] > POSITION_S)]
        result['first_reverses'] = Counter(
            r['reverse']['kind'] if r['reverse'] else 'unobserved' for r in rows)
        result['traces'] = rows
    return result


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('files', type=Path, nargs='+', help='disjoint eval JSON files from one build')
    parser.add_argument('--traces', action='store_true', help='read sibling .ord and .log files for each seed')
    args = parser.parse_args()
    try:
        print(json.dumps(audit(args.files, args.traces), indent=2))
    except (OSError, KeyError, ValueError, TypeError, IndexError) as exc:
        parser.error(str(exc))
