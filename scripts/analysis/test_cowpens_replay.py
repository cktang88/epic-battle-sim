"""Validate the paired replay on synthetic snapshots without rendering a video."""
import io
import json
import unittest
from unittest.mock import patch

try:
    if __package__:
        from . import cowpens_replay as replay
    else:
        import cowpens_replay as replay
except ModuleNotFoundError as exc:
    if exc.name not in ('PIL', 'numpy'):
        raise
    replay = None


def read_ticks(ticks):
    rows = [dict(type='event', t=1980)]
    for t in ticks:
        rows.append(dict(type='snap', t=t, cmds={'howard': dict(k='Hold', cmd_pos=[10, 20])},
                         els=[dict(i=8, c='howard')]))
    with patch('builtins.open', return_value=io.StringIO('\n'.join(map(json.dumps, rows)))):
        return replay.snapshots('synthetic.snap')


def panel(revised):
    frames = {}
    for t in range(1980, 2761, 2):
        order = 'Hold' if t < 2100 else 'Withdraw'
        if not revised and t >= 2280:
            order = 'Attack'
        els = {i: dict(i=i, c='howard', x=1100 + i, y=740, st='Steady')
               for i in range(8, 14)}
        els[8].update(n='Virginia left', x=1302, y=937)
        els[19] = dict(i=19, c='other', n='Legion infantry 2', x=1302, y=931)
        els[12].update(y=270, st='Routing' if t < 2650 else 'Rallying')
        frames[t] = (order, els, [1150, 740 if t < 2650 else 669])
    return frames


@unittest.skipIf(replay is None, 'Cowpens replay requires Pillow and NumPy')
class CowpensReplay(unittest.TestCase):
    def test_clock_uses_scenario_start_and_zero_padded_seconds(self):
        for elapsed, expected in [(0, '06:45:00'), (900, '07:00:00'), (1980, '07:18:00'),
                                  (2278, '07:22:58'), (2280, '07:23:00'),
                                  (2650, '07:29:10'), (2760, '07:31:00')]:
            with self.subTest(elapsed=elapsed):
                self.assertEqual(replay.clock(elapsed), expected)

    def test_snapshots_keep_every_tick_including_both_endpoints(self):
        frames = read_ticks(range(1978, 2763, 2))
        self.assertEqual(list(frames), list(range(1980, 2761, 2)))
        self.assertEqual(frames[1980], ('Hold', {8: dict(i=8, c='howard')}, [10, 20]))

    def test_no_missing_duplicate_fractional_or_reordered_ticks(self):
        ticks = list(range(1980, 2761, 2))
        for replacement in ([], [1982, 1982, 1984], [1982.5, 1984], [1984, 1982]):
            with self.subTest(replacement=replacement), self.assertRaises(ValueError):
                read_ticks(ticks[:1] + replacement + ticks[3:])
        with self.assertRaises(ValueError):
            read_ticks(ticks[:-1])

    def test_wrong_shift_cannot_keep_the_caption(self):
        pair = [panel(False), panel(True)]
        pair[1][2650][2][1] = 710
        with self.assertRaisesRegex(ValueError, '71 m'):
            replay.verify(pair)

    def test_orders_may_diverge_at_the_decision(self):
        replay.verify([panel(False), panel(True)])

    def test_even_a_position_change_before_the_decision_invalidates_the_pair(self):
        pair = [panel(False), panel(True)]
        pair[1][2278][1][9]['x'] += 1
        with self.assertRaisesRegex(ValueError, '07:22:58'):
            replay.verify(pair)

    def test_each_panel_must_follow_its_own_order_rule(self):
        for index, wrong in [(0, 'Withdraw'), (1, 'Attack')]:
            with self.subTest(panel=index):
                pair = [panel(False), panel(True)]
                _, els, centre = pair[index][2280]
                pair[index][2280] = (wrong, els, centre)
                with self.assertRaisesRegex(ValueError, '07:23:00'):
                    replay.verify(pair)

    def test_rally_caption_requires_a_rally_and_stationary_revised_companies(self):
        for ident, update in [(12, dict(st='Routing')), (8, dict(x=1303))]:
            with self.subTest(ident=ident):
                pair = [panel(False), panel(True)]
                pair[1][2650][1][ident].update(update)
                with self.assertRaises(ValueError):
                    replay.verify(pair)


if __name__ == '__main__':
    unittest.main()
