"""Check how a shared spatial reference affects uncapped weighted points."""
from collections import defaultdict
from math import fsum


def _weighted_points(battle):
    if 'weighted_fidelity' in battle:
        return battle['weighted_fidelity']
    if battle.get('outcome_checks'):
        raise ValueError('shared witness analysis requires weighted_fidelity for outcome-limited reports')
    return battle['fidelity']  # Legacy reports had no outcome ceiling.


def witness_sensitivity(variant, base):
    """Return (clock, witness, checkpoint IDs, variant − base weighted points) per group.

    The caller pairs seeds, checkpoint definitions and grading. Each trial starts
    from the original battle, combining only one group. A 'between' check can
    belong to two trials. The disposition budget stays fixed even if collapsing
    the group would take its grade evidence below six. The diagnostic uses
    uncapped points because checkpoint means cannot recover how each seed's
    outcome ceiling would affect the adjusted score.
    """
    groups = defaultdict(set)
    disposition = {}
    for cp in variant['checkpoints']:
        if cp['aspect'] != 'disposition':
            continue
        disposition[cp['id']] = cp
        test = cp.get('test') or {}
        relation = test.get('relation')
        if not relation or test.get('kind') != 'disposition':
            continue
        if relation['kind'] == 'between':
            references = (relation['a'], relation['b'])
        elif relation['kind'] in ('offset', 'near'):
            references = (relation['reference'],)
        else:
            continue  # A fixed sector has no command witness.
        at = test['at']
        if at.count(':') == 2 and at.endswith(':00'):
            at = at[:-3]
        for ref in references:
            groups[at, ref].add(cp['id'])

    repeated = [(at, ref, tuple(sorted(ids))) for (at, ref), ids in groups.items() if len(ids) >= 2]
    if not repeated:
        return []

    before = {cp['id']: cp['closeness'] for cp in base['checkpoints'] if cp['aspect'] == 'disposition'}
    if before.keys() != disposition.keys():
        raise ValueError('shared witness comparison requires matching disposition checkpoints')
    if all('weight_points' in cp for cp in disposition.values()):
        budget = fsum(cp['weight_points'] for cp in disposition.values())
    else:
        aspects = {row['aspect']: row['weight'] for row in variant['aspects']}
        total = fsum(aspects.values())
        budget = 100 * aspects['disposition'] / total if total else 0

    delta = _weighted_points(variant) - _weighted_points(base)
    weights = {cid: cp['weight'] for cid, cp in disposition.items()}
    gains = {cid: weights[cid] * (cp['closeness'] - before[cid]) for cid, cp in disposition.items()}
    original = fsum(gains.values()) / fsum(weights.values())
    results = []
    for at, ref, ids in sorted(repeated):
        others = disposition.keys() - set(ids)
        # Mean weight times grade-weighted mean gain equals mean weighted gain.
        weight = fsum(weights[k] for k in others) + fsum(weights[k] for k in ids) / len(ids)
        gain = fsum(gains[k] for k in others) + fsum(gains[k] for k in ids) / len(ids)
        results.append((at, ref, ids, delta + budget * (gain / weight - original)))
    return results
