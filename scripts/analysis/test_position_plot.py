"""Inspect the rendered SVG using the standard library only."""
import csv
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET


def row(t, x, y, ident, to=None, status='snapshot', subject='command'):
    available = status in ('interpolated', 'snapshot')
    return dict(battle='Hill & Plain', command='A < B', subject=subject,
                elapsed_s=60*t, clock=f'08:{t:02}:00', from_id=ident, to_id=to or ident,
                reference='inferred' if to else 'checkpoint',
                aspect='diagnostic' if to else ('setup' if not t else 'disposition'),
                reference_x_m=x, reference_y_m=y, sim_sample=status,
                sim_x_m=x+3 if available else '', sim_y_m=y-4 if available else '')


def plot(rows, *flags):
    with tempfile.TemporaryDirectory() as folder:
        src = Path(folder) / 'trace.csv'
        with src.open('w', newline='', encoding='utf-8') as f:
            writer = csv.DictWriter(f, fieldnames=rows[0])
            writer.writeheader()
            writer.writerows(rows)
        script = Path(__file__).with_name('position_plot.py')
        output = subprocess.check_output([sys.executable, script, src, *flags])
        return ET.fromstring(output)


def marks(svg, kind):
    return svg.findall(f'.//*[@data-kind="{kind}"]')


class PositionPlot(unittest.TestCase):
    def test_map_points_gaps_and_interpolation_are_diagnostic(self):
        svg = plot([row(0, 100, 180, 'start'), row(30, 120, 200, 'end'),
                    row(15, 110, 190, 'start', 'end', 'interpolated')])
        labels = [el.text for el in svg.findall('.//{*}text')]
        for label in ('POSITION DIAGNOSTICS', 'Scenario map point', 'MAP POINT', 'MAP GAP',
                      'Interpolated simulation (≈)', 'Estimated path (est.)'):
            self.assertIn(label, labels)
        description = svg.find('{*}desc').text
        for phrase in ('straight-line distance to scenario coordinates',
                       'A relational check can pass even with a large gap',
                       'unscored visual estimates', 'Missing samples break both tracks'):
            self.assertIn(phrase, ' '.join(labels))
            self.assertIn(phrase, description)
        self.assertIn('08:30:00, map gap 5.0 metres', description)
        self.assertIn('Scenario map point', marks(svg, 'historical')[0].find('{*}title').text)
        self.assertIn('Unscored', marks(svg, 'inferred-track')[0].find('{*}title').text)
        footer = svg.findall('{*}text')[-1]
        self.assertGreater(int(svg.get('height')), int(footer.get('y')))

    def test_projected_positions_share_a_scale_and_estimates_remain_distinct(self):
        svg = plot([row(30, 120, 200, 'b'), row(0, 100, 180, 'a'),
                    row(15, 110, 190, 'a', 'b', 'interpolated')])
        self.assertEqual(svg.tag, '{http://www.w3.org/2000/svg}svg')
        self.assertEqual(svg.get('role'), 'img')
        words = ' '.join(svg.itertext())
        for label in ['Hill & Plain', 'A < B', '08:15:00', '5.0 m', '1*', 'unscored']:
            self.assertIn(label, words)
        a, b = marks(svg, 'historical')
        dx = float(b.get('cx')) - float(a.get('cx'))
        dy = float(b.get('cy')) - float(a.get('cy'))
        self.assertGreater(dx, 0)
        self.assertAlmostEqual(dx, dy, delta=0.02)
        self.assertEqual(len(marks(svg, 'snapshot')), 2)
        self.assertEqual(len(marks(svg, 'interpolated')), 1)
        self.assertEqual(len(marks(svg, 'estimate-row')), 1)
        self.assertIn('stroke-dasharray', marks(svg, 'inferred-track')[0].attrib)
        self.assertNotIn('stroke-dasharray', marks(svg, 'simulation-track')[0].attrib)
        self.assertFalse(any('href' in name for element in svg.iter() for name in element.attrib))

    def test_neither_track_crosses_an_unrecorded_or_missing_interval(self):
        # Two adjacent supported checkpoints alone do not establish continuity.
        svg = plot([row(0, 100, 200, 'a'), row(5, 105, 205, 'a', 'b'), row(10, 110, 210, 'b'),
                    row(20, 120, 220, 'c'), row(25, 125, 225, 'c', 'd', 'missing'),
                    row(30, 130, 230, 'd'), row(40, 140, 240, 'e', status='outside_recording')])
        for key in ('inferred-track', 'simulation-track'):
            segments = marks(svg, key)
            self.assertEqual(len(segments), 1)
            self.assertIn('08:10:00', ''.join(segments[0].itertext()))
        self.assertEqual(len(marks(svg, 'historical')), 5)
        self.assertIn('Missing', ' '.join(svg.itertext()))
        self.assertIn('Outside run', ' '.join(svg.itertext()))

    def test_leaders_are_separate_and_shared_positions_share_a_key(self):
        svg = plot([row(0, 0, 0, 'a'), row(0, 100, 200, 'l', subject='leader'),
                    row(4, 100, 200, 'm', subject='leader')], '--cmd', 'A < B', '--subject', 'leader')
        self.assertEqual(len(marks(svg, 'historical')), 2)
        self.assertIn('1,2', list(svg.itertext()))
        self.assertFalse(marks(svg, 'simulation-track'))

    def test_frequent_samples_do_not_expand_the_time_table(self):
        rows = [row(0, 100, 200, 'start'), row(40, 140, 200, 'end')]
        rows.extend(row(n, 100 + n, 200, 'start', 'end') for n in range(1, 40))
        svg = plot(rows)
        self.assertEqual(len(marks(svg, 'checkpoint-row')), 2)
        self.assertEqual(len(marks(svg, 'estimate-row')), 0)
        self.assertEqual(len(marks(svg, 'snapshot')), 41)
        self.assertIn('39 estimates', ' '.join(svg.itertext()))


if __name__ == '__main__':
    unittest.main()
