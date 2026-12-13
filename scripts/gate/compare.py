"""Compare a complete 24-seed gate. Only --evaluate may create or resume chunks."""
import argparse
from hashlib import sha256
import json
import math
import os
from pathlib import Path
from statistics import mean
import struct
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from analysis import fidelity_report, weight_audit


RUNS = 4
OFFSETS = range(0, 24, RUNS)
CHUNKS = {f'{side}/c{offset}.json': (side, offset) for offset in OFFSETS for side in 'vb'}


def validate_tuning(raw):
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError(f'duplicate tuning key {key!r}')
            result[key] = value
        return result

    def finite(token):
        value = float(token)
        if not math.isfinite(value):
            raise ValueError(f'nonfinite tuning number {token}')
        # A finite Python float can still overflow the engine's f32 tuning fields.
        try:
            struct.pack('!f', value)
        except OverflowError as exc:
            raise ValueError(f'nonfinite tuning number in f32: {token}') from exc
        return value

    parsed = json.loads(raw, object_pairs_hook=unique, parse_constant=finite,
                        parse_float=finite, parse_int=finite)
    if not isinstance(parsed, dict):
        raise ValueError('expected a JSON object for candidate tuning')


def inputs(tune, binary):
    """Hash the actual inputs, including uncommitted changes and external elevation data."""
    def digest(path):
        return sha256(path.read_bytes()).hexdigest()

    paths = sorted(Path('scenarios').glob('*.json'))
    if not paths:
        raise ValueError('no training scenarios, run the gate from the repository root')
    candidate = tune.read_bytes()
    validate_tuning(candidate)
    sources = set(Path('crates/sim/data').glob('*.json'))
    for scenario in paths:
        terrain = json.loads(scenario.read_bytes()).get('map', {}).get('dem')
        if terrain:
            sources.add(scenario.parent / terrain['file'])
    return dict(binary=digest(binary), tuning=sha256(candidate).hexdigest(),
                scenarios={p.stem: digest(p) for p in paths},
                data={str(p): digest(p) for p in sorted(sources)},
                eval_inv='BSIM_EVAL_INV' in os.environ)


def publish(path, raw):
    tmp = path.with_suffix(path.suffix + '.tmp')
    tmp.write_bytes(raw)
    tmp.replace(path)


def validate(raw, offset, names):
    doc = json.loads(raw)
    if doc['seed0'] != offset or doc['runs'] != RUNS:
        raise ValueError(f'expected seed0={offset} and runs={RUNS}')
    # Check allocations in each source chunk before averaging can hide a bad score.
    weight_audit.report(doc)
    rows = fidelity_report.merge(doc['battles'])
    if rows.keys() != names:
        raise ValueError(f'battle set differs from manifest: {sorted(rows.keys() ^ names)}')
    return rows


def gate(out, evaluate=None):
    """Resume only verified chunks. The default is a read-only, complete comparison."""
    manifest = out / 'manifest.json'
    if evaluate:
        tune, binary = evaluate
        current = inputs(tune, binary)
        out.mkdir(exist_ok=True, parents=True)
        if not manifest.exists():
            if any(out.iterdir()):
                raise ValueError('nonempty output without a manifest, choose a fresh gate directory')
            publish(manifest, json.dumps(dict(format=1, inputs=current, chunks={})).encode())

    state = json.loads(manifest.read_bytes())
    saved, hashes = state['inputs'], state['chunks']
    if (state.get('format') != 1 or not isinstance(hashes, dict)
            or set(saved) != {'binary', 'tuning', 'scenarios', 'data', 'eval_inv'}
            or not isinstance(saved['scenarios'], dict) or not isinstance(saved['data'], dict)):
        raise ValueError('invalid gate manifest')
    if evaluate and current != saved:
        raise ValueError('gate inputs changed, choose a fresh output directory')
    names = saved['scenarios'].keys()
    expected = CHUNKS.keys()
    found = {str(p.relative_to(out)) for side in 'bv' for p in (out / side).glob('*')
             if not p.name.endswith('.json.tmp')}
    if not names or hashes.keys() - expected or found - hashes.keys():
        raise ValueError('unexpected or unverified gate chunks')
    if not evaluate and found != expected:
        raise ValueError(f'incomplete gate, missing {sorted(expected - found)}')

    parts = {'v': [], 'b': []}
    # Reject stale or inconsistent partial runs before launching more work.
    first = None
    for key in sorted(CHUNKS, key=lambda k: k not in found):
        side, offset = CHUNKS[key]
        path = out / key
        if key in found:
            raw = path.read_bytes()
            if sha256(raw).hexdigest() != hashes[key]:
                raise ValueError(f'{key} differs from its recorded checksum')
        else:
            print(f'evaluating {key}', file=sys.stderr, flush=True)
            tuning = tune.read_text(encoding='utf-8') if side == 'v' else ''
            cmd = [binary.resolve(), 'eval', *(f'scenarios/{name}.json' for name in names),
                   '--runs', str(RUNS), '--seed0', str(offset), '--json']
            raw = subprocess.run(cmd, check=True, stdout=subprocess.PIPE,
                                 env=dict(os.environ, BSIM_TUNE=tuning)).stdout
            if inputs(tune, binary) != saved:
                raise ValueError(f'gate inputs changed during {key}, discarding chunk')

        try:
            rows = validate(raw, offset, names)
            if first is None:
                first = rows
            else:
                for name, row in rows.items():
                    if row['scoring_version'] != first[name]['scoring_version']:
                        raise ValueError('scoring_version differs between chunks')
                    if set(row.get('outcome_checks', ())) != set(first[name].get('outcome_checks', ())):
                        raise ValueError('outcome_checks differ between chunks')
                    pair = [(first[name], RUNS), (row, RUNS)]
                    fidelity_report.group_rows(pair, 'aspects', 'aspect', fidelity_report.ASPECT_FIELDS)
                    fidelity_report.group_rows(pair, 'checkpoints', 'id', fidelity_report.CHECK_FIELDS)
        except (KeyError, TypeError, ValueError) as exc:
            raise ValueError(f'{key}: {exc}') from exc
        parts[side].extend(rows.values())

        if key not in found:
            # Publish the hash first. A missing file after interruption can be regenerated.
            path.parent.mkdir(exist_ok=True)
            hashes[key] = sha256(raw).hexdigest()
            publish(manifest, json.dumps(state, indent=2).encode())
            publish(path, raw)

    base, variant = (fidelity_report.merge(parts[side]) for side in 'bv')
    detail = fidelity_report.compare_section(base, variant, 'Gate variant against defaults')
    before = mean(b['fidelity'] for b in base.values())
    after = mean(b['fidelity'] for b in variant.values())
    version = next(iter(base.values()))['scoring_version']
    summary = (f'{len(OFFSETS)} paired chunks ({len(OFFSETS) * RUNS} seeds), {len(base)} battles ({version})\n'
               f'  SUM {(after - before) * len(base):+.3f}   mean {before:.3f} -> {after:.3f}')
    return f'{summary}\n\n{detail}'


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--evaluate', type=Path, nargs=2, metavar=('TUNE', 'BIN'))
    args = parser.parse_args()
    try:
        text = gate(args.output, args.evaluate)
        if args.evaluate:
            publish(args.output / 'score.txt', (text + '\n').encode())
        print(text)
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as exc:
        parser.error(str(exc))
