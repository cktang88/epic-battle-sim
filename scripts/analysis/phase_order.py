"""Unscored chronology checks. Each observation compares two events in the same replay."""
import json
import math
from pathlib import Path


def read_claims():
    directory = Path(__file__).resolve().parents[2] / 'docs/research/audit'
    claims = {}
    for group in ('ancient', 'landmarks', 'macedonian', 'medieval'):
        for claim in json.loads((directory / f'order_{group}.json').read_text(encoding='utf-8')):
            name = claim['battle']
            if name in claims or claim['before'] == claim['after']:
                raise ValueError(f'{name} needs one distinct chronological pair')
            claims[name] = claim
    return claims


def validate_times(check, runs):
    times = check.get('event_times_s')
    if times is None:
        return
    if not isinstance(times, list) or len(times) != runs or any(
            t is not None and (type(t) not in (int, float) or t < 0 or not math.isfinite(t))
            for t in times):
        raise ValueError(f"{check['id']} has invalid per-seed event times")


def classify(first, second, first_kind='engagement', second_kind='engagement'):
    """Rout thresholds are sampled each minute. Never assign an order across overlapping intervals."""
    if first is None or second is None:
        return 'missing'

    def earliest(t, kind):
        return max(0, t - 60) if kind == 'routs' else t

    if first < earliest(second, second_kind):
        return 'ordered'
    if second < earliest(first, first_kind):
        return 'reversed'
    return 'unresolved'


def compare_order(battle, claim):
    if battle['scenario'] != claim['battle']:
        raise ValueError('event pair belongs to another scenario')
    checks = {cp['id']: cp for cp in battle['checkpoints']}
    if len(checks) != len(battle['checkpoints']):
        raise ValueError('duplicate checkpoint IDs')
    pair = [checks.get(claim[k]) for k in ('before', 'after')]
    if any(not cp or cp.get('event_times_s') is None for cp in pair):
        return None  # Archived reports cannot establish order from independently selected medians.
    kinds = []
    for cp in pair:
        test = cp.get('test') or {}
        kind = test.get('kind')
        if kind == 'engagement':
            valid = (test.get('state') == 'first_contact' and test.get('from') is None
                     and test.get('to') is None)
        else:
            valid = kind in ('contact', 'army_breaks', 'routs', 'leader_killed')
        if not valid or test.get('never'):
            raise ValueError(f"{cp['id']} does not establish the first occurrence of an expected event")
        validate_times(cp, battle['runs'])
        kinds.append(kind)
    return [classify(a, b, *kinds) for a, b in zip(*(cp['event_times_s'] for cp in pair))]


def order_section(battles, baseline=None):
    claims = read_claims()
    rows = []
    warnings = []
    for name in sorted(battles.keys() & claims.keys()):
        claim = claims[name]
        observed = compare_order(battles[name], claim)
        previous = compare_order(baseline[name], claim) if baseline else None
        if observed is None:
            rows.append(f"| {name} | {claim['claim']} | – | – | – | – |")
            continue
        counts = ' | '.join(str(observed.count(k)) for k in ('ordered', 'reversed', 'unresolved', 'missing'))
        rows.append(f"| {name} | {claim['claim']} | {counts} |")
        if baseline:
            if previous is None:
                warnings.append(f'- {name} has no paired baseline event times.')
                continue
            lost = sum(a == 'ordered' and b != 'ordered' for a, b in zip(previous, observed))
            gained = sum(a != 'ordered' and b == 'ordered' for a, b in zip(previous, observed))
            if lost or gained:
                warnings.append(f'- {name} lost support for the sequence in {lost} paired runs and gained it in {gained}.')
    if not rows:
        return []
    title = 'Paired event order in the variant' if baseline else 'Event order'
    return [f'### {title} (unscored)', '',
            'One cited pair per battle. Counts compare events within each seed. Ties and overlapping '
            'rout sampling intervals are unresolved. Missing means an event was absent. Dashes mean '
            'per-seed data were unavailable. Some orders already depend on earlier events.', '',
            '| battle | historical sequence | ordered | reversed | unresolved | missing |',
            '|---|---|---|---|---|---|', *rows, '', *warnings, '']
