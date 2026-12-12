"""Separate changes of command membership from actual subunit displacement."""
import json
import unittest

if __package__:
    from .centroid_audit import audit
else:
    from centroid_audit import audit


SCENARIO = dict(name='Example', start='08:00', oob=[
    dict(id='wing', children=[dict(id='group', children=[dict(id='leaf')])]),
    dict(id='other'),
])


def body(i, x, y=0, *, st='Steady', c='wing', m=10):
    return dict(i=i, c=c, m=m, x=x, y=y, st=st)


def snap(t, *els, **wing):
    return json.dumps(dict(type='snap', t=t, els=els, cmds={'wing': wing})) + '\n'


class CentroidAudit(unittest.TestCase):
    def test_stationary_descendant_rallies_into_the_fighting_centre(self):
        # The unrelated command's movement must not mask the jump.
        before = snap(0, body(1, 0), body(2, 100, c='leaf', st='Routing'),
                      body(3, 0, c='other'), cmd_pos=[0, 0], cmd_formed=True)
        after = snap(2, body(2, 100, c='leaf', st='Rallying'), body(1, 0),
                     body(3, 200, c='other'), cmd_pos=[50, 0], cmd_formed=True)
        row, = audit(SCENARIO, iter([before, after]), 'wing')
        self.assertEqual((row['start_s'], row['end_s'], row['common']), (0, 2, 2))
        self.assertEqual((row['centre_m'], row['max_subunit_m'], row['excess_m']), (50, 0, 50))
        self.assertEqual((row['entered'], row['left']), ([2], []))

    def test_translation_has_zero_excess(self):
        rows = audit(SCENARIO, [
            snap(2, body(1, 0), body(2, 20), cmd_pos=[10, 0]),
            json.dumps(dict(type='event', t=3)) + '\n',
            snap(4, body(2, 23, 4), body(1, 3, 4), cmd_pos=[13, 4]),
        ], 'wing')
        row, = rows
        self.assertEqual((row['centre_m'], row['max_subunit_m'], row['excess_m']), (5, 5, 0))
        self.assertEqual((row['entered'], row['left']), ([], []))

    def test_fugitive_centre_can_shift_without_anyone_leaving_the_fighting_line(self):
        a, b = body(1, 0, st='Routing'), body(2, 100, st='Routing')
        row, = audit(SCENARIO, [
            snap(0, a, b, cmd_formed=False, cmd_pos=[50, 0]),
            snap(2, b, cmd_formed=False, cmd_pos=[100, 0]),
        ], 'wing')
        self.assertEqual((row['common'], row['excess_m']), (1, 50))
        self.assertEqual((row['entered'], row['left']), ([], []))

    def test_incoming_fighter_movement_counts_towards_the_bound(self):
        row, = audit(SCENARIO, [
            snap(0, body(1, 0), body(2, 100, st='Routing'), cmd_pos=[0, 0]),
            snap(6, body(1, 0), body(2, 106, st='Rallying'), cmd_pos=[53, 0]),
        ], 'wing')
        self.assertEqual((row['centre_m'], row['max_subunit_m'], row['excess_m']), (53, 6, 47))

    def test_opposing_movements_leave_signed_excess_and_ties_in_time_order(self):
        lines = [snap(t, body(1, -t), body(2, t), cmd_pos={'x': 0, 'y': 0})
                 for t in (0, 2, 4)]
        rows = audit(SCENARIO, lines, 'wing')
        self.assertEqual([(row['start_s'], row['excess_m']) for row in rows], [(0, -2), (2, -2)])

    def test_explicit_missing_centre_breaks_the_series_even_with_elements(self):
        rows = audit(SCENARIO, [
            snap(0, body(1, 0), cmd_pos=[0, 0]),
            snap(2, body(1, 10), cmd_pos=None),
            snap(4, body(1, 20), cmd_pos=[20, 0]),
            snap(6, body(1, 21), cmd_pos=[21, 0]),
        ], 'wing')
        self.assertEqual([(r['start_s'], r['end_s']) for r in rows], [(4, 6)])

    def test_no_shared_subunit_cannot_support_a_displacement_bound(self):
        for middle in [body(2, 100), body(1, None), body(1, 100, None)]:
            with self.subTest(middle=middle):
                rows = audit(SCENARIO, [
                    snap(0, body(1, 0), cmd_pos=[0, 0]),
                    snap(2, middle, cmd_pos=[100, 0]),
                    snap(4, body(1, 200), cmd_pos=[200, 0]),
                ], 'wing')
                self.assertEqual(rows, [])

    def test_duplicate_final_snapshot_uses_last_record(self):
        row, = audit(SCENARIO, [
            snap(0, body(1, 0), cmd_pos=[0, 0]),
            snap(2, body(1, 99), cmd_pos=[99, 0]),
            snap(2, body(1, 5), cmd_pos=[5, 0]),
            json.dumps(dict(type='end', t=2)) + '\n',
        ], 'wing')
        self.assertEqual((row['start_s'], row['end_s'], row['centre_m']), (0, 2, 5))

    def test_missing_out_of_order_or_ambiguous_snapshots_are_invalid(self):
        with self.assertRaises(ValueError):
            audit(SCENARIO, [json.dumps(dict(type='event', t=0))], 'wing')
        with self.assertRaises(ValueError):
            audit(SCENARIO, [snap(2, body(1, 3)), snap(1, body(1, 0))], 'wing')
        with self.assertRaises(ValueError):
            audit(SCENARIO, [snap(0, body(1, 0), body(1, 50))], 'wing')

    def test_legacy_headcounts_and_rout_rank_by_excess_before_limiting(self):
        # The 75 m shift from a rout should outrank the preceding 100 m march.
        lines = [
            snap(0, body(1, 0), body(2, 100, c='leaf', m=30)),
            snap(100, body(1, 100), body(2, 200, c='leaf', m=30)),
            snap(102, body(1, 100), body(2, 200, c='leaf', m=30, st='Broken')),
        ]
        rows = audit(SCENARIO, lines, 'wing')
        self.assertEqual([row['excess_m'] for row in rows], [75, 0])
        self.assertEqual((rows[0]['entered'], rows[0]['left']), ([], [2]))
        self.assertEqual(audit(SCENARIO, lines, 'wing', top=1), rows[:1])

    def test_arrivals_and_departures_are_distinct_from_common_support(self):
        row, = audit(SCENARIO, [
            snap(0, body(1, 0), body(9, 30), body(3, 60), cmd_pos=[30, 0]),
            snap(2, body(1, 0), body(7, 90), body(2, 120), cmd_pos=[70, 0]),
        ], 'wing')
        self.assertEqual((row['common'], row['max_subunit_m'], row['excess_m']), (1, 0, 40))
        self.assertEqual((row['entered'], row['left']), ([2, 7], [3, 9]))

    def test_unknown_command_and_nonpositive_limit_are_invalid(self):
        lines = [snap(0, body(1, 0)), snap(2, body(1, 1))]
        for command, top in [('unknown', 1), ('wing', 0), ('wing', -1)]:
            with self.subTest(command=command, top=top), self.assertRaises(ValueError):
                audit(SCENARIO, lines, command, top=top)


if __name__ == '__main__':
    unittest.main()
