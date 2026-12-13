"""Hand-calculated historical-v2 and historical-v3 allocations and sensitivity checks."""
import unittest
from statistics import mean

if __package__:
    from . import weight_audit
else:
    import weight_audit


def example(offset=8, runs=2):
    def check(name, aspect, grade, weight, points, close, passed):
        return dict(id=name, aspect=aspect, grade=grade, weight=weight,
                    weight_points=points, closeness=close, points_lost=points * (1 - close),
                    **{'pass': passed})

    # Three grade points halve objective's weight. Physical has all six.
    checks = [check('win', 'objective', 'A', 3, 100/3, 0, 0),
              check('one', 'physical', 'A', 3, 100/3, 1, 1),
              check('two', 'physical', 'B', 2, 200/9, 0.5, 0),
              check('three', 'physical', 'C', 1, 100/9, 0, 0),
              check('start', 'setup', 'B', 2, 0, 1, 1)]
    aspects = [
        dict(aspect='objective', n=1, evidence=3, weight_set=2, weight=1,
             closeness=0, points_lost=100/3),
        dict(aspect='physical', n=3, evidence=6, weight_set=2, weight=2,
             closeness=200/3, points_lost=200/9),
        dict(aspect='setup', n=1, evidence=2, weight_set=0, weight=0,
             closeness=100, points_lost=0)]
    meta = dict(seed0=offset, runs=runs, scoring_version='historical-v2')
    battle = dict(meta, scenario='test', checkpoints=checks, aspects=aspects,
                  fidelity=400/9, fidelity_score=500/11)
    return dict(meta, battles=[battle])


def outcomes(offset=0, observations=((1, 1, .2, 1), (1, 1, 1, .4)), ids=('red', 'blue'),
             version='historical-v3.6'):
    """Four equal checks. By default a different loss check limits each seed."""
    objective, kind = ('ground', 'zone_held') if version == 'historical-v3.7' else ('won', 'winner')
    keys = (objective, 'broke', 'red', 'blue')
    kinds = (kind, 'army_breaks', 'losses', 'losses')
    checks, aspects, scores = [], [], []
    for i, key in enumerate(keys):
        values = [row[i] for row in observations]
        close = mean(values)
        checks.append(dict(id=key, aspect='objective' if i < 2 else 'losses', test=dict(kind=kinds[i]),
                           grade='A', weight=3, weight_points=25, closeness=close,
                           points_lost=25 * (1 - close), **{'pass': mean(v == 1 for v in values)}))
    for name in ('objective', 'losses'):
        close = mean(c['closeness'] for c in checks if c['aspect'] == name)
        aspects.append(dict(aspect=name, weight_set=1, weight=1, n=2, evidence=6,
                            closeness=100 * close, points_lost=50 * (1 - close)))
    for seed, row in enumerate(observations, offset + 1):
        raw = 25 * sum(row)
        credits = {k: row[keys.index(k)] for k in ids}
        ceiling = min(credits.values(), default=1) * 100
        scores.append(dict(seed=seed, weighted_fidelity=raw, outcome_ceiling=ceiling,
                           outcome_closeness=credits, fidelity=min(raw, ceiling)))
    meta = dict(seed0=offset, runs=len(scores), scoring_version=version)
    battle = dict(meta, scenario='test', checkpoints=checks, aspects=aspects,
                  outcome_checks=list(ids), run_scores=scores,
                  weighted_fidelity=mean(s['weighted_fidelity'] for s in scores),
                  fidelity=mean(s['fidelity'] for s in scores),
                  fidelity_score=100 * mean(c['pass'] for c in checks))
    return dict(meta, battles=[battle])


class WeightAudit(unittest.TestCase):
    def test_v37_keeps_ceilings_and_excludes_winners_from_all_weightings(self):
        doc = outcomes(version='historical-v3.7')
        battle = doc['battles'][0]
        battle['winners'] = {'red': 2}
        text = weight_audit.report(doc)
        self.assertIn('historical-v3.7 weights verified', text)
        self.assertIn('30.0000    82.5000', text)
        battle['winners'] = {'blue': 2}
        self.assertEqual(weight_audit.report(doc), text)
        battle['run_scores'][0]['outcome_ceiling'] += 1
        with self.assertRaisesRegex(ValueError, 'outcome_ceiling'):
            weight_audit.report(doc)

    def test_v37_rejects_any_winner_checkpoint_even_with_zero_points(self):
        for points in (0, 25):
            doc = outcomes(version='historical-v3.7')
            doc['battles'][0]['checkpoints'][0].update(test=dict(kind='winner'), weight_points=points)
            with self.subTest(points=points), self.assertRaisesRegex(ValueError, 'winner checkpoint'):
                weight_audit.report(doc)

    def test_ceilings_apply_before_averaging_and_alternatives_are_uncapped(self):
        doc = outcomes()
        scores = weight_audit.audit(doc['battles'][0])
        self.assertEqual(scores['fidelity'], 30)
        self.assertAlmostEqual(scores['weighted_fidelity'], 82.5)
        self.assertAlmostEqual(scores['defaults'], 82.5)
        text = weight_audit.report(doc)
        self.assertIn('alternative weights are uncapped', text)
        self.assertIn('30.0000    82.5000', text)
        for ids in ((), ('won',)):
            row = outcomes(ids=ids)['battles'][0]
            self.assertAlmostEqual(weight_audit.audit(row)['fidelity'], 82.5)

    def test_reject_bad_outcome_lists_or_mismatched_seeds(self):
        for field, value in [('outcome_checks', ['red', 'red']), ('outcome_checks', ['missing']),
                             ('outcome_checks', None), ('outcome_checks', []),
                             ('run_scores', []), ('run_scores', None),
                             ('run_scores', outcomes()['battles'][0]['run_scores'][::-1])]:
            doc = outcomes()
            doc['battles'][0][field] = value
            with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                weight_audit.report(doc)
        for field in ('outcome_checks', 'weighted_fidelity', 'run_scores'):
            doc = outcomes()
            del doc['battles'][0][field]
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, field):
                weight_audit.report(doc)

    def test_declared_and_observed_outcomes_must_reconcile(self):
        for field, value in [('seed', True), ('seed', 2), ('outcome_ceiling', 21),
                             ('weighted_fidelity', 70), ('weighted_fidelity', 90),
                             ('fidelity', 21), ('outcome_closeness', {'red': .2}),
                             ('outcome_closeness', {'red': .2, 'blue': 1.1}),
                             ('outcome_closeness', {'red': .2, 'blue': True}),
                             ('outcome_closeness', {'red': .2, 'blue': float('nan')})]:
            doc = outcomes()
            doc['battles'][0]['run_scores'][0][field] = value
            with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                weight_audit.report(doc)
        # Swapping the identities leaves every raw score and ceiling unchanged.
        doc = outcomes()
        doc['battles'][0]['run_scores'][0]['outcome_closeness'] = dict(red=1, blue=.2)
        with self.assertRaisesRegex(ValueError, 'closeness'):
            weight_audit.report(doc)
        for field, value in [('fidelity', 60), ('weighted_fidelity', 30)]:
            doc = outcomes()
            doc['battles'][0][field] = value
            with self.assertRaisesRegex(ValueError, field):
                weight_audit.report(doc)

    def test_rescore_same_observations(self):
        scores = weight_audit.audit(example()['battles'][0])
        self.assertAlmostEqual(scores['fidelity'], 400/9)
        self.assertAlmostEqual(scores['defaults'], 160/3)
        self.assertAlmostEqual(scores['undiscounted'], 100/3)
        self.assertAlmostEqual(scores['nonphysical'], 0)
        self.assertAlmostEqual(scores['legacy'], 500/11)

    def test_seed_offset_and_metadata(self):
        self.assertIn('seed 1\n', weight_audit.report(example(0, 1)))
        self.assertIn('seeds 9–10', weight_audit.report(example()))
        for key, value in [('seed0', 3), ('runs', 0), ('scoring_version', 'old')]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                weight_audit.report(dict(example(), **{key: value}))

    def test_v3_has_the_same_allocations_but_requires_matching_versions(self):
        doc = example()
        v2 = weight_audit.report(doc)
        for version in ('historical-v3', 'historical-v3.1', 'historical-v3.2', 'historical-v3.3', 'historical-v3.4', 'historical-v3.5'):
            with self.subTest(version=version):
                doc['scoring_version'] = version
                with self.assertRaisesRegex(ValueError, 'metadata'):
                    weight_audit.report(doc)
                doc['battles'][0]['scoring_version'] = version
                self.assertEqual(weight_audit.report(doc), v2.replace('historical-v2', version))

    def test_v34_surrender_default_has_unit_weight_and_evidence_discount(self):
        doc = example()
        battle = doc['battles'][0]
        doc['scoring_version'] = battle['scoring_version'] = 'historical-v3.4'
        battle['checkpoints'][0].update(aspect='surrender', test=dict(kind='losses', count='surrendered'))
        battle['aspects'][0]['aspect'] = 'surrender'
        self.assertIn('historical-v3.4 weights verified', weight_audit.report(doc))
        # A lone A earns half of the unit default against two full physical points.
        self.assertAlmostEqual(weight_audit.audit(battle)['defaults'], 160/3)

    def test_evidence_caps_at_six_and_battles_have_equal_weight(self):
        doc = example()
        battle = doc['battles'][0]
        physical = battle['checkpoints'][1:4]
        for cp in physical:
            cp['weight_points'] /= 2
            cp['points_lost'] /= 2
            battle['checkpoints'].append(dict(cp, id=cp['id'] + '_extra'))
        battle['aspects'][1].update(n=6, evidence=12)
        battle['fidelity_score'] = 800/17
        setup = dict(battle, scenario='only_setup', checkpoints=[battle['checkpoints'][4]],
                     aspects=[battle['aspects'][2]], fidelity=0, fidelity_score=100)
        doc['battles'].append(setup)
        summary = weight_audit.report(doc).splitlines()[-1]
        self.assertEqual(summary.split(), ['Mean', 'per', 'battle', '22.2222', '26.6667',
                                           '16.6667', '0.0000', '73.5294'])

    def test_detect_inconsistent_points_even_when_total_unchanged(self):
        for group, fields in [('checkpoints', ('weight', 'weight_points', 'points_lost')),
                              ('aspects', ('n', 'evidence', 'weight', 'closeness', 'points_lost')),
                              (None, ('fidelity', 'fidelity_score'))]:
            for field in fields:
                doc = example()
                battle = doc['battles'][0]
                row = battle[group][0] if group else battle
                row[field] += 0.1
                with self.subTest(group=group, field=field), self.assertRaisesRegex(ValueError, field):
                    weight_audit.report(doc)

    def test_duplicate_or_missing_rows(self):
        for group in ('checkpoints', 'aspects'):
            doc = example()
            rows = doc['battles'][0][group]
            rows.append(rows[0])
            with self.assertRaises(ValueError):
                weight_audit.report(doc)
            del rows[-2:]  # remove the duplicate and the zero-weight setup
            with self.assertRaises(ValueError):
                weight_audit.report(doc)


if __name__ == '__main__':
    unittest.main()
