"""Exercise movement review measurements with short, in-memory CLI recordings."""
import io
import json
import unittest
from unittest.mock import Mock, patch

if __package__:
    from .compare_wing import contact_summary
    from .movement_review import Cut, clock, compression, measure, read
else:
    from compare_wing import contact_summary
    from movement_review import Cut, clock, compression, measure, read


def cut(start=12, end=36):
    return Cut('Sample', start, end, 4, (0, 0), 100, 12, 1, '')


def unit(i=4, x=0, y=0, f=0, **changes):
    e = dict(i=i, n='Unit', s='greek', x=x, y=y, f=f, m=10, C=0.8, st='Steady',
             a='Moving', fm='deep_mass', cl=[[x, y, f, 8, 2]], md='Attack', k=[])
    e.update(changes)
    return e


def snap(t, *units):
    return dict(type='snap', t=t, els=units)


def recording(*rows):
    path = Mock()
    path.open.return_value = io.StringIO('\n'.join(map(json.dumps, rows)))
    return path


class MovementReview(unittest.TestCase):
    def test_only_the_roman_face_counts_and_a_routing_contact_is_separate(self):
        def sample(roman_face, state):
            roman = unit(93, c='rom_inf_l', st=state, k=[[208, roman_face]] * 2)
            wing = unit(208, c='car_lib_e', k=[[93, 1]])
            horse = unit(121, c='rom_cav_l', k=[[208, 1]])
            row = snap(0, roman, wing, horse)
            row['cmds'] = {'car_army': {'pe': 0}, 'car_lib_e': {'k': 'Attack', 'pe': 0}}
            s = contact_summary(row)
            return s['touch'], s['flank'], s['active']

        self.assertEqual(sample(0, 'Steady'), (1, 0, 0))
        self.assertEqual(sample(2, 'Steady'), (1, 0, 0))
        self.assertEqual(sample(1, 'Routing'), (1, 1, 0))
        self.assertEqual(sample(1, 'Broken'), (1, 1, 0))
        self.assertEqual(sample(1, 'Shaken'), (1, 1, 1))

    def test_identical_and_touching_cells_are_distinct_cases(self):
        cells = [[0, 0, 0, 8, 2], [0, 2, 0, 8, 2]]
        self.assertEqual(compression(unit(cl=cells))['patches'], [])
        result = compression(unit(cl=cells+[cells[0]]))
        self.assertEqual(result['pair'], (0,2))
        self.assertAlmostEqual(result['fraction'], 1.0)
        self.assertEqual(len(result['patches']), 1)

    def test_shared_area_uses_the_smaller_cell_at_a_crossing(self):
        result = compression(unit(cl=[[0, 0, 0, 8, 2],[0, 0, 90, 4, 2]]))
        self.assertAlmostEqual(result['fraction'], 0.5)

    def test_clocks_use_the_battle_start_and_keep_seconds(self):
        self.assertEqual(clock('thermopylae', 0), '06:00:00')
        self.assertEqual(clock('thermopylae', 11462), '09:11:02')
        self.assertEqual(clock('cannae', 0), '06:30:00')
        self.assertEqual(clock('cannae', 1805), '07:00:05')

    def test_reader_keeps_requested_samples_and_filters_departed_units(self):
        path = recording(
            snap(0), snap(12.0, unit(), unit(5, m=0), unit(6, st='Gone'), unit(7, st='Surrendered')),
            dict(type='event', t=12), snap(18), snap(24, unit()), snap(36, unit()), snap(48),
        )
        frames = read(path, [cut()])
        self.assertEqual(list(frames), [12, 24, 36])
        self.assertEqual(list(frames[12]), [4])

    def test_reader_rejects_gaps_missing_subjects_and_duplicates(self):
        middle = snap(24, unit())
        for rows in [[], [middle, middle], [snap(24, unit(5))], [snap(24, unit(m=0))],
                     [snap(24, unit(), unit())]]:
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                read(recording(snap(12, unit()), *rows, snap(36, unit())), [cut()])
        with self.assertRaises(ValueError):
            read(recording(snap(12, unit()), snap(36, unit()), snap(24, unit())), [cut()])

    def test_reader_checks_cells_on_all_active_units_before_rendering(self):
        missing = unit()
        del missing['cl']
        for e in [missing, unit(cl=[]), unit(cl=[[0, 0, 0, 8]]), unit(cl=[[0, None, 0, 8, 2]]),
                  unit(cl=[[0, 0, 0, 0, 2]])]:
            with self.subTest(cells=e.get('cl')), self.assertRaises(ValueError):
                read(recording(snap(12, unit()), snap(24, e), snap(36, unit())), [cut()])
        with self.assertRaises(ValueError):
            read(recording(snap(12, unit()), snap(24, unit(), unit(5, cl=[]))), [cut(end=24)])

    def test_sampled_path_and_turns_restart_at_each_cut(self):
        # Crossing the bearing seam is a 2° change. Only 166° and 180° exceed 165°.
        points = [(0, 0, 179), (3, 4, -179), (0, 0, -14), (0, 5, 152), (0, 5, -28)]
        frames = {12*i: {4: unit(4, x, y, f)} for i, (x, y, f) in enumerate(points, 1)}
        rows = list(measure(cut(end=60), frames))
        self.assertEqual([t for t, _ in rows], [12, 24, 36, 48, 60])
        self.assertEqual([s['turns'] for _, s in rows], [0, 0, 0, 1, 2])
        self.assertEqual([s['path'] for _, s in rows], [0, 5, 10, 15, 15])
        self.assertEqual([s['net'] for _, s in rows], [0, 5, 0, 5, 5])
        _, first = next(measure(cut(48, 60), frames))
        self.assertEqual((first['path'], first['net'], first['turns']), (0, 0, 0))

    def test_reversals_require_two_consecutive_evading_ticks(self):
        try:
            if __package__:
                from . import compare_evasion
            else:
                import compare_evasion
        except ModuleNotFoundError as exc:
            if exc.name not in ('PIL', 'numpy'):
                raise
            self.skipTest(f'Optional video dependency {exc.name} is unavailable')

        # Enter evasion, cross the bearing seam, turn exactly 165°, then
        # reverse twice. Leaving and resuming evasion also reverse the front.
        samples = [('Moving', -1), ('Evading', 179), ('Evading', -179),
                   ('Evading', -14), ('Evading', 166), ('Evading', -14),
                   ('Moving', 166), ('Evading', -14), ('Evading', 152)]
        frames = {2*i: {4: unit(n='Helots', a=a, f=f)} for i, (a, f) in enumerate(samples)}
        window = Cut('Helots', 0, 16, 4, (0, 0), 100, 2, 1, '')
        with patch.object(compare_evasion, 'CUT', window):
            self.assertEqual(list(compare_evasion.reversals(frames)),
                             [(0, 0), (2, 0), (4, 0), (6, 0), (8, 1),
                              (10, 2), (12, 2), (14, 2), (16, 3)])

    def test_fleeing_count_includes_self_and_only_fleeing_allies_within_ten_metres(self):
        others = [unit(5, 6, 8, st='Broken', m=17), unit(6, 6.1, 8, st='Routing'),
                  unit(7, st='Routing', s='persian'), unit(8, st='Rallying')]
        path = recording(snap(12, unit(st='Routing'), *others), snap(24, unit(), *others))
        c = cut(end=24)
        stats = list(measure(c, read(path, [c])))
        self.assertEqual([(s['count'], s['strength']) for _, s in stats], [(2, 27), (0, 0)])


if __name__ == '__main__':
    unittest.main()
