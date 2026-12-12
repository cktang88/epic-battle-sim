"""Compare events from the same seed, retaining timing uncertainty and missing observations."""
import json
from pathlib import Path
import unittest

if __package__:
    from .phase_order import classify, compare_order, read_claims
else:
    from phase_order import classify, compare_order, read_claims


CLAIM = dict(battle='example', before='opening', after='response',
             claim='The opening preceded the response.', source='Synthetic fixture',
             caveat='No interval is claimed.')


def battle(before, after):
    def checkpoint(name, times):
        return dict(id=name, event_times_s=times,
                    test={'kind': 'engagement', 'state': 'first_contact', 'a': 'left', 'b': 'right',
                          'at': '09:00', 'from': None, 'to': None})

    # Eval ranks checkpoints by points lost. This is independent of event order.
    return dict(scenario='example', seed0=40, runs=len(before),
                checkpoints=[checkpoint('response', after), checkpoint('opening', before)])


class PhaseOrder(unittest.TestCase):
    def test_cited_pairs_resolve_to_eligible_checkpoints_in_the_training_scenarios(self):
        directory = Path(__file__).resolve().parents[2] / 'scenarios'
        scenarios = {p.stem: p for p in directory.glob('*.json')}
        claims = read_claims()
        self.assertEqual(set(claims), set(scenarios))
        for name, claim in claims.items():
            with self.subTest(battle=name):
                self.assertTrue(claim['source'].strip())
                self.assertTrue(claim['caveat'].strip())
                scene = json.loads(scenarios[name].read_text(encoding='utf-8'))
                # Only validate the declared kinds and IDs. No timing is inferred from the scenario.
                checks = [dict(id=c['id'], test=c, event_times_s=[None]) for c in scene['checkpoints']]
                data = dict(scenario=name, runs=1, seed0=0, checkpoints=checks)
                self.assertEqual(compare_order(data, claim), ['missing'])

    def test_tick_events_keep_zero_fractional_seconds_and_ties(self):
        self.assertEqual(classify(0, 0.5), 'ordered')
        self.assertEqual(classify(60.5, 60, 'army_breaks', 'contact'), 'reversed')
        self.assertEqual(classify(60, 60), 'unresolved')
        for first, second in [(None, 0), (0, None), (None, None)]:
            with self.subTest(first=first, second=second):
                self.assertEqual(classify(first, second), 'missing')

    def test_rout_intervals_must_be_strictly_separated(self):
        # A rout first observed at 120 s could have happened at 60 s.
        inverse = {'ordered': 'reversed', 'reversed': 'ordered', 'unresolved': 'unresolved'}
        for t, result in [(59.5, 'ordered'), (60, 'unresolved'), (90, 'unresolved'),
                          (120, 'unresolved'), (120.5, 'reversed')]:
            with self.subTest(t=t):
                self.assertEqual(classify(t, 120, second_kind='routs'), result)
                self.assertEqual(classify(120, t, first_kind='routs'), inverse[result])
        self.assertEqual(classify(0, 20, 'contact', 'routs'), 'unresolved')
        self.assertEqual(classify(70, 130, 'routs', 'routs'), 'unresolved')
        self.assertEqual(classify(70, 131, 'routs', 'routs'), 'ordered')

    def test_pair_by_seed_across_gaps_without_sorting_or_dropping_nulls(self):
        data = battle([0, 12, None, 5, 9], [10, 1, 5, 5, None])
        del data['seed0']
        data['seed_ranges'] = [(40, 42), (50, 53)]
        self.assertEqual(compare_order(data, CLAIM),
                         ['ordered', 'reversed', 'missing', 'unresolved', 'missing'])

    def test_command_events_and_rout_sampling_use_the_checkpoint_kind(self):
        data = battle([60, 55, 130], [120, 120, 120])
        response, opening = data['checkpoints']
        opening['test'] = dict(kind='contact', command='wing', never=False)
        response['test'] = dict(kind='routs', command='centre', frac=0.5, never=False)
        self.assertEqual(compare_order(data, CLAIM), ['unresolved', 'ordered', 'reversed'])
        response['test'] = dict(kind='army_breaks', side='army', never=False)
        self.assertEqual(compare_order(data, CLAIM), ['ordered', 'ordered', 'reversed'])

    def test_two_of_three_seeds_can_disagree_with_the_order_of_the_medians(self):
        data = battle([0, 110, 100], [90, 120, 10])
        response, opening = data['checkpoints']
        opening.update(test=dict(kind='contact', command='wing'), median=100)
        response.update(test=dict(kind='army_breaks', side='army'), median=90)
        self.assertEqual(compare_order(data, CLAIM), ['ordered', 'ordered', 'reversed'])

    def test_missing_arrays_are_distinct_from_missing_events_even_for_one_seed(self):
        data = battle([None], [None])
        response, opening = data['checkpoints']
        opening.update(median=10, measured='first contact 09:00')
        response.update(median=20, measured='first contact 09:10')
        self.assertEqual(compare_order(data, CLAIM), ['missing'])
        del opening['event_times_s']
        self.assertIsNone(compare_order(data, CLAIM))
        opening['event_times_s'] = [10]
        response['event_times_s'] = None
        self.assertIsNone(compare_order(data, CLAIM))

    def test_invalid_times_and_wrong_array_lengths_are_rejected(self):
        for invalid in (-1, True, '10', float('nan'), float('inf'), float('-inf')):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                compare_order(battle([1], [invalid]), CLAIM)
        for invalid in ([], [2], [1, 2, 3], '12', 1):
            with self.subTest(array=invalid), self.assertRaises(ValueError):
                compare_order(battle([0, 1], invalid), CLAIM)

    def test_negative_and_windowed_checks_cannot_supply_positive_event_times(self):
        for kind in ('contact', 'army_breaks', 'routs'):
            data = battle([1], [2])
            data['checkpoints'][1]['test'] = dict(kind=kind, never=True)
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                compare_order(data, CLAIM)
        for change in ({'from': '08:30'}, {'to': '10:00'}, {'state': 'contact_in_window'},
                       {'state': 'engaged'}, {'state': 'not_engaged'}):
            data = battle([1], [2])
            data['checkpoints'][0]['test'].update(change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                compare_order(data, CLAIM)

    def test_duplicate_checkpoint_ids_are_ambiguous(self):
        data = battle([1], [2])
        data['checkpoints'].append(dict(data['checkpoints'][0], event_times_s=[0]))
        with self.assertRaises(ValueError):
            compare_order(data, CLAIM)


if __name__ == '__main__':
    unittest.main()
