"""Check snapshot timelines and end records, including older records with fewer fields."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


def summary(*records):
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / 'test.snap'
        path.write_text(''.join(json.dumps(row) + '\n' for row in records))
        cli = Path(__file__).with_name('snap_summary.py')
        return subprocess.check_output([sys.executable, cli, path], text=True)


class SnapSummary(unittest.TestCase):
    def test_surrendered_elements_are_separate_from_routs_and_have_no_remaining_strength(self):
        first = dict(s='blue', c='wing', m=80, x=20, y=10, M=0.8, C=0.6, st='Steady', k=[])
        second = dict(first, m=20, x=120, y=60, M=0.3, C=0.1)
        surrendered = dict(second, m=0, st='Surrendered')
        output = summary(
            dict(type='snap', t=0, clock='08:00', els=[first, second]),
            dict(type='snap', t=300, clock='08:05', els=[dict(first, st='Routing'), surrendered]),
            dict(type='snap', t=600, clock='08:10', els=[dict(first, m=0, st='Surrendered'), surrendered]))
        start, mixed, empty = [' '.join(line.split()) for line in output.splitlines() if 'wing' in line]
        self.assertIn('( 40, 20) men 100/ 100 M 0.70 C 0.50', start)
        self.assertIn('rout 0 surrendered 0', start)
        self.assertIn('( 20, 10) men 80/ 100 M 0.80 C 0.60', mixed)
        self.assertIn('rout 1 surrendered 1', mixed)
        self.assertIn('( -, -) men 0/ 100 M - C -', empty)
        self.assertIn('rout 0 surrendered 2', empty)

    def test_missing_measurements_show_explanation_when_available(self):
        missing = dict(id='ratio', grade='C', value=-1.0, measured='undefined ratio', **{'pass': False})
        checks = [missing, dict(missing, id='observed', value=0.0, measured='zero'),
                  dict(id='legacy', grade='B', value=-1.0, **{'pass': False})]
        output = summary(dict(type='end', t=60, winner=None, sides=[], checkpoints=checks))
        lines = [' '.join(line.split()) for line in output.splitlines()]
        self.assertIn('[C] FAIL ratio undefined ratio', lines)
        self.assertIn('[C] FAIL observed value=0.000', lines)
        self.assertIn('[B] FAIL legacy value=-1.000', lines)

    def test_surrender_counts_only_prisoners_taken_by_capitulation(self):
        old = dict(id='old', lost=70, men0=100, killed=20, broke=None)
        sides = [old, dict(old, id='recorded', captured=50, surrender_killed=5, surrender_captured=30),
                 dict(old, id='none', captured=50, surrendered=0)]
        end = dict(type='end', t=60, winner=None, sides=sides, checkpoints=[])
        output = summary(end)
        self.assertEqual(output.count('surrendered '), 2)
        self.assertIn('old: lost 70/100 killed 20 broke=None', output)
        self.assertIn('recorded: lost 70/100 killed 20 captured 50 broke=None', output)
        self.assertIn('surrendered 30.0 (included in captured)', output)
        self.assertIn('killed during surrender 5.0 (included in killed)', output)
        self.assertIn('surrendered 0.0 (included in captured)', output)


if __name__ == '__main__':
    unittest.main()
