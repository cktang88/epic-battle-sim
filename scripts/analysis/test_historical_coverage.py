"""Check the training position audit against a small, nested order of battle."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

if __package__:
    from .historical_coverage import coverage
else:
    from historical_coverage import coverage


def audit(*checks):
    left = dict(id='left', units=[{}])
    right = dict(id='right', units=[{}])
    army = dict(id='army', side='blue', children=[left, dict(id='wing', children=[right])])
    reserve = dict(id='reserve', side='red', units=[{}])
    return coverage(dict(start='08:00', duration_h=1, oob=[army, reserve],
                         checkpoints=checks))


def point(name, at, **changes):
    return dict(dict(id=name, kind='disposition', command='left', at=at, pos=[0, 0]), **changes)


class HistoricalCoverage(unittest.TestCase):
    def test_nested_centres_and_repetition(self):
        row = audit(point('army', '08:10', command='army', pos_sd=200, grade='A'),
                    point('left', '08:20', pos_sd=50),
                    point('same', '08:20:00', kind='position', tol=100))
        self.assertEqual(row['direct'], ['left'])
        self.assertEqual(row['parent_only'], ['right'])
        self.assertEqual(row['uncovered'], ['reserve'])
        self.assertEqual(row['by_side'], {
            'blue': dict(unit_commands=2, direct=1, parent_only=1, uncovered=0),
            'red': dict(unit_commands=1, direct=0, parent_only=0, uncovered=1),
        })
        self.assertEqual(row['post_start_excluded'], dict(setup=0, leader=0))
        self.assertEqual(row['repeated'], [])
        self.assertEqual(row['explicit_pos_sd_m'], [50, 200])
        self.assertEqual(row['explicit_tol_m'], [100])
        self.assertEqual(row['grades'], {'A': 1, 'B': 2})
        self.assertEqual(row['observations'][2]['grade'], 'B')
        self.assertNotIn('pos_sd', row['observations'][2])
        self.assertEqual(row['moments'], 2)
        self.assertEqual(row['longest_gap_min'], 40)

    def test_excludes_setup_shape_leader_and_outside_window(self):
        row = audit(point('deployment', '08:00'), point('script', '08:02', aspect='setup'),
                    point('shape', '08:30', pos=None, facing=90),
                    point('chief', '08:10', kind='position', leader=True),
                    point('late', '09:01'), dict(id='break', kind='army_breaks', to='09:15'))
        self.assertEqual(row['uncovered'], ['left', 'reserve', 'right'])
        self.assertEqual(row['outside_run'], ['late.at=09:01', 'break.to=09:15'])
        self.assertEqual(row['longest_gap_min'], 60)
        self.assertIsNone(row['last_min'])

    def test_post_start_exclusions_only_count_points_in_run(self):
        row = audit(point('deployment', '08:00', aspect='setup'),
                    point('movement', '08:05', aspect='setup'),
                    point('shape', '08:10', aspect='setup', pos=None, facing=90),
                    point('chief', '09:00', kind='position', leader=True),
                    point('late', '09:01', kind='position', leader=True))
        self.assertEqual(row['checks'], dict(setup=3, leader=2))
        self.assertEqual(row['post_start_excluded'], dict(setup=1, leader=1))
        self.assertEqual(row['moments'], 0)
        self.assertEqual(row['by_side']['blue']['uncovered'], 2)

    def test_endpoint_and_seconds(self):
        row = audit(point('first', '08:30:30.5'), point('last', '09:00', pos_sd=80))
        self.assertEqual(row['repeated'], ['left'])
        self.assertAlmostEqual(row['longest_gap_min'], 1830.5 / 60)
        self.assertEqual(row['implicit_uncertainty'], ['first'])

    def test_cli_lists_only_top_level_training_scenarios(self):
        script = Path(__file__).resolve().with_name('historical_coverage.py')
        rows = json.loads(subprocess.check_output([sys.executable, str(script), '--json']))
        paths = (script.parents[2] / 'scenarios').glob('*.json')
        self.assertTrue(rows)
        self.assertEqual(set(rows), {p.stem for p in paths})
        for row in rows.values():
            self.assertEqual(row['unit_commands'],
                             sum(len(row[k]) for k in ('direct', 'parent_only', 'uncovered')))
            for key in ('direct', 'parent_only', 'uncovered'):
                self.assertEqual(len(row[key]), sum(side[key] for side in row['by_side'].values()))


if __name__ == '__main__':
    unittest.main()
