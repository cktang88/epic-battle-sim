"""Exercise the thin counter through the same JSONL interface as a CLI snapshot."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


def audit(*changes):
    bodies = []
    for i, change in enumerate(changes):
        body = dict(i=i, n=f'Block {i}', c=f'Command {i}', s='a', st='Steady', a='Idle',
                    x=500 * i, y=200, f=0, w=117, d=14.4, fm='manipular', m=520)
        bodies.append({**body, **change})
    with tempfile.TemporaryDirectory() as directory:
        snap = Path(directory) / 'thin.jsonl'
        snap.write_text(json.dumps(dict(clock='10:06', els=bodies)) + '\n', encoding='utf-8')
        script = Path(__file__).with_name('realism_audit.py')
        return json.loads(subprocess.check_output([sys.executable, str(script), str(snap)]))


class ThinBodies(unittest.TestCase):
    def test_float_at_floor_and_one_decimetre_below(self):
        for depth in (14.4, 14.399999618530273, 14.5):
            with self.subTest(depth=depth):
                self.assertEqual(audit(dict(d=depth, r0=16))['thin_pct'], 0)
        self.assertEqual(audit(dict(d=14.3, r0=16))['thin_pct'], 100)

    def test_order_is_independent_of_the_observed_shape(self):
        # The same 117 x 14.4 m footprint falls below the floor for 32 ordered ranks.
        self.assertEqual(audit(dict(r0=32))['thin_pct'], 100)
        # Older snapshots omit r0. The formation defaults to eight ranks at 1.8 m.
        self.assertEqual(audit(dict(d=7.2), dict(d=7.1))['thin_pct'], 50)

    def test_half_decimetres_follow_the_engine(self):
        # Five ranks at 0.9 m give 2.25 m exactly in f32, rounded up to 2.3.
        # Three give 1.3499999 m in f32, which write_snap rounds to 1.3.
        self.assertEqual(audit(dict(fm='shield_wall', r0=5, d=2.2))['thin_pct'], 100)
        self.assertEqual(audit(dict(fm='shield_wall', r0=3, d=1.3))['thin_pct'], 0)

    def test_width_and_transition_eligibility(self):
        result = audit(dict(r0=16, d=10, w=100), dict(r0=16, d=10, w=100.1),
                       dict(r0=16, d=10, fx='column'), dict(r0=16, d=10, st='Routing'))
        self.assertEqual(result['thin'], 1)
        self.assertEqual(result['thin_pct'], 50)


if __name__ == '__main__':
    unittest.main()
