"""Pair compact pod results by scoring version, scenario and seed interval."""
import argparse
from collections import Counter
from pathlib import Path
import re


HEADER = re.compile(r'# scoring_version (historical-v\d+(?:\.\d+)*) seed0 (\d+) runs (\d+) scenarios (\d+)')
STAGES = ((0, 4), (4, 4), (8, 8), (16, 8))


def read(path):
    lines = path.read_text(encoding='utf-8').splitlines()
    header = HEADER.fullmatch(lines[0]) if lines else None
    if not header:
        raise ValueError(f'{path} lacks a versioned result header')
    version, offset, runs, count = header.groups()
    offset, runs, count = map(int, (offset, runs, count))
    if not (0 < runs and offset + runs < 2**64 and count > 0 and len(lines) == count + 1):
        raise ValueError(f'{path} has an incomplete suite or invalid seed range')
    scores = {}
    for line in lines[1:]:
        name, value = line.split()
        score = float(value)
        if not name.endswith('.json') or name in scores or not 0 <= score <= 100:
            raise ValueError(f'{path} has an invalid or duplicate score for {name}')
        scores[name] = score
    return (version, offset, runs), scores


def compare(paths, staged=False):
    if not paths or len(paths) % 2 or len(paths) > (2 * len(STAGES) if staged else 2):
        raise ValueError('expected one baseline and variant per stage')
    base, variant = Counter(), Counter()
    version = names = first = None
    total = 0
    for i, (a, b) in enumerate(zip(paths[::2], paths[1::2])):
        metadata, left = read(a)
        other, right = read(b)
        v, offset, runs = metadata
        if v != other[0] or (version is not None and v != version):
            raise ValueError('different scoring versions')
        if metadata != other or (staged and (offset, runs) != STAGES[i]):
            raise ValueError('different or unexpected seed ranges')
        if left.keys() != right.keys() or (names is not None and names != left.keys()):
            raise ValueError('different scenario sets')
        if first is None:
            first = offset + 1
        version, names = v, left.keys()
        for key in names:
            base[key] += left[key] * runs
            variant[key] += right[key] * runs
        total += runs
    lines = [f'{version}  seeds {first}–{first + total - 1}  (rounded battle scores)']
    changes = {}
    for key in sorted(names):
        x, y = base[key] / total, variant[key] / total
        changes[key] = y - x
        lines.append(f'{key:<36} {x:6.1f} {y:6.1f} {y - x:+6.1f}')
    historical = [d for k, d in changes.items() if not k.startswith('tests/')]
    lines.append(f'sum delta {sum(changes.values()):+.1f}   real battles ({len(historical)}) {sum(historical):+.1f}')
    return '\n'.join(lines)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--staged', action='store_true', help='require consecutive podab stages from seed 1')
    parser.add_argument('results', nargs='+', type=Path)
    args = parser.parse_args()
    try:
        print(compare(args.results, args.staged))
    except (OSError, ValueError) as error:
        parser.error(f'{error}. Rerun both sides with fresh labels, matching seeds and the same scoring version.')
