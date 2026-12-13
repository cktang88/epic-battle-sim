"""Append a verified origin/main measurement to its own scoring-version table."""
import argparse
from datetime import datetime, timezone
import json
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from analysis import weight_audit


def record(doc, revision, runs, log):
    if doc['seed0'] != 0 or doc['runs'] != runs:
        raise ValueError('expected seeds 1 through the requested run count')
    weight_audit.report(doc)
    version = doc['scoring_version']
    scores = {b['scenario']: b['fidelity'] for b in doc['battles']}
    names = sorted(scores)
    average = mean(scores.values())
    history = log.read_text(encoding='utf-8') if log.exists() else ''
    header = (f'## {version}\n\n'
              'Compare only rows with matching scoring versions, battles and seeds.\n\n'
              '| UTC | main | seeds | mean | ' + ' | '.join(names) + ' |\n'
              '|' + '---|' * (4 + len(names)) + '\n')
    stamp = datetime.now(timezone.utc).strftime('%Y-%m-%d %H:%M')
    with log.open('a', encoding='utf-8') as stream:
        if not history:
            stream.write('# Fidelity log for origin/main\n')
        last_table = history.rfind('## ')
        if last_table < 0 or not history.startswith(header, last_table):
            stream.write('\n' + header)
        stream.write(f'| {stamp} | {revision} | 1–{runs} | {average:.1f} | '
                     + ' | '.join(f'{scores[k]:.1f}' for k in names) + ' |\n')
    return f'{version}  mean {average:.2f}'


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('evaluation', type=Path)
    parser.add_argument('revision')
    parser.add_argument('runs', type=int)
    parser.add_argument('log', type=Path)
    args = parser.parse_args()
    try:
        print(record(json.loads(args.evaluation.read_bytes()), args.revision, args.runs, args.log))
    except (KeyError, TypeError, OSError, ValueError) as exc:
        parser.error(str(exc))
