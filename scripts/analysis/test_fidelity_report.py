"""Pool small eval summaries with uneven chunks and incomplete observations."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

if __package__:
    from . import fidelity_report as report
    from .test_weight_audit import outcomes
else:
    import fidelity_report as report
    from test_weight_audit import outcomes


def chunk(seed0=0, runs=1):
    hit = int(seed0 > 0)
    error = 20 * (1 - hit)
    pos = dict(observed=1, missing=runs - 1, mean=error, max=error, worst_seed=seed0 + 1)
    point = dict(id='line', aspect='disposition', grade='A', weight=3, weight_points=75,
                 closeness=hit, closeness_sd=0, points_lost=75 * (1 - hit), median=error,
                 measured=f'chunk {seed0}', z=dict(pos=error / 10), z_n=dict(pos=1, facing=0),
                 position_error_m=pos, commands=['wing'])
    point['pass'] = hit
    stable = dict(id='hold', aspect='disposition', grade='B', weight=2, weight_points=25,
                  closeness=1, closeness_sd=0, points_lost=0)
    wing = dict(command='wing', points_lost=point['points_lost'], phys_hard=hit,
                disp_z=dict(pos=error / 10, n=1 / runs), disp_z_n=dict(pos=1),
                contact_z=2 * hit, contact_n=1 + hit, phys=dict(facing=hit),
                phys_body_minutes_per_run=dict(facing=3 - 2 * hit))
    score = 100 - point['points_lost']
    return dict(scenario='battle', seed0=seed0, runs=runs, scoring_version='historical-v2',
                winners={'blue' if hit else 'red': runs}, fidelity=score, fidelity_score=40 + 60 * hit,
                constant_share=100, aspects=[dict(aspect='disposition', weight=1, n=2,
                closeness=score, points_lost=100 - score)], checkpoints=[point, stable], commands=[wing],
                physical=dict(overlap=hit, facing=hit))


def order_chunk(seed0, before, after):
    """Use the Cannae first-contact pair with synthetic per-seed observations."""
    battle = chunk(seed0, len(before))
    battle.update(scenario='cannae', scoring_version='historical-v3.1')
    battle['aspects'][0]['aspect'] = 'contact'
    for cp, cid, times in zip(battle['checkpoints'], ('k_light_first', 'k_cav_river_first'), (before, after)):
        cp.update(id=cid, aspect='contact', event_times_s=times,
                  test=dict(kind='engagement', state='first_contact'))
        cp.pop('position_error_m', None)
    return battle


class FidelityReport(unittest.TestCase):
    def test_v37_target_and_comparison_isolate_only_army_break_checks(self):
        def suite(value):
            chunks = []
            for offset, loss in enumerate((.2, 1)):
                row = (value, value, loss, 1)
                battle = outcomes(offset, [row], version='historical-v3.7')['battles'][0]
                battle['winners'] = {'red' if value else 'blue': 1}
                chunks.append(battle)
            return report.merge(chunks)

        base, variant = suite(0), suite(1)
        self.assertIn('| test | 35.0 | 40.0 | 5.0 |', report.suite_section(base, 1))
        detail = report.battle_section(base['test'], 2)
        self.assertIn('Winner counts are blue 2.', detail)
        self.assertIn('no effect on the score', detail)
        # One run remains capped at 20. Only the second can use the 25
        # army break points. The missing ground objective still costs 25.
        target = report.target_section(base, 85)
        self.assertNotIn('winner', target.lower())
        self.assertIn('full credit for army break checks', target)
        self.assertIn('| test | 2 | 35.000 | no | 50.00 | 37.50 | `ground` (25.00) |', target)
        comparison = report.compare_section(base, variant, 'paired')
        self.assertNotIn('winner', comparison.lower())
        self.assertIn('| battle | army breaks | losses | engagement | other |', comparison)
        self.assertIn('without army breaks (uncapped)', comparison)
        self.assertIn('| test | +25.000 | +0.000 | +0.000 | +25.000 | +50.000 | -25.000 | +25.000 | +33.333 |',
                      comparison)

    def test_v37_rejects_winner_checks_and_keeps_earlier_baselines_separate(self):
        old = outcomes()['battles'][0]
        new = outcomes(version='historical-v3.7')['battles'][0]
        with self.assertRaisesRegex(ValueError, 'scoring_version'):
            report.merge([old, new])
        with self.assertRaisesRegex(ValueError, 'scoring_version'):
            report.compare_section(report.merge([old]), report.merge([new]), 'mixed')
        with self.assertRaisesRegex(ValueError, 'winner checkpoint'):
            report.merge([dict(old, scoring_version='historical-v3.7')])

    def test_pool_seed_scores_before_averaging_across_gaps(self):
        first = outcomes(2)['battles'][0]
        last = outcomes(8, [(1, 1, 1, 1)], ids=('blue', 'red'))['battles'][0]
        last['checkpoints'].reverse()
        combined = report.merge([last, first])
        battle = combined['test']
        self.assertEqual(battle['seed_ranges'], [(2, 4), (8, 9)])
        self.assertEqual([r['seed'] for r in battle['run_scores']], [3, 4, 9])
        self.assertEqual(battle['outcome_checks'], ['red', 'blue'])
        self.assertAlmostEqual(battle['weighted_fidelity'], 265 / 3)
        self.assertAlmostEqual(battle['fidelity'], 160 / 3)
        self.assertAlmostEqual(report.audit(battle)['fidelity'], 160 / 3)
        self.assertIn('| test | 53.3 | 88.3 | 35.0 |', report.suite_section(combined, 1))
        detail = report.battle_section(battle, 2)
        self.assertIn('reduced 2 of 3 runs', detail)
        self.assertIn('| `red` | 0.733 | 0.200 | 3 | 1 |', detail)
        self.assertIn('| `blue` | 0.800 | 0.400 | 4 | 1 |', detail)
        self.assertIn('Configured uses per-seed ceilings', report.compare_section(combined, combined, 'same'))

    def test_ceiling_inconsistencies_cannot_cancel_between_chunks(self):
        a, b = [outcomes(offset, [(1, 1, .2, 1)])['battles'][0] for offset in (0, 1)]
        a['fidelity'] += 1
        b['fidelity'] -= 1
        with self.assertRaisesRegex(ValueError, 'fidelity'):
            report.merge([a, b])
        with self.assertRaisesRegex(ValueError, 'fidelity'):
            report.merge([a])
        a['fidelity'] -= 1
        b = outcomes(1, [(1, 1, .2, 1)], ids=('red',))['battles'][0]
        with self.assertRaisesRegex(ValueError, 'outcome_checks'):
            report.merge([a, b])
        b.update(seed0=0)
        b['run_scores'][0]['seed'] = 1
        with self.assertRaisesRegex(ValueError, 'outcome_checks'):
            report.compare_section(report.merge([a]), report.merge([b]), 'different limits')

    def test_winner_gain_cannot_bypass_losses_or_transfer_between_seeds(self):
        # Seed 1 is pinned at 20 by a loss check. Seed 2 can use at most 50
        # additional winner and break points. The optimistic mean is 60.
        rows = [(0, 0, .2, 1), (0, 0, 1, 1)]
        suite = report.merge(outcomes(observations=rows)['battles'])
        text = report.target_section(suite, 85)
        self.assertIn('| test | 2 | 35.000 | no | 50.00 | 25.00 |', text)
        self.assertIn('Limiting outcomes (runs)', text)
        self.assertIn('`red` (1)', text)
        # If the winner is itself an outcome, perfecting it releases only
        # that limit. A tie on both loss checks remains binding.
        suite = report.merge(outcomes(0, [(0, 1, .3, .3)], ids=('won', 'red', 'blue'))['battles'])
        self.assertIn('| test | 1 | 0.000 | no | 85.00 | 55.00 |', report.target_section(suite, 85))
        suite = report.merge(outcomes(0, [(1, 1, .3, .3)])['battles'])
        self.assertIn('`blue` (1), `red` (1)', report.target_section(suite, 85))
        suite = report.merge(outcomes(0, [(0, 1, .3, .3)], ids=())['battles'])
        self.assertIn('No outcome checks are configured', report.battle_section(suite['test'], 3))
        self.assertIn('| test | 1 | 40.000 | no | 45.00 | 20.00 |', report.target_section(suite, 85))

    def test_uncapped_delta_and_ceiling_effect_explain_opposite_ranking(self):
        base = report.merge(outcomes()['battles'])
        candidate = report.merge(outcomes(0, [(1, 1, .5, .5)] * 2)['battles'])
        text = report.compare_section(base, candidate, 'opposite')
        self.assertIn('| uncapped total | ceiling effect | fidelity |', text)
        self.assertIn('| -7.500 | +27.500 | +20.000 | -15.000 |', text)
        self.assertIn('| Configured | Uncapped | Default weights |', text)
        self.assertIn('Ranking reversal** for test under Uncapped', text)

    def test_target_counts_battles_without_rounding_or_averaging(self):
        high = chunk(1)
        low = chunk()
        low.update(fidelity=84.9996)
        low['checkpoints'][0].update(closeness=1 - (100 - low['fidelity']) / 75)
        text = report.target_section({'high': high, 'low': low}, 85)
        self.assertIn('**1 of 2**', text)
        self.assertLess(text.index('| low |'), text.index('| high |'))
        self.assertIn('| low | 1 | 85.000 | no | <0.01 |', text)
        self.assertIn('| high | 1 | 100.000 | yes | 0.00 | – | – |', text)

    def test_target_remaining_gap_uses_only_unearned_outcome_points(self):
        checks = [dict(id=kind, test=dict(kind=kind), aspect='objective',
                       weight_points=points, closeness=score)
                  for kind, points, score in [('winner', 10, 0.5), ('army_breaks', 20, 0.75),
                                              ('zone_held', 70, 0.5)]]
        battle = dict(runs=4, fidelity=55, checkpoints=checks)
        text = report.target_section({'one': battle}, 85)
        self.assertIn('| one | 4 | 55.000 | no | 30.00 | 20.00 | `zone_held` (35.00) |', text)
        self.assertIn('| 5.00 | 0.00 |', report.target_section({'one': battle}, 60))

    def test_invalid_target(self):
        for value in [0, -1, float('nan'), float('inf'), 101]:
            with self.subTest(target=value), self.assertRaisesRegex(ValueError, '--target'):
                report.target_section({'one': chunk()}, value)

    def test_target_keeps_the_gap_when_legacy_weights_are_missing(self):
        battle = chunk()
        for c in battle['checkpoints']:
            c.update(test=dict(kind='disposition'))
        del battle['checkpoints'][0]['weight_points']
        text = report.target_section(report.merge([battle]), 85)
        self.assertIn('| battle | 1 | 25.000 | no | 60.00 | – | – |', text)

    def test_pooled_rates_counts_population_variance_and_constant_share(self):
        a, b = chunk(), chunk(1, 3)
        b['checkpoints'].reverse()  # eval ranks each chunk by its losses
        b['commands'].append(dict(command='extra', points_lost=0, phys_hard=4))
        merged = report.merge([b, a])['battle']
        self.assertEqual((merged['seed0'], merged['runs']), (0, 4))
        self.assertEqual(merged['winners'], {'blue': 3, 'red': 1})
        self.assertEqual(merged['fidelity'], 81.25)
        self.assertEqual(merged['fidelity_score'], 85)
        self.assertEqual(merged['constant_share'], 25)
        self.assertEqual(merged['hard_violations'], {'overlap': 0.75})
        cp = merged['checkpoints'][0]
        self.assertEqual(cp['pass'], 0.75)
        self.assertAlmostEqual(cp['closeness_sd']**2, 3 / 16)
        self.assertNotIn('median', cp)
        self.assertNotIn('measured', cp)
        self.assertEqual(cp['z'], {'pos': 1})
        self.assertEqual(cp['z_n'], {'pos': 2, 'facing': 0})
        self.assertEqual(cp['position_error_m'], dict(observed=2, missing=2, mean=10, max=20, worst_seed=1))
        wing, extra = merged['commands']
        self.assertEqual(wing['disp_z']['pos'], 1)
        self.assertEqual(wing['disp_z_n']['pos'], 2)
        self.assertAlmostEqual(wing['contact_z'], 12 / 7)
        self.assertEqual(wing['phys']['facing'], 0.5)
        self.assertEqual(extra['phys_hard'], 3)

    def test_legacy_counts_and_missing_component(self):
        chunks = [chunk(), chunk(5, 3)]
        for b in chunks:
            del b['scoring_version']
            for c in b['checkpoints']:
                del c['weight_points']
                c.pop('z_n', None)
        chunks[1]['checkpoints'][0]['z'] = {}
        result = report.merge(chunks)['battle']
        self.assertNotIn('seed0', result)  # a gap in the seed range
        self.assertEqual(result['checkpoints'][0]['z'], {'pos': 2})
        self.assertEqual(result['constant_share'], 40)
        self.assertEqual(report.merge([chunks[0]])['battle'], chunks[0])

    def test_invariant_checks_distinguish_legacy_null_and_observed_zeros(self):
        unchecked = [chunk(), dict(chunk(1), invariant_violations=None)]
        battle = report.merge(unchecked)['battle']
        text = report.battle_section(battle, 1)
        self.assertIn('covered 0/2 runs', text)
        self.assertNotIn('No violations', text)
        clean = dict(chunk(2), invariant_violations=[dict(seed=3, violations=0)])
        battle = report.merge([clean, *unchecked])['battle']
        text = report.battle_section(battle, 1)
        self.assertIn('covered 1/3 runs', text)
        self.assertIn('No violations occurred in the checked runs', text)
        self.assertIn('Sampled hard flags per run', text)
        self.assertIn('overlap 0.667', text)

    def test_invariant_failures_keep_seed_ids_across_gaps_and_battles(self):
        a = dict(chunk(0, 2), invariant_violations=[dict(seed=2, violations=3), dict(seed=1, violations=0)])
        b = dict(chunk(9), invariant_violations=[dict(seed=10, violations=1)])
        other = dict(chunk(0, 2), scenario='other', invariant_violations=[dict(seed=2, violations=5)])
        battles = report.merge([other, b, a])
        text = report.suite_section(battles, 1)
        self.assertIn('covered 4/5 runs', text)
        self.assertIn('3 failed** with 9 violations', text)
        self.assertIn('**battle** — seed 2 (3), seed 10 (1)', text)
        self.assertIn('**other** — seed 2 (5)', text)
        self.assertNotIn('seed 1 (0)', text)
        self.assertIn('sampled hard flags / run', text)
        text = report.battle_section(battles['battle'], 1)
        self.assertIn('covered 3/3 runs', text)
        self.assertIn('2 failed** with 4 violations', text)
        self.assertNotIn('seed 2 (5)', text)

    def test_rare_sampled_flags_remain_visible_without_every_tick_checks(self):
        battle = dict(chunk(0, 100), hard_violations={'overlap': 0.01})
        battle['commands'][0]['phys_hard'] = 0.01
        text = report.battle_section(battle, 1)
        self.assertIn('overlap 0.01', text)
        self.assertIn('| 0.01 |', text)
        suite = report.suite_section(report.merge([battle]), 1)
        self.assertIn('covered 0/100 runs', suite)
        self.assertIn('| 0.01 |', suite)

    def test_internal_overlap_keeps_paired_seeds_and_pools_ticks(self):
        def observed(seed, hits, eligible):
            return dict(seed=seed, violations=0, self_overlap_ticks=hits, self_overlap_eligible_ticks=eligible)

        a = dict(chunk(0, 3), invariant_violations=[observed(1, 2, 10), observed(2, 1, 50), observed(3, 7, 8)])
        b = dict(chunk(0, 3), invariant_violations=[observed(2, 0, 0), observed(1, 0, 0), dict(seed=3, violations=0)])
        text = report.compare_section(report.merge([a]), report.merge([b]), 'paired')
        self.assertIn('| battle | 2/3 | 3/60 (5.00%) | no eligible formation-ticks |', text)
        self.assertIn('10/68 (14.71%)', report.invariant_summary([a]))
        self.assertNotIn('Internal overlap', report.invariant_summary([chunk()]))
        b['invariant_violations'] = []
        self.assertIn('| battle | 0/3 | unobserved | unobserved |',
                      report.compare_section(report.merge([a]), report.merge([b]), 'unpaired'))

    def test_internal_overlap_rejects_impossible_or_incomplete_counts(self):
        for counts in [dict(self_overlap_ticks=1),
                       dict(self_overlap_eligible_ticks=2),
                       dict(self_overlap_ticks=True, self_overlap_eligible_ticks=4),
                       dict(self_overlap_ticks=3, self_overlap_eligible_ticks=2)]:
            with self.subTest(counts=counts), self.assertRaisesRegex(ValueError, 'internal overlap'):
                report.merge([dict(chunk(), invariant_violations=[dict(seed=1, violations=0, **counts)])])

    def test_invalid_invariant_observations_are_rejected_before_pooling(self):
        row = dict(seed=2, violations=0)
        for rows in (row, [None], [row, row], [row] * 3, [dict(row, seed=1)],
                     [dict(row, seed=4)], [dict(row, seed=True)], [dict(seed=2)],
                     [dict(row, violations=False)], [dict(row, violations=-1)],
                     [dict(row, violations=2**64)]):
            with self.subTest(rows=rows), self.assertRaisesRegex(ValueError, 'invariant'):
                report.merge([dict(chunk(1, 2), invariant_violations=rows)])

    def test_duplicate_seeds_or_incompatible_measurements_are_rejected(self):
        with self.assertRaisesRegex(ValueError, 'overlapping'):
            report.merge([chunk(2, 3), chunk(0, 3)])
        for field, value in [('scoring_version', 'older'), ('runs', 0), ('checkpoints', []), ('aspects', [])]:
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, field if field != 'runs' else 'run'):
                report.merge([chunk(), dict(chunk(1), **{field: value})])
        for field, value in [('weight_points', 50), ('grade', 'C'), ('commands', ['other']), ('test', {'pos': [10, 20]})]:
            other = chunk(1)
            other['checkpoints'][0][field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, field):
                report.merge([chunk(), other])

    def test_unobserved_position_does_not_become_zero_error(self):
        a, b = chunk(), chunk(1, 2)
        for part in (a, b):
            c = part['checkpoints'][0]
            c.update(z={}, z_n={'pos': 0}, position_error_m=dict(
                observed=0, missing=part['runs'], mean=None, max=None, worst_seed=None))
        cp = report.merge([a, b])['battle']['checkpoints'][0]
        self.assertEqual(cp['z_n'], {'pos': 0})
        self.assertIsNone(cp['position_error_m']['mean'])
        self.assertEqual(cp['position_error_m']['missing'], 3)
        self.assertEqual(report.measured(cp), 'No positions observed')

    def test_comparison_exposes_rank_changes_and_keeps_observations_fixed(self):
        from copy import deepcopy
        if __package__:
            from .test_weight_audit import example
        else:
            from test_weight_audit import example
        base = example()['battles'][0]
        variant = deepcopy(base)
        # Win improves by 0.75, but physical checks lose 1/2 each on A and B.
        # The full objective weight reverses the small drop with sparse evidence.
        checks = variant['checkpoints']
        for cp, score in zip(checks, (0.75, 0.5, 0)):
            cp.update(closeness=score, points_lost=cp['weight_points'] * (1 - score))
        variant['aspects'][0].update(closeness=75, points_lost=25/3)
        variant['aspects'][1].update(closeness=25, points_lost=50)
        variant['fidelity'] = 125/3
        saved = deepcopy((base, variant))
        text = report.compare_section(report.merge([base]), report.merge([variant]), 'weights')
        self.assertIn('Ranking reversal** for test under Full weights, No physical, A and B, A only', text)
        self.assertIn('| test | -2.7778 | -18.3333 | +16.6667 | +75.0000 | +75.0000 | +75.0000 |', text)
        self.assertEqual((base, variant), saved)
        bigger = deepcopy(variant)
        bigger['scenario'] = 'second'
        bigger['checkpoints'][0].update(closeness=1, points_lost=0)
        bigger['aspects'][0].update(closeness=100, points_lost=0)
        bigger['fidelity'] = 50
        text = report.compare_section(report.merge([base, dict(base, scenario='second')]),
                                      report.merge([variant, bigger]), 'influence')
        self.assertIn('Removing any one of second reverses the mean change.', text)
        bigger['checkpoints'][0].update(points_lost=3)
        with self.assertRaisesRegex(ValueError, 'points_lost'):
            report.compare_section(report.merge([dict(base, scenario='second')]), report.merge([bigger]), 'bad')

    def test_break_and_winner_attribution_uses_points_and_allows_partial_credit(self):
        def check(name, kind, points, score, aspect='objective'):
            return dict(id=name, test=dict(kind=kind), weight_points=points,
                        closeness=score, aspect=aspect)

        checks = [check('w', 'winner', 10, 1), check('b', 'army_breaks', 20, 0.75),
                  check('z', 'zone_held', 20, 0), check('r', 'engagement', 30, 0, 'event'),
                  check('l', 'loss_ratio', 20, 1, 'losses')]
        candidate = [dict(c, closeness=x) for c, x in zip(checks, [0, 0.5, 0.5, 0.5, 0.1])]
        b = {'a': dict(checkpoints=checks), 'b': dict(checkpoints=checks)}
        v = {'a': dict(checkpoints=candidate[::-1]), 'b': b['b']}
        lines = report.point_changes(b, v, ['a', 'b'])
        self.assertIn('| a | -10.000 | -5.000 | -18.000 | +15.000 | +10.000 | -8.000 | +10.000 |', lines)
        self.assertIn('| Mean per battle | -5.000 | -2.500 | -9.000 | +7.500 | +5.000 | -4.000 | +5.000 |', lines)

    def test_surrender_points_are_separate_from_other_losses(self):
        checks = [
            dict(id='w', test=dict(kind='winner'), aspect='objective', weight_points=20, closeness=1),
            dict(id='c', test=dict(kind='losses', count='captured'), aspect='losses', weight_points=40, closeness=0.5),
            dict(id='s', test=dict(kind='losses', count='surrendered'), aspect='surrender', weight_points=20, closeness=0),
            dict(id='r', test=dict(kind='loss_ratio', count='surrendered'), aspect='surrender', weight_points=20, closeness=0.5)]
        candidate = [dict(c, closeness=x) for c, x in zip(checks, [1, 0, 1, 1])]
        lines = report.point_changes(dict(a=dict(checkpoints=checks)), dict(a=dict(checkpoints=candidate)), ['a'])
        self.assertIn('| battle | winner | army breaks | losses | surrender | engagement | other | total | without winner and breaks |', lines)
        self.assertIn('| a | +0.000 | +0.000 | -20.000 | +30.000 | +0.000 | +0.000 | +10.000 | +12.500 |', lines)

    def test_suite_displays_surrender_and_rejects_comparison_with_different_counts(self):
        from copy import deepcopy

        battle = chunk()
        battle['scoring_version'] = 'historical-v3.4'
        battle['aspects'][0]['aspect'] = 'surrender'
        for cp, kind in zip(battle['checkpoints'], ('losses', 'loss_ratio')):
            cp.update(aspect='surrender', test=dict(kind=kind, count='surrendered'))
        base = report.merge([battle])
        self.assertIn('| battle | fidelity | without contact or physical | surrender | sampled hard flags / run |',
                      report.suite_section(base, 1))
        other = deepcopy(battle)
        other['checkpoints'][0]['test'] = dict(kind='losses', count='captured')
        with self.assertRaisesRegex(ValueError, 'different test'):
            report.compare_section(base, report.merge([other]), 'counts')

    def test_prisoner_means_pool_by_side_and_run_count_only_when_recorded(self):
        first, last = chunk(), chunk(1, 3)
        first['scoring_version'] = last['scoring_version'] = 'historical-v3.4'
        blue = dict(id='blue', killed_mean=0, captured_mean=20, surrendered_mean=0, loss_p50=0.1)
        red = dict(id='red', killed_mean=100, captured_mean=0, surrendered_mean=0, loss_p50=0.2)
        first['sides'] = [blue, red]
        last['sides'] = [red, dict(blue, killed_mean=20, captured_mean=60, surrendered_mean=40)]
        pooled = report.merge([last, first])['battle']
        self.assertNotIn('loss_p50', pooled['sides'][0])
        self.assertIn('Mean per run for blue was 15.0 killed and 50.0 captured, including 30.0 who surrendered.',
                      report.battle_section(pooled, 1))
        del blue['surrendered_mean']
        self.assertNotIn('Mean per run for', report.battle_section(report.merge([first, last])['battle'], 1))

    def test_outcome_only_has_no_remainder_and_unknown_kinds_suppress_table(self):
        winner = dict(id='won', test=dict(kind='winner'), aspect='objective',
                      weight_points=100, closeness=1)
        b = dict(a=dict(checkpoints=[winner]), b=dict(checkpoints=[winner]))
        lines = report.point_changes(b, b, ['a', 'b'])
        self.assertEqual(sum(line.endswith('| – |') for line in lines), 3)
        b['b'] = dict(checkpoints=[dict(winner, test=None)])
        self.assertEqual(report.point_changes(b, b, ['a', 'b']), [])

    def test_comparison_pairs_battles_and_allows_matching_seeds(self):
        base = report.merge([chunk(), dict(chunk(3), scenario='other')])
        variant = report.merge([chunk()])
        with self.assertRaisesRegex(ValueError, 'matching battle sets.*other'):
            report.compare_section(base, variant, 'incomplete')
        text = report.compare_section(base, variant, 'same seeds', allow_partial=True)
        self.assertIn('Unverified partial comparison', text)
        self.assertIn('Base only (other)', text)
        self.assertIn('| disposition | 25.0 | 25.0 | +0.0 |', text)
        variant['battle']['scoring_version'] = 'different'
        with self.assertRaisesRegex(ValueError, 'scoring_version'):
            report.compare_section(base, variant, 'mixed versions', allow_partial=True)

    def test_comparison_flags_component_losses_and_pairs_invariants_by_seed(self):
        base, variant = chunk(5, 3), chunk(5, 3)
        for battle in (base, variant):
            battle['scoring_version'] = 'historical-v3'
            battle['checkpoints'][0]['test'] = dict(relation=dict(reference='reserve'))
        base['checkpoints'][0]['z_n'].update(facing=2, relation=1)
        variant['checkpoints'][0]['z_n'].update(facing=1, relation=0)
        base['invariant_violations'] = [dict(seed=7, violations=1), dict(seed=6, violations=0)]
        variant['invariant_violations'] = [dict(seed=6, violations=2), dict(seed=8, violations=3)]
        text = report.compare_section(report.merge([base]), report.merge([variant]), 'paired')
        self.assertIn('Unverified', text)
        self.assertIn('2/3 base and 2/3 variant runs. Paired seeds total 1.', text)
        self.assertIn('New invariant failure** on seed 6 (2 violations)', text)
        self.assertNotIn('New invariant failure** on seed 8', text)
        self.assertIn('The base was unchecked', text)
        self.assertIn('Lost observation coverage** for `line` facing from 2/3 to 1/3', text)
        self.assertIn('Lost observation coverage** for `line` relation from 1/3 to 0/3', text)

    def test_comparison_distinguishes_complete_and_missing_coverage(self):
        a = dict(chunk(), invariant_violations=[dict(seed=1, violations=0)])
        b = dict(chunk(), invariant_violations=[dict(seed=1, violations=0)])
        text = report.compare_section(report.merge([a]), report.merge([b]), 'complete')
        self.assertNotIn('Unverified', text)
        self.assertNotIn('invariant failure', text)
        del b['checkpoints'][0]['z_n']['facing']
        text = report.compare_section(report.merge([a]), report.merge([b]), 'missing counts')
        self.assertIn('Unverified** — `line` lacks facing observation counts', text)

    def test_rejects_inconsistent_component_or_map_coverage(self):
        for key, value in [('facing', True), ('pos', -1), ('relation', 2), ('pos', 3)]:
            battle = chunk(0, 2)
            battle['checkpoints'][0]['z_n'][key] = value
            with self.subTest(key=key, value=value), self.assertRaisesRegex(ValueError, 'coverage|counts'):
                report.merge([battle])

    def test_relational_diagnostics_separate_reference_and_subject_coverage(self):
        a, b = chunk(), chunk(1, 2)
        for battle in (a, b):
            battle['scoring_version'] = 'historical-v3'
            point = battle['checkpoints'][0]
            point['test'] = dict(relation=dict(kind='near', reference='reserve', within_m=100))
            point['z']['map'] = point['z'].pop('pos')
            point['z_n']['map'] = point['z_n'].pop('pos')
            point['z_n']['relation'] = int(battle is a)
        a['checkpoints'][0]['z']['relation'] = 0.25
        a['commands'][0]['disp_z']['relation'] = 0.25
        a['commands'][0]['disp_z_n']['relation'] = 1
        b['commands'][0]['disp_z_n']['relation'] = 0
        merged = report.merge([a, b])
        text = report.suite_section(merged, 2)
        self.assertIn('unscored diagnostics', text)
        self.assertIn('missing reference or only fugitives', text)
        self.assertIn('| battle | `line` | 1/3 | 1 | 1 | 10.0 | 20.0 |', text)
        self.assertNotIn('### Position errors', text)
        self.assertIn('Unscored map distance, mean 10.0 m', text)
        detail = report.battle_section(merged['battle'], 2)
        self.assertIn('map (unscored) 1.00 (2/3)', detail)
        self.assertIn('| pos | relation | facing |', detail)
        self.assertIn('relation 0.25 (1/3)', detail)
        del b['checkpoints'][0]['z_n']['relation']
        unknown = report.merge([a, b])
        self.assertIn('| `line` | unknown | 1 | – |', report.suite_section(unknown, 2))
        self.assertIn('lacks relation observation counts', report.compare_section(merged, unknown, 'missing count'))
        a['checkpoints'][0]['test']['relation'] = None
        self.assertIn('### Position errors', report.suite_section(report.merge([a]), 2))

    def test_cli_requires_opt_in_for_different_battles(self):
        with tempfile.TemporaryDirectory() as directory:
            a, b = [Path(directory) / name for name in ('base.json', 'variant.json')]
            a.write_text(json.dumps(dict(battles=[chunk()])))
            b.write_text(json.dumps(dict(battles=[chunk(), dict(chunk(), scenario='extra')])))
            cli = [sys.executable, report.__file__, b, '--vs', a]
            rejected = subprocess.run(cli, capture_output=True, text=True)
            self.assertNotEqual(rejected.returncode, 0)
            self.assertIn('Variant only (extra)', rejected.stderr)
            self.assertIn('Unverified partial comparison', subprocess.check_output(cli + ['--allow-partial'], text=True))

    def test_suite_separates_setup_and_missing_locations(self):
        a, b = chunk(0, 3), chunk(2)
        b['scenario'] = 'absent'
        a['checkpoints'].append(dict(a['checkpoints'][0], id='deployment', aspect='setup'))
        b['checkpoints'][0]['position_error_m'] = dict(
            observed=0, missing=1, mean=None, max=None, worst_seed=None)
        lines = report.position_section(report.merge([a, b]))
        self.assertIn('| battle | 1/3 | 2 | 20.0 | 20.0 | `line` | 1 |', lines)
        self.assertIn('| absent | 0/1 | 1 | – | – | – | – |', lines)
        self.assertNotIn('constant closeness', report.suite_section(report.merge([b]), 1))

    def test_sparse_aspect_losses_use_all_battles_but_closeness_uses_observed_battles(self):
        sparse, other = chunk(), dict(chunk(1, 3), scenario='other')
        sparse['aspects'][0]['aspect'] = 'leaders'
        for cp in sparse['checkpoints']:
            cp['aspect'] = 'leaders'
        text = report.suite_section(report.merge([sparse, other]), 1)
        self.assertIn('Mean battle fidelity **62.5** over 2 battles', text)
        self.assertIn('points lost per suite battle', text)
        # Only one battle has leaders. Its 75 lost points contribute 37.5 to the suite mean.
        self.assertRegex(text, r'\| leaders \| 25\.0 \| [^|]+ \| 1 \| 1 \| 37\.5 \|')

    def test_event_times_follow_seed_ranges_and_checkpoint_ids_across_gaps(self):
        early = order_chunk(8, [5, 0], [3, 10])
        late = order_chunk(30, [3, None, 5], [10, 12, 5])
        late['checkpoints'].reverse()
        battle = report.merge([late, early])['cannae']
        self.assertEqual(battle['seed_ranges'], [(8, 10), (30, 33)])
        times = {cp['id']: cp['event_times_s'] for cp in battle['checkpoints']}
        self.assertEqual(times['k_light_first'], [5, 0, 3, None, 5])
        self.assertEqual(times['k_cav_river_first'], [3, 10, 10, 12, 5])
        # A misplaced observation could preserve the total length while shifting seed pairs.
        early['checkpoints'][0]['event_times_s'].append(late['checkpoints'][1]['event_times_s'].pop(0))
        with self.assertRaisesRegex(ValueError, 'per-seed event times'):
            report.merge([late, early])

    def test_cli_pairs_event_order_by_seed_and_reports_unavailable_chunks(self):
        base = [order_chunk(30, [4, 9, None], [5, 10, 3]), order_chunk(8, [1, 11], [3, 10])]
        variant = [order_chunk(9, [0], [10]), order_chunk(30, [3, None, 5], [10, 12, 5]),
                   order_chunk(8, [5], [3])]
        with tempfile.TemporaryDirectory() as directory:
            def comparison():
                a, b = [Path(directory) / name for name in ('base.json', 'variant.json')]
                a.write_text(json.dumps(dict(battles=base)))
                b.write_text(json.dumps(dict(battles=variant)))
                text = subprocess.check_output([sys.executable, report.__file__, b, '--vs', a], text=True)
                return text.split('## Comparison', 1)[1].split('## Battles', 1)[0]

            text = comparison()
            self.assertIn('Paired event order in the variant (unscored)', text)
            self.assertRegex(text, r'\| cannae \| [^|]+ \| 2 \| 1 \| 1 \| 1 \|')
            # Seeds 9 and 32 lost support. Seed 10 gained it. The net count alone hides both moves.
            self.assertIn('cannae lost support for the sequence in 2 paired runs and gained it in 1', text)

            saved = base[0]['checkpoints'][0].pop('event_times_s')
            text = comparison()
            self.assertIn('cannae has no paired baseline event times', text)
            self.assertNotIn('lost support for the sequence', text)
            base[0]['checkpoints'][0]['event_times_s'] = saved
            variant[1]['checkpoints'][1]['event_times_s'] = None
            text = comparison()
            self.assertRegex(text, r'\| cannae \| [^|]+ \| – \| – \| – \| – \|')
            self.assertNotIn('lost support for the sequence', text)

    def test_comparison_rejects_different_seed_samples(self):
        with self.assertRaisesRegex(ValueError, 'matching seed'):
            report.compare_section(report.merge([chunk()]), report.merge([chunk(1)]), 'different seeds')

    def test_comparison_recognises_matching_gaps_across_chunk_boundaries(self):
        a = report.merge([chunk(), chunk(1), chunk(4)])
        b = report.merge([chunk(0, 2), chunk(4)])
        self.assertIn('battle', report.compare_section(a, b, 'same seeds'))
        with self.assertRaisesRegex(ValueError, 'matching seed'):
            report.compare_section(a, report.merge([chunk(0, 2), chunk(3)]), 'different gap')

    def test_cli_combines_documents_and_eval_lines(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)
            one = dict(chunk(), invariant_violations=None)
            three = dict(chunk(1, 3), invariant_violations=[
                dict(seed=seed, violations=int(seed == 3)) for seed in range(2, 5)])
            (path / 'one.json').write_text(json.dumps(dict(battles=[one])))
            (path / 'three.log').write_text('EVAL_JSON ' + json.dumps(three))
            cli = [sys.executable, report.__file__, directory]
            text = subprocess.check_output(cli, text=True)
            self.assertIn('covered 3/4 runs', text)
            self.assertIn('1 failed** with 1 violation.', text)
            self.assertIn('seed 3 (1)', text)
            self.assertIn('75.0%', text)
            self.assertIn('pos 1.00 (2/4)', text)
            self.assertIn('Mean 10.0 m', text)
            self.assertNotIn('chunk 0', text)
            duplicate = subprocess.run(cli + [path / 'one.json'], capture_output=True, text=True)
            self.assertNotEqual(duplicate.returncode, 0)
            self.assertIn('overlapping', duplicate.stderr)
            self.assertNotIn('Traceback', duplicate.stderr)


if __name__ == '__main__':
    unittest.main()
