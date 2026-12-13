#!/usr/bin/env python3
"""Compare two historical-v3.7 eval JSON files, including changes hidden by ceilings.

    python3 scripts/analysis/battle_changes.py BASE.json VARIANT.json > changes.md

Use BSIM_EVAL_INV=1 for every-tick diagnostics. Scenario filenames may change
when testing different inputs if the battle names still match uniquely.
"""
import argparse
import json
from pathlib import Path

if __package__:
    from . import fidelity_report as report
    from .weight_audit import WINNER_METADATA_VERSION, index, number
else:
    import fidelity_report as report
    from weight_audit import WINNER_METADATA_VERSION, index, number


def battles(doc):
    if not isinstance(doc, dict) or doc.get('scoring_version') != WINNER_METADATA_VERSION:
        raise ValueError(f'expected scoring_version {WINNER_METADATA_VERSION}')
    rows = index(doc['battles'], 'scenario')
    for name, b in rows.items():
        if any(b.get(k) != doc[k] for k in ('seed0', 'runs', 'scoring_version')):
            raise ValueError(f'{name} disagrees with eval metadata')
        for cp in b['checkpoints']:
            # Only the engine-generated physical checks lack scenario test metadata.
            if not cp.get('test') and not (cp['aspect'] == 'physical' and cp['id'].startswith('phys_')):
                raise ValueError(f"{name} missing test for {cp['id']}")
        if not report.has_side_means(b):
            raise ValueError(f'{name} missing side means')
        for side in b['sides']:
            if (any(not number(side[k]) or side[k] < 0 for k in report.SIDE_MEANS)
                    or side['surrendered_mean'] > side['captured_mean']):
                raise ValueError(f'{name} invalid side means')
    # No duplicate scenarios, so merge validates each run ledger without pooling.
    return report.merge(doc['battles'])


def pairs(base, variant):
    """Use exact IDs first, then resolve renamed input files without guessing."""
    shared = base.keys() & variant.keys()
    matched = {key: variant[key] for key in shared}
    if base.keys() != variant.keys():
        def remaining(rows):
            items = [b for k, b in rows.items() if k not in shared]
            by_name = {b.get('name'): b for b in items if b.get('name')}
            if len(by_name) != len(items):
                raise ValueError('renamed scenarios require unique battle names')
            return by_name

        before, after = remaining(base), remaining(variant)
        if before.keys() != after.keys():
            raise ValueError('different battle sets')
        matched.update((b['scenario'], after[name]) for name, b in before.items())
    for key in sorted(base):
        yield base[key], matched[key]


def cell(value):
    return ' '.join(value.splitlines()).replace('|', r'\|')


def change(label, a, b):
    if any(v is not None and (not number(v) or v < 0) for v in (a, b)):
        raise ValueError(f'invalid {label}')
    left, right = ('unmeasured' if v is None else f'{v:,.2f}' for v in (a, b))
    delta = '—' if a is None or b is None else f'{b-a:+,.2f}'
    return f'| {label} | {left} | {right} | {delta} |'


def movement(base, variant):
    yield '| Movement | Base | Variant | Change |'
    yield '|---|---:|---:|---:|'
    runs = (base, variant)
    jitter = [b.get('jitter') or {} for b in runs]
    for label, rows, key in (
        ('Reversals per body-hour', jitter, 'reversals_per_body_hr'),
        ('Idle rotation, ° per body-minute', jitter, 'rotation_deg_per_body_min'),
        ('Line discordance, °', jitter, 'line_discordance_deg'),
        ('Unjustified idle body-minutes', runs, 'idle_bad_min'),
        ('Targeting issue body-minutes', runs, 'target_bad_min'),
        ('Enemy overlap, m²·s', runs, 'enemy_ovl_m2s'),
    ):
        yield change(label, *(b.get(key) for b in rows))

    hard = [b.get('hard_violations') for b in runs]
    for counts in hard:
        if counts is not None and (not isinstance(counts, dict) or
                                   any(not number(v) or v < 0 for v in counts.values())):
            raise ValueError('invalid hard_violations')
    yield change('Sampled hard violations per run',
                 *(sum(h.values()) if h is not None else None for h in hard))
    for key in sorted(set(hard[0] or {}) | set(hard[1] or {})):
        yield change(f'Hard violation, {cell(key)}', *(h.get(key, 0) if h is not None else None for h in hard))

    audits = [{r['seed']: r for r in b.get('invariant_violations') or []} for b in runs]
    seeds = audits[0].keys() & audits[1].keys()
    yield change(f'Every-tick violations ({len(seeds)}/{base["runs"]} paired seeds)',
                 *(sum(rows[s]['violations'] for s in seeds) if seeds else None for rows in audits))
    if audits[0].keys() != audits[1].keys():
        extras = [', '.join(f"seed {s} ({rows[s]['violations']})" for s in sorted(rows.keys() - seeds))
                  or '—' for rows in audits]
        yield f'| Unpaired seeds (violations) | {extras[0]} | {extras[1]} | — |'
    overlaps = [{s: counts for (_, s), counts in report.overlap_counts([b]).items()} for b in runs]
    seeds = overlaps[0].keys() & overlaps[1].keys()
    counts = [[rows[s] for s in seeds] for rows in overlaps]
    rates = [report.overlap_rate(rows) if rows else 'unmeasured' for rows in counts]
    totals = [sum(n for _, n in rows) for rows in counts]
    delta = '—'
    if all(totals):
        a, b = (sum(h for h, _ in rows) / n for rows, n in zip(counts, totals))
        delta = f'{100 * (b-a):+.2f} pp'
    yield f'| Self-overlap ({len(seeds)}/{base["runs"]} paired seeds) | {rates[0]} | {rates[1]} | {delta} |'


def section(base, variant):
    name = base['scenario']
    if [r['seed'] for r in base['run_scores']] != [r['seed'] for r in variant['run_scores']]:
        raise ValueError(f'{name} needs matching seeds')
    if set(base['outcome_checks']) != set(variant['outcome_checks']):
        raise ValueError(f'{name} has different outcome_checks')
    pair = [(b, b['runs']) for b in (base, variant)]
    report.group_rows(pair, 'checkpoints', 'id', report.CHECK_FIELDS)
    aspects = report.group_rows(pair, 'aspects', 'aspect', report.ASPECT_FIELDS)
    sides = report.group_rows(pair, 'sides', 'id')

    title = name if name == variant['scenario'] else f"{name} → {variant['scenario']}"
    yield f'## {cell(title)}'
    yield ''
    yield '| Score | Base | Variant | Change |'
    yield '|---|---:|---:|---:|'
    yield change('Uncapped', base['weighted_fidelity'], variant['weighted_fidelity'])
    yield change('Final', base['fidelity'], variant['fidelity'])
    yield ''
    yield '| Aspect | Base credit % | Variant credit % | Change (pp) | Change in uncapped points |'
    yield '|---|---:|---:|---:|---:|'
    for key, ((a, _), (b, _)) in sorted(aspects.items()):
        left, right = a['closeness'], b['closeness']
        yield (f'| {key} | {left:.2f} | {right:.2f} | {right-left:+.2f} | '
               f'{a["points_lost"] - b["points_lost"]:+.2f} |')
    yield ''
    yield '| Side mean per run | Base | Variant | Change |'
    yield '|---|---:|---:|---:|'
    for key, ((a, _), (b, _)) in sorted(sides.items()):
        for field in report.SIDE_MEANS:
            yield change(f'{cell(key)} {field.removesuffix("_mean")}', a[field], b[field])
    yield ''
    yield from movement(base, variant)
    yield ''


def compare(base, variant):
    before, after = battles(base), battles(variant)
    lines = [f'# {WINNER_METADATA_VERSION} battle changes, seeds {base["seed0"]+1}–{base["seed0"]+base["runs"]}',
             '', 'Changes are variant minus base. Final scores include each seed’s outcome ceiling. '
             'Aspect points use the uncapped weights. Captures include surrenders. '
             'Self-overlap shows affected / eligible formation-ticks.', '']
    for a, b in pairs(before, after):
        lines.extend(section(a, b))
    return '\n'.join(lines)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('base', type=Path)
    parser.add_argument('variant', type=Path)
    args = parser.parse_args()
    try:
        print(compare(*(json.loads(path.read_text(encoding='utf-8')) for path in (args.base, args.variant))))
    except (OSError, KeyError, TypeError, ValueError) as exc:
        parser.error(str(exc))
