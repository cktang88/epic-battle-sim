"""Check the two flight measures on small JSONL snapshot pairs."""
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest


def enemy(x, y=0, **changes):
    body = dict(s='b', st='Steady', a='Idle', x=x, y=y, f=0, w=20, d=10,
                fm='manipular', m=300)
    return {**body, **changes}


def audit(*foes, track=((2, -15), (62, 0)), width=20, every=300):
    rows = []
    for t, x in track:
        runner = enemy(x, s='a', st='Routing', a='Fleeing', w=width)
        bodies = [dict(body, i=i, n=f'Body {i}', c=f'Cmd {i}')
                  for i, body in enumerate((runner, *foes))]
        snap = dict(clock='07:00', els=bodies)
        if t is not None:
            snap['t'] = t
        rows.append(json.dumps(snap))
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / 'flight.jsonl'
        path.write_text('\n'.join(rows) + '\n', encoding='utf-8')
        script = Path(__file__).with_name('realism_audit.py')
        result = subprocess.check_output([sys.executable, str(script), str(path),
                                          f'--every={every}', '--detail'], text=True)
        return json.loads(result.splitlines()[0]), result


class FlightAudit(unittest.TestCase):
    def test_cli_decimal_boundaries_are_independent_of_position(self):
        def cli(x):
            return struct.unpack('f', struct.pack('f', x))[0]

        # Across the 1024 m boundary, f32 positions can subtract to slightly
        # under 15 m of travel or slightly over the excluded 50 m box gap.
        for x in (1009.7, 1009.8, 118.7):
            with self.subTest(x=x):
                track = [(2, cli(x)), (62, cli(x + 15))]
                out, _ = audit(enemy(cli(x + 165)), track=track)
                self.assertEqual(out['onto_pct'], 100)
                self.assertEqual(out['flee_into_pct'], 100)
                track = [(2, cli(x - 16)), (62, cli(x))]
                self.assertEqual(audit(enemy(cli(x + 70)), track=track)[0]['onto_pct'], 0)

    def test_preserve_subdecimetre_input(self):
        out, _ = audit(enemy(150), track=[(2, 0), (62, 14.99999)])
        self.assertNotIn('onto_pct', out)
        self.assertEqual(audit(enemy(70.00001))[0]['onto_pct'], 100)
        self.assertEqual(audit(enemy(70, w=19.99999))[0]['onto_pct'], 100)

    def test_actual_seconds_and_shared_denominator(self):
        # Exactly 0.25 m/s east, jitter, exactly 0.25 m/s west, duplicate, backwards.
        track = [(2, 0), (32, 7.5), (92, 22.4), (212, -7.6), (212, 10), (210, 40)]
        out, _ = audit(enemy(150), track=track)
        self.assertEqual(out['flee_into_pct'], 50)
        self.assertEqual(out['onto_pct'], 50)

    def test_legacy_interval_only_when_timestamps_are_missing(self):
        out, _ = audit(enemy(150), track=[(None, 0), (None, 14.9), (None, -0.1)], every=60)
        self.assertEqual(out['flee_into_pct'], 0)
        self.assertEqual(out['onto_pct'], 0)

    def test_running_past_a_flank_and_rotated_frontage(self):
        # Heading east passes north of the narrow flank. Turn the same line
        # through 90 degrees and its padded front now reaches the heading.
        for facing, expected in [(0, 0), (90, 100)]:
            out, _ = audit(enemy(150, 50, f=facing, w=80))
            self.assertEqual(out['flee_into_pct'], 100)
            self.assertEqual(out['onto_pct'], expected)

    def test_first_crossing_can_be_a_different_enemy(self):
        # Nearest enemy behind. The broad line beyond 300 m intersects
        # before the narrower, nearer line. Only one hit is recorded.
        out, detail = audit(enemy(-80), enemy(310), enemy(460, w=340))
        self.assertEqual(out['flee_into_pct'], 0)
        self.assertEqual(out['onto_pct'], 100)
        self.assertIn('-- onto (1)', detail)
        self.assertIn("'Body 0', 'Body 3', 270", detail)

    def test_gap_and_enemy_eligibility(self):
        # Exactly 50 m between unpadded boxes falls outside the measure.
        out, _ = audit(enemy(70), enemy(110, a='Charging'), enemy(150, a='Pursuing'),
                       enemy(190, s='a'), enemy(230, fm='skirmish'), enemy(270, st='Broken'))
        self.assertEqual(out['flee_into_pct'], 100)
        self.assertEqual(out['onto_pct'], 0)
        self.assertEqual(audit(enemy(70.1))[0]['onto_pct'], 100)

    def test_padding_cap_and_sweep_endpoint(self):
        # Enemy half-depth 5 plus the maximum 40 m padding, and half-width
        # 10 plus 40 m at the end of the 300 m segment.
        for x, y, expected in [(350, 45, 100), (350.1, 45, 0), (350, 45.1, 0)]:
            out, _ = audit(enemy(x, y), width=120)
            self.assertEqual(out['onto_pct'], expected)


if __name__ == '__main__':
    unittest.main()
