"""Check overlap geometry and timing on synthetic CLI snapshots."""
import json
import unittest

if __package__:
    from .formation_overlap import audit, compression_audit
else:
    from formation_overlap import audit, compression_audit


def body(i, x=100, **changes):
    result = dict(i=i, s='us', st='Steady', fm='awi_line', m=10,
                  x=x, y=100, f=0, w=10, d=4, cl=[[x, 100, 0, 10, 4]])
    result.update(changes)
    return result


def snap(t, *els):
    return json.dumps(dict(type='snap', t=t, els=els)) + '\n'


class FormationOverlap(unittest.TestCase):
    def test_compression_counts_one_body_per_sample_and_excludes_screens_and_flight(self):
        cells = [[100, 100, 0, 10, 4]] * 3
        folded = body(1, cl=cells)
        clear = body(2, cl=[cells[0],[100,104,0,10,4]])
        line = snap(0, folded, clear, body(3, cl=cells, fm='skirmish'),
                    body(4, cl=cells, st='Routing'), body(5), body(6, cl=cells, fm='square'))
        r = compression_audit([line,snap(2,clear)],0,2)
        self.assertEqual((r['eligible'],r['above_025m'],r['above_2m']), (3,1,1))
        self.assertEqual(r['fraction'], 1/3)
        self.assertEqual(r['worst'], dict(unit=1,seconds=0))
        self.assertIsNone(compression_audit([snap(0,body(1))],0,0)['fraction'])

    def test_compression_requires_geometry_and_a_complete_window(self):
        with self.assertRaises(ValueError):
            compression_audit([snap(0,body(1,cl=[]))],0,0)
        with self.assertRaises(ValueError):
            compression_audit([snap(0,body(1))],0,2)

    def test_coincident_parents_can_have_separate_cells(self):
        a = body(1, cl=[[97, 100, 0, 4, 4]])
        b = body(2, cl=[[103, 100, 0, 4, 4]])
        row, = audit([snap(0, a, b)], 0, 0)['pairs']
        self.assertEqual(row['parent']['peak_m2'], 40)
        cells = row['cells']
        self.assertEqual((cells['ticks'], cells['peak_m2'], cells['peak_m']), (0, 0, 0))
        self.assertIsNone(cells['first_s'])
        self.assertIsNone(cells['worst_s'])

    def test_crossed_oblique_cells_can_meet_outside_separate_parents(self):
        # Two perpendicular 8 × 2 strips intersect in a 2 × 2 square.
        a = body(7, cl=[[106, 100, 45, 8, 2]])
        b = body(3, 112, s='br', cl=[[106, 100, -45, 8, 2]])
        row, = audit([snap(0, a, b)], 0, 0)['pairs']
        self.assertEqual(row['ids'], [3, 7])
        self.assertFalse(row['friendly'])
        self.assertEqual(row['parent']['ticks'], 0)
        self.assertAlmostEqual(row['cells']['peak_m2'], 4)

    def test_edge_contact_is_not_positive_area(self):
        result = audit([snap(0, body(1), body(2, 110))], 0, 0)
        self.assertEqual(result['pairs'], [])

    def test_multiple_cells_add_area_but_count_once_per_pair_and_tick(self):
        a = body(1, cl=[[97.5, 100, 0, 5, 4], [102.5, 100, 0, 5, 4]])
        result = audit([snap(0, a, body(2, 101), body(3, 110))], 0, 0)
        group, = result['classes']
        cells = group['cells']
        self.assertEqual((group['pairs'], cells['ticks'], cells['longest']), (2, 2, 1))
        self.assertEqual((cells['worst_ids'], cells['peak_m2']), ([1, 2], 16 + 20))

    def test_loose_density_and_changes_of_class_or_relief_stay_distinct(self):
        lines = [snap(t, body(5), body(2, fm='skirmish', **state))
                 for t, state in [(0, {}), (2, dict(pl=True)), (4, dict(st='Routing'))]]
        rows = audit(lines, 0, 4)['pairs']
        by_time = {r['parent']['first_s']: r for r in rows}
        self.assertEqual(set(by_time), {0, 2, 4})
        self.assertEqual(by_time[0]['classes'], ['loose', 'solid'])
        self.assertTrue(by_time[0]['friendly'])
        self.assertFalse(by_time[0]['relief'])
        self.assertTrue(by_time[2]['relief'])
        self.assertEqual(by_time[4]['classes'], ['fleeing', 'solid'])
        # Ten skirmishers occupy a 9 m² core inside a 40 m² formation.
        self.assertAlmostEqual(by_time[0]['core']['peak_m2'], 9)
        self.assertEqual(by_time[0]['cells']['peak_m2'], 40)

    def test_duration_counts_strict_penetrations_and_breaks_at_threshold(self):
        xs = [110, 109.5, 107, 109.75, 107, 111]
        lines = [snap(2.0 * i, body(1), body(2, x)) for i, x in enumerate(xs)]
        lines.insert(1, json.dumps(dict(type='event', t=1)))
        result = audit(iter(lines), 0, 10)
        self.assertEqual(result['frames'], 6)
        row, = result['pairs']
        for metric in ('parent', 'cells'):
            with self.subTest(metric=metric):
                m = row[metric]
                self.assertEqual((m['first_s'], m['worst_s']), (2, 4))
                self.assertEqual((m['peak_m2'], m['peak_m'], m['peak_pct']), (12, 3, 30))
                self.assertEqual((m['ticks'], m['above'], m['longest']), (4, 3, 2))

    def test_invalid_windows_and_incomplete_or_reordered_recordings_are_rejected(self):
        for times in [(0, 4), (0, 2, 2, 4), (0, 4, 2), (2, 4), (0, 2)]:
            with self.subTest(times=times), self.assertRaises(ValueError):
                audit([snap(t, body(1)) for t in times], 0, 4)
        for start, end, step in [(-1, 4, 1), (2, 0, 2), (0, 3, 2), (0, 4, 0)]:
            with self.subTest(window=(start, end, step)), self.assertRaises(ValueError):
                audit([snap(0, body(1))], start, end, step)

    def test_cells_and_unique_ids_are_required(self):
        missing = body(1)
        del missing['cl']
        for els in [(missing,), (body(1, cl=[]),), (body(1, cl=[[100, 100, 0, 0, 4]]),),
                    (body(1), body(1, 120))]:
            with self.subTest(els=els), self.assertRaises(ValueError):
                audit([snap(0, *els)], 0, 0)


if __name__ == '__main__':
    unittest.main()
