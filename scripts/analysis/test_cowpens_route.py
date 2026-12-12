"""Guard the timing and interpretation of the paired post-pursuit replay."""
import unittest
import io
from unittest.mock import Mock

try:
    if __package__:
        from . import cowpens_route as route
    else:
        import cowpens_route as route
except ModuleNotFoundError as exc:
    if exc.name not in ('PIL', 'numpy'):
        raise
    route = None


def panel(trial):
    frames = {}
    for t in range(2340, 4215, 2):
        order = 'Attack' if trial and t >= 2610 else 'Withdraw'
        distance = max(0, t - 2440)
        y = max(740, 848 - distance) if trial else min(1300, 848 + distance)
        company = dict(x=860, y=y, a='Pursuing' if t < 2442 else 'Moving',
                       k=[[13, 1]] if trial and t == 2616 else [],
                       st='Routing' if trial and t >= 3958 else 'Steady')
        frames[t] = (order, {27: company}, None)
    return frames


@unittest.skipIf(route is None, 'Cowpens route replay requires Pillow and NumPy')
class CowpensRoute(unittest.TestCase):
    def test_timeline_requires_the_recorded_pair_and_isolated_pursuit_contact(self):
        run = {}
        for t in range(3900, 4501, 2):
            company = dict(c='71st', st='Routing' if t >= 3958 else 'Steady')
            us = dict(c='howard', i=13, k=[[27, 0]] if t <= 3958 or t == 4214 else [])
            run[t] = ('Attack', {13: us, 27: company}, None)
        route.check_window(run)
        run[4214][1][27]['st'] = 'Steady'
        with self.assertRaises(ValueError):
            route.check_window(run)
        run[4214][1][27]['st'] = 'Routing'
        run[4216][1][13]['k'] = [[27, 0]]
        with self.assertRaises(ValueError):
            route.check_window(run)

    def test_advance_requires_three_companies_across_threshold_at_once(self):
        def tick(ys):
            return ('Attack', {i: dict(y=y) for i, y in zip((9, 10, 11, 13), ys)}, None)

        run = {2608: tick([50]*4), 2610: tick([3, 0, 2, 1]),
               2612: tick([14, 11, 12, 1]), 2614: tick([3, 11, 13, 1])}
        self.assertIsNone(route.first_advance(run))
        run[2616] = tick([14, 11, 13, 1])
        self.assertEqual(route.first_advance(run), 2616)

    def test_loss_comparison_requires_a_complete_battle(self):
        path = Mock()
        path.open.return_value = io.StringIO('{"type":"snap","t":4200}')
        with self.assertRaises(ValueError):
            route.us_loss(path)
        path.open.return_value = io.StringIO(
            '{"type":"end","t":5400,"sides":[{"id":"br"},{"id":"us","lost":60,"men0":200}]}')
        self.assertEqual(route.us_loss(path), 0.3)

    def test_stale_contact_score_invalidates_the_trial_caption(self):
        path = Mock()
        path.open.return_value = io.StringIO(
            '{"type":"end","t":5400,"checkpoints":[{"id":"k_bayonet","pass":true,"value":0.4}]}')
        with self.assertRaisesRegex(ValueError, 'score'):
            route.us_loss(path, trial=True)

    def test_recorded_sequence_is_accepted(self):
        route.check([panel(False), panel(True)])

    def test_paths_first_diverge_when_pursuit_ends(self):
        for t in (2440, 2442):
            with self.subTest(t=t):
                a, b = panel(False), panel(True)
                b[t][1][27]['y'] = 847 if t == 2440 else a[t][1][27]['y']
                with self.assertRaises(ValueError):
                    route.check([a, b])

    def test_both_companies_leave_pursuit(self):
        for index in (0, 1):
            with self.subTest(index=index):
                pair = [panel(False), panel(True)]
                pair[index][2442][1][27]['a'] = 'Pursuing'
                with self.assertRaises(ValueError):
                    route.check(pair)

    def test_attack_begins_at_2610_only_in_the_trial(self):
        for index, t, order in [(1, 2608, 'Attack'), (1, 2610, 'Withdraw'), (0, 2610, 'Attack')]:
            with self.subTest(index=index, t=t):
                pair = [panel(False), panel(True)]
                pair[index][t] = (order, *pair[index][t][1:])
                with self.assertRaises(ValueError):
                    route.check(pair)

    def test_first_contact_is_with_company_13_at_2616(self):
        for t, contacts in [(2614, [[13, 1]]), (2616, [[12, 1]]), (2616, [])]:
            with self.subTest(t=t, contacts=contacts):
                b = panel(True)
                b[t][1][27]['k'] = contacts
                with self.assertRaises(ValueError):
                    route.check([panel(False), b])

    def test_default_returns_to_the_waypoint_at_2892(self):
        a = panel(False)
        a[2892][1][27]['x'] += 10
        with self.assertRaises(ValueError):
            route.check([a, panel(True)])

    def test_trial_rout_starts_at_3958_and_is_still_visible_at_the_end(self):
        for t, state in [(3956, 'Routing'), (3958, 'Steady'), (4214, 'Steady')]:
            with self.subTest(t=t):
                b = panel(True)
                b[t][1][27]['st'] = state
                with self.assertRaises(ValueError):
                    route.check([panel(False), b])


if __name__ == '__main__':
    unittest.main()
