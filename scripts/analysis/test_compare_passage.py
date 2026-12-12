"""Check the closed-line comparison on synthetic frames without encoding video."""
import math
import unittest

try:
    if __package__:
        from . import compare_passage as passage
    else:
        import compare_passage as passage
except ModuleNotFoundError as exc:
    if exc.name not in ('PIL', 'numpy'):
        raise
    passage = None


def deployment():
    units = {}
    for line, left, y in [('North', 700, 900), ('South', 710, 1300)]:
        for j in range(4):
            x = left + (j + 0.5) * 33
            units[len(units)] = dict(n=f'{line} {j+1}', x=x, y=y, gx=x, gy=y,
                                     a='Idle', cl=[[x, y, 0, 33, 11.8]])
    return units


@unittest.skipIf(passage is None, 'Passage comparison requires Pillow and NumPy')
class ComparePassage(unittest.TestCase):
    def test_slots_follow_initial_deployment_even_if_goals_change(self):
        later = deployment()
        later[0].update(x=750, y=1190, gx=750, gy=1190)
        goals = passage.targets([{0: deployment(), 4: later}])
        self.assertEqual(goals[0], (716.5, 1300))
        self.assertEqual(goals[7], (825.5, 900))
        self.assertEqual(len(goals), 8)

    def test_wrong_deployment_in_second_run_is_rejected(self):
        trial = deployment()
        trial[4]['x'] -= 10
        with self.assertRaisesRegex(ValueError, 'deployment'):
            passage.targets([{0: deployment()}, {0: trial}])

    def test_folding_counts_units_once_and_requires_more_than_25_cm(self):
        units = deployment()
        goals = passage.targets([{0: units}])
        units[0]['cl'] *= 3  # Three overlapping pairs in one unit.
        units[1]['cl'] = [[749.5, y, 0, 33, 4] for y in (900, 903.75)]
        units[2]['cl'] = [[782.5, y, 0, 33, 4] for y in (900, 903.74)]
        _, _, _, folded = passage.panel(units, goals)
        self.assertEqual(folded, 2)

    def test_settled_within_half_diagonal_is_distinct_from_three_metres(self):
        units = deployment()
        goals = passage.targets([{0: units}])
        for i, offset in enumerate([2.9, 17.5, 17.6, 1, 20, 20, 20, 20]):
            x, y = goals[i]
            units[i].update(y=y-offset, gy=y-offset, cl=[[x, y-offset, 0, 33, 11.8]])
        units[3]['a'] = 'Moving'
        _, settled, furthest, _ = passage.panel(units, goals)
        close = sum(e['a'] == 'Idle' and math.dist((e['x'], e['y']), goals[i]) <= 3
                    for i, e in units.items())
        self.assertEqual((close, settled, furthest), (1, 2, 20))
