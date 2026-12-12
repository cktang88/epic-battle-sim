"""Stationary turns measured at CLI snapshot precision."""
from datetime import datetime
import json
import unittest

if __package__:
    from .quarter_turns import extract
else:
    from quarter_turns import extract


def snap(t, **changes):
    cells = ([[10, 13, -90, 6, 8], [10, 7, -90, 6, 8]] if t else
             [[10, 7, 0, 8, 6], [10, 13, 0, 8, 6]])
    e = dict(i=2, n='Guard', m=60, a='Idle', st='Steady', x=10, y=10,
             f=-90 if t else 0, w=12 if t else 8, d=8 if t else 12, cl=cells)
    e.update(changes)
    return json.dumps(dict(type='snap', t=t, clock='09:30', els=[e]))


class QuarterTurns(unittest.TestCase):
    def test_reordered_cells_keep_ground_across_angle_wrap(self):
        event = json.dumps(dict(type='event', t=1))
        start = datetime(1900, 1, 1, 9, 30, 5)
        row, = extract([snap(0), event, snap(12, f=270)], [2], 12, start)
        self.assertTrue(row['transposed'])
        self.assertEqual(row['post']['clock'], '09:30:17')
        self.assertEqual(row['pre']['cl'][0], [10, 7, 0, 8, 6])
        self.assertEqual(row['post']['peak_m'], 0)

    def test_compression_despite_stationary_parent(self):
        post = snap(2, cl=[[10, 12.5, -90, 6, 8], [10, 7.5, -90, 6, 8]])
        row, = extract([snap(0), post])
        self.assertFalse(row['transposed'])
        self.assertEqual(row['pre']['peak_m'], 0)
        self.assertAlmostEqual(row['post']['peak_m'], 1)

    def test_oblique_right_turn_requires_individual_front_rotation(self):
        pre = snap(0, f=45, cl=[[12, 8, 45, 8, 6], [8, 12, 45, 8, 6]])
        after = [[12, 8, 135, 6, 8], [8, 12, 135, 6, 8]]
        row, = extract([pre, snap(2, f=135, cl=after)])
        self.assertTrue(row['transposed'])
        self.assertAlmostEqual(row['post']['peak_m'], 6 - 32**0.5)
        after[0][2] = -45  # Same ground, opposite front.
        row, = extract([pre, snap(2, f=135, cl=after)])
        self.assertFalse(row['transposed'])

    def test_skip_displacement_reshaping_and_flight(self):
        for change in (dict(x=10.1), dict(w=11), dict(f=-89.9), dict(st='Broken')):
            self.assertEqual(list(extract([snap(0), snap(2, **change)])), [])

    def test_missing_cells_and_sample_gap(self):
        with self.assertRaisesRegex(ValueError, 'BSIM_SNAP_OUTLINE'):
            list(extract([snap(0), snap(2, cl=[])]))
        with self.assertRaisesRegex(ValueError, 'between samples'):
            list(extract([snap(0), snap(4)], step=2))
