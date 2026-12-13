"""Synthetic Cannae recordings for the sampled wing audit."""
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

if __package__:
    from . import cannae_flanks as flanks
else:
    import cannae_flanks as flanks


def wing(**changes):
    unit = dict(i=1, c="car_lib_w", st="Steady", md="Attack", a="Moving",
                x=0, y=0, gx=10, gy=0, f=0, fe="3@80", k=[], C=1.0)
    return dict(unit, **changes)


def recording(*frames):
    return [json.dumps(dict(type="snap", t=t, els=frames[i] if i < len(frames) else []))
            for i, t in enumerate(range(3600, 7201, 120))]


class CannaeFlanks(unittest.TestCase):
    def test_heading_wrap_and_strict_flip_threshold(self):
        run = flanks.measure(recording([wing(f=359)], [wing(f=1)], [wing(f=136)],
                                       [wing(f=272, gx=-10, fe="3@30")]))
        self.assertEqual(run["free_pairs"], 3)
        self.assertEqual(run["flip"], 1)
        self.assertEqual(run["flip_same_enemy"], 1)
        self.assertEqual(run["flip_goal_reverse"], 1)

    def test_free_samples_and_pairs_exclude_any_contact_and_non_attack_orders(self):
        run = flanks.measure(recording([wing(C=0)], [wing(k=[[9, 0]], C=0, f=180)],
                                       [wing(C=0.001)], [wing()], [wing(md="Hold", f=180)]))
        self.assertEqual((run["zero"], run["attack"]), (3, 4))
        self.assertEqual((run["free_zero"], run["free"]), (2, 3))
        self.assertEqual((run["flip"], run["free_pairs"]), (0, 1))
        self.assertEqual(run["march_pairs"], 3)

    def test_contacts_use_struck_aspect_and_count_touched_companies_once(self):
        west = wing(k=[[3, 0], [4, 0]])
        east = wing(i=2, c="car_lib_e", k=[[4, 0]])
        right = dict(i=3, c="rom_inf_r", st="Steady", k=[[1, 1]])
        left = dict(i=4, c="rom_inf_l", st="Steady", k=[[1, 0], [2, 2]])
        run = flanks.measure(recording([west, east, right, left]))
        self.assertEqual((run["touch"], run["contacts"]), (2, 3))
        self.assertEqual((run["flank"], run["rear"]), (1, 1))
        self.assertEqual((run["both"], run["both_assigned"]), (1, 1))

    def test_inclusive_window_without_gaps_or_repeated_times(self):
        rows = recording(*([wing()] for _ in range(31)))
        lines = [json.dumps(dict(type="snap", t=3480, els=[wing()]))] + rows
        lines.append(json.dumps(dict(type="snap", t=7320, els=[wing()])))
        run = flanks.measure(lines)
        self.assertEqual((run["samples"], run["free_pairs"]), (31, 30))
        self.assertIsNone(flanks.measure(rows[:-1]))
        self.assertIsNone(flanks.measure(rows[:8] + rows[7:]))
        self.assertIsNone(flanks.measure(rows[:8] + rows[9:]))

    def test_wrong_scenario_or_clock_is_rejected(self):
        rows = recording()
        first = json.loads(rows[0])
        for changes in (dict(cmds={"other": {}}), dict(clock="11:30")):
            with self.assertRaises(ValueError):
                flanks.measure([json.dumps(dict(first, **changes))] + rows[1:])

    def test_incomplete_seed_excluded_from_both_runs(self):
        with TemporaryDirectory() as root:
            dirs = [Path(root) / name for name in ("baseline", "candidate")]
            rows = recording([wing()])
            for i, path in enumerate(dirs):
                path.mkdir()
                (path / "1.snap").write_text("\n".join(rows))
                (path / "2.snap").write_text("\n".join(rows[i:]))
            out, err = StringIO(), StringIO()
            with redirect_stdout(out), redirect_stderr(err):
                flanks.main([*map(str, dirs), "--json", "--totals"])
            data = json.loads(out.getvalue())
            self.assertIn("Skipping seed 2", err.getvalue())
            self.assertEqual(data["seeds"], [1])
            for counts in data["runs"].values():
                self.assertEqual(counts["total"]["samples"], 31)


if __name__ == "__main__":
    unittest.main()
