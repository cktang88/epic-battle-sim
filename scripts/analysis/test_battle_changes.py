"""Paired reports from small, independently auditable v3.7 eval fixtures."""
from copy import deepcopy
import unittest

if __package__:
    from .battle_changes import compare
    from .test_weight_audit import outcomes
else:
    from battle_changes import compare
    from test_weight_audit import outcomes


def fixture(ground=0, offset=0, **kwargs):
    doc = outcomes(offset, [(ground, 1, .2, 1)] * 2, version='historical-v3.7', **kwargs)
    doc['battles'][0].update(
        name='Test battle',
        sides=[dict(id='red', killed_mean=1000, captured_mean=30, surrendered_mean=20),
               dict(id='blue', killed_mean=42, captured_mean=0, surrendered_mean=0)],
        jitter=dict(reversals_per_body_hr=2, rotation_deg_per_body_min=3),
        hard_violations={},
        invariant_violations=[
            dict(seed=offset + 1, violations=0, self_overlap_ticks=1, self_overlap_eligible_ticks=10),
            dict(seed=offset + 2, violations=0, self_overlap_ticks=0, self_overlap_eligible_ticks=90)])
    return doc


class BattleChanges(unittest.TestCase):
    def test_renamed_variant_shows_uncapped_gains_and_side_means(self):
        variant = fixture(ground=1)
        battle = variant['battles'][0]
        battle.update(scenario='rerouted', winners={'blue': 2})
        battle['sides'][0].update(killed_mean=990.5, captured_mean=40, surrendered_mean=22)
        for key in ['aspects', 'sides', 'checkpoints', 'outcome_checks']:
            battle[key].reverse()
        text = compare(fixture(), variant)
        self.assertIn('## test → rerouted', text)
        self.assertIn('| Uncapped | 55.00 | 80.00 | +25.00 |', text)
        self.assertIn('| Final | 20.00 | 20.00 | +0.00 |', text)
        self.assertIn('| objective | 50.00 | 100.00 | +50.00 | +25.00 |', text)
        self.assertIn('| red killed | 1,000.00 | 990.50 | -9.50 |', text)
        self.assertIn('| red captured | 30.00 | 40.00 | +10.00 |', text)
        self.assertIn('| red surrendered | 20.00 | 22.00 | +2.00 |', text)

    def test_movement_counts_formation_ticks_and_separates_sampled_violations(self):
        variant = fixture()
        battle = variant['battles'][0]
        battle['jitter']['reversals_per_body_hr'] = 1
        battle['hard_violations'] = {'xcross': .5}
        battle['invariant_violations'][1].update(violations=3, self_overlap_ticks=2)
        text = compare(fixture(), variant)
        self.assertIn('| Reversals per body-hour | 2.00 | 1.00 | -1.00 |', text)
        self.assertIn('| Sampled hard violations per run | 0.00 | 0.50 | +0.50 |', text)
        self.assertIn('| Hard violation, xcross | 0.00 | 0.50 | +0.50 |', text)
        self.assertIn('| Every-tick violations (2/2 paired seeds) | 0.00 | 3.00 | +3.00 |', text)
        self.assertIn('| Self-overlap (2/2 paired seeds) | 1/100 (1.00%) | 3/100 (3.00%) | +2.00 pp |', text)

    def test_missing_unpaired_and_ineligible_are_distinct_from_zero(self):
        base = fixture()
        base['battles'][0]['invariant_violations'][1]['violations'] = 7
        variant = fixture()
        battle = variant['battles'][0]
        del battle['hard_violations']
        rows = battle['invariant_violations']
        rows.pop()
        rows[0].update(self_overlap_ticks=0, self_overlap_eligible_ticks=0)
        text = compare(base, variant)
        self.assertIn('Sampled hard violations per run | 0.00 | unmeasured | —', text)
        self.assertIn('Unpaired seeds (violations) | seed 2 (7) | — | —', text)
        self.assertIn('Self-overlap (1/2 paired seeds) | 1/10 (10.00%) | no eligible formation-ticks | —', text)
        battle['invariant_violations'] = None
        text = compare(fixture(), variant)
        self.assertIn('Self-overlap (0/2 paired seeds) | unmeasured | unmeasured | —', text)
        self.assertIn('Every-tick violations (0/2 paired seeds) | unmeasured | unmeasured | —', text)

    def test_match_full_suite_without_ambiguous_renames(self):
        base = fixture()
        other = deepcopy(base['battles'][0])
        other.update(name='Other battle', scenario='other')
        base['battles'].append(other)
        variant = deepcopy(base)
        variant['battles'].reverse()
        variant['battles'][0].update(scenario='other2')
        text = compare(base, variant)
        self.assertIn('## other → other2', text)
        self.assertIn('## test', text)
        variant['battles'][1].update(scenario='test2', name='Other battle')
        with self.assertRaisesRegex(ValueError, 'unique battle names'):
            compare(base, variant)
        with self.assertRaisesRegex(ValueError, 'different battle sets'):
            compare(base, fixture())

    def test_reject_different_rules_checks_seeds_and_sides(self):
        with self.assertRaisesRegex(ValueError, 'scoring_version'):
            compare(fixture(), outcomes())
        with self.assertRaisesRegex(ValueError, 'matching seeds'):
            compare(fixture(), fixture(offset=1))
        with self.assertRaisesRegex(ValueError, 'outcome_checks'):
            compare(fixture(), fixture(ids=('red',)))
        for error, edit in [
            ('missing test', lambda b: b['checkpoints'][0].pop('test')),
            ('different test', lambda b: b['checkpoints'][0]['test'].update(min=100)),
            ('different checkpoints', lambda b: b['checkpoints'][0].update(id='other')),
            ('different weight', lambda b: [a.update(weight=2, weight_set=2) for a in b['aspects']]),
            ('different sides', lambda b: b['sides'][0].update(id='other')),
            ('missing side means', lambda b: b['sides'][0].update(killed_mean=None)),
            ('invalid side means', lambda b: b['sides'][0].update(surrendered_mean=31)),
            ('outcome_ceiling', lambda b: b['run_scores'][0].update(outcome_ceiling=21)),
            ('invalid internal overlap', lambda b: b['invariant_violations'][0].update(self_overlap_ticks=11)),
        ]:
            variant = fixture()
            edit(variant['battles'][0])
            with self.subTest(error=error), self.assertRaisesRegex(ValueError, error):
                compare(fixture(), variant)


if __name__ == '__main__':
    unittest.main()
