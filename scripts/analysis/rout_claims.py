#!/usr/bin/env python3
"""Check the historical rout inventory and compare matched first crossings.

    python3 scripts/analysis/rout_claims.py
    python3 scripts/analysis/rout_claims.py run.jsonl [more.jsonl ...]
    python3 scripts/analysis/rout_claims.py --json run.jsonl

Inputs come from crates/sim/examples/rout_audit.rs. No score is replaced.
"""
import argparse
from collections import Counter
import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / 'docs/research/audit/rout_claims.csv'


def inventory():
    """Classification is by authored claim, independent of the observed pass."""
    with CATALOG.open(encoding='utf-8', newline='') as source:
        entries = list(csv.DictReader(source))
    claims = {(row['scenario'], row['id']): row for row in entries}
    if len(claims) != len(entries) or any(not r['evidence_needed'] or not r['intent'] for r in entries):
        raise ValueError('duplicate or incomplete rout classification')
    expected = set()
    for path in (ROOT / 'scenarios').glob('*.json'):
        for cp in json.loads(path.read_text(encoding='utf-8'))['checkpoints']:
            if cp['kind'] == 'routs':
                expected.add((path.stem, cp['id']))
    if expected != claims.keys():
        raise ValueError(f'rout inventory differs for {sorted(expected ^ claims.keys())}')
    return claims


def crossing(samples, check, metric):
    """Use the same first-ever threshold and inclusive window as CheckTest::Routs."""
    spec = check['test']
    start, end = check['from_s'], check['to_s']
    first = next((s for s in samples if s[metric] is not None and s[metric] >= spec['frac']), None)
    peak = max((s[metric] for s in samples if start <= s['t'] <= end and s[metric] is not None),
               default=None)
    inside = first is not None and start <= first['t'] <= end
    if spec['never']:
        windowed = spec['from'] is not None or spec['to'] is not None
        passed = first is None or (windowed and not inside)
    else:
        passed = inside
    if peak is None and metric != 'legacy':
        passed = None
    return dict(t=first and first['t'], clock=first and first['clock'], passed=passed, peak=peak)


def compare(run, claims):
    if run['diagnostic'] != 'active-flight-v1':
        raise ValueError('unsupported flight observation version')
    path = Path(run['scenario'])
    for cp in run['checks']:
        spec = cp['test']
        if spec['kind'] != 'routs':
            raise ValueError(f"{cp['id']} is not a rout check")
        samples = run['commands'][spec['command']]
        if (not samples or samples[0]['t'] != 0 or samples[-1]['t'] != run['summary']['t']
                or any(a['t'] >= b['t'] for a, b in zip(samples, samples[1:]))):
            raise ValueError(f"{cp['id']} needs complete ordered history")
        rows = {name: crossing(samples, cp, name) for name in ('legacy', 'flight', 'formations')}
        legacy = rows['legacy']
        if legacy['t'] != cp['event_s'] or legacy['passed'] != cp['pass']:
            raise ValueError(f"{cp['id']} disagrees with the recorded judge")
        at = next((s for s in samples if s['t'] == cp['event_s']), None)
        intent = 'control' if path.parent.name == 'tests' else claims[path.stem, cp['id']]['intent']
        yield dict(scenario=path.stem, seed=run['seed'], id=cp['id'], intent=intent,
                   test=spec, scoring_version=run['scoring_version'], diagnostic=run['diagnostic'],
                   at_legacy=at, **rows)


def reading(result):
    if result['passed'] is None:
        return 'unmeasured'
    verdict = 'pass' if result['passed'] else 'fail'
    return f"{verdict} ({result['clock'] or 'no crossing'})"


def report(rows):
    yield '| Scenario | Seed | Claim | Intent | Judge | Active flight | Fleeing formations | Flight at judge crossing | Peak flight in window |'
    yield '|---|---:|---|---|---|---|---|---:|---:|'
    for row in rows:
        peak = row['flight']['peak']
        at = row['at_legacy']
        yield '| ' + ' | '.join([
            row['scenario'], str(row['seed']), row['id'], row['intent'],
            *(reading(row[k]) for k in ('legacy', 'flight', 'formations')),
            '—' if at is None or at['flight'] is None else f"{100*at['flight']:.2f}%",
            'unmeasured' if peak is None else f'{100*peak:.2f}%',
        ]) + ' |'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('records', nargs='*', type=Path)
    parser.add_argument('--json', action='store_true')
    args = parser.parse_args()
    try:
        claims = inventory()
        if not args.records:
            counts = Counter(r['intent'] for r in claims.values())
            print(json.dumps(dict(total=len(claims), intents=counts), sort_keys=True))
            return
        rows, seen, versions = [], set(), set()
        for path in args.records:
            before = len(seen)
            with path.open(encoding='utf-8') as records:
                for line in records:
                    run = json.loads(line)
                    key = (Path(run['scenario']).stem, run['seed'])
                    if key in seen:
                        raise ValueError(f'duplicate battle and seed {key}')
                    seen.add(key)
                    versions.add(run['scoring_version'])
                    rows.extend(compare(run, claims))
            if len(seen) == before:
                raise ValueError(f'empty recording {path}')
        if len(versions) != 1 or not rows:
            raise ValueError('use one score version and at least one rout check per report')
        if args.json:
            print(json.dumps(rows, indent=2))
        else:
            print(f'Judge {versions.pop()}, diagnostic active-flight-v1\n')
            print('\n'.join(report(rows)))
    except (OSError, KeyError, ValueError, TypeError) as exc:
        parser.error(str(exc))


if __name__ == '__main__':
    main()
