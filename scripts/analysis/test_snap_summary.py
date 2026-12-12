"""Read a small end record, including historical snapshots without surrender totals."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class SnapSummary(unittest.TestCase):
    def test_surrender_counts_only_prisoners_taken_by_capitulation(self):
        old = dict(id='old', lost=70, men0=100, killed=20, broke=None)
        sides = [old, dict(old, id='recorded', captured=50, surrender_killed=5, surrender_captured=30),
                 dict(old, id='none', captured=50, surrendered=0)]
        end = dict(type='end', t=60, winner=None, sides=sides, checkpoints=[])
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'test.snap'
            path.write_text(json.dumps(end) + '\n')
            cli = Path(__file__).with_name('snap_summary.py')
            output = subprocess.check_output([sys.executable, cli, path], text=True)
        self.assertEqual(output.count('surrendered '), 2)
        self.assertIn('old: lost 70/100 killed 20 broke=None', output)
        self.assertIn('recorded: lost 70/100 killed 20 captured 50 broke=None', output)
        self.assertIn('surrendered 30.0 (included in captured)', output)
        self.assertIn('killed during surrender 5.0 (included in killed)', output)
        self.assertIn('surrendered 0.0 (included in captured)', output)


if __name__ == '__main__':
    unittest.main()
