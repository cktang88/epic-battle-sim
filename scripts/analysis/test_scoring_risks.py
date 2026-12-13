import unittest

if __package__:
    from .scoring_risks import incentives, repeated
else:
    from scoring_risks import incentives, repeated


class ScoringRisks(unittest.TestCase):
    def test_same_ledger_different_units_but_not_times_or_commands(self):
        def row(**test):
            return dict(weight_points=2, test=dict(kind='losses', side='a', **test))
        a, b = row(absolute=True), row(count='casualties', max=0.5)
        self.assertEqual(repeated([a, row(at='08:00'), row(count='killed'), b,
                                   row(command='reserve')]), [[a, b]])

    def test_break_is_one_reading_even_with_two_deadlines(self):
        def row(side, time):
            return dict(weight_points=1, test=dict(kind='army_breaks', side=side, to=time))
        a, b = row('a', None), row('a', '12:00')
        self.assertEqual(repeated([a, b, row('b', None), dict(test=None)]), [[a, b]])

    def test_count_flat_scores_individually(self):
        rows = [dict(weighted_fidelity=x, outcome_ceiling=50) for x in [45, 50, 51, 55]]
        self.assertEqual(incentives(rows), (2, 1))
