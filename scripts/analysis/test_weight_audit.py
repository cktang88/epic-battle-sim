"""Hand-calculated historical-v2 and historical-v3 allocations and sensitivity checks."""
import unittest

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


class WeightAudit(unittest.TestCase):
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
