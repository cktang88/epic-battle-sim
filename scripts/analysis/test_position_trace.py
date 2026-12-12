"""End-to-end position comparisons using the CLI's JSONL snapshot fields."""
import csv
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


def anchor(ident, at, pos, kind='position', **extra):
    return dict(id=ident, kind=kind, command='wing', at=at, pos=pos, **extra)


def snap(t, *elements, **commands):
    return dict(type='snap', t=t, els=elements, cmds=commands)


def compare(checks, samples, *flags):
    scenario = dict(name='Trace', start='08:00', checkpoints=checks, oob=[
        dict(id='wing', children=[dict(id='group', children=[dict(id='leaf')])]),
        dict(id='other')
    ])
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / 'scenario.json'
        path.write_text(json.dumps(scenario), encoding='utf-8')
        recording = path.with_suffix('.jsonl')
        recording.write_text(''.join(json.dumps(row) + '\n' for row in samples), encoding='utf-8')
        script = Path(__file__).with_name('position_trace.py')
        result = subprocess.check_output([sys.executable, script, path, '--snap', recording, *flags], text=True)
    return list(csv.DictReader(io.StringIO(result)))


class PositionTrace(unittest.TestCase):
    def test_legacy_uses_fighting_descendants_then_fugitives(self):
        def body(c, x, m, st='Steady'):
            return dict(c=c, x=x, y=10, m=m, st=st)

        rows = compare([
            anchor('start', '08:00', [24, 10], kind='disposition', aspect='setup'),
            anchor('rout', '08:01', [80, 10]),
        ], [
            snap(0, body('wing', 0, 10), body('leaf', 32, 30, 'Rallying'),
                 body('group', 200, 500, 'Routing'), body('other', 99, 200)),
            dict(type='event', t=2),
            snap(60, body('leaf', 65, 10, 'Broken'), body('group', 85, 30, 'Routing'),
                 body('wing', 0, 50, 'Gone'), body('leaf', 200, 200, 'Surrendered')),
            dict(type='end', t=60),
        ])
        self.assertEqual([r['aspect'] for r in rows], ['setup', 'position'])
        self.assertEqual([r['map_role'] for r in rows], ['setup', 'absolute'])
        self.assertEqual([r['centroid_basis'] for r in rows], ['fighting', 'fugitives'])
        self.assertEqual([float(r['distance_m']) for r in rows], [0, 0])

    def test_relational_map_gaps_remain_diagnostic_even_with_a_missing_reference(self):
        near = dict(kind='near', reference='other', within_m=50)
        checks = [
            anchor('setup', '08:00', [100, 0], kind='disposition', aspect='setup', relation=near),
            anchor('near', '08:01', [130, 0], kind='disposition', relation=near),
            anchor('sector', '08:02', [900, 0], kind='disposition', relation=dict(kind='sector', x=[850, 950])),
        ]
        samples = [
            snap(0, wing=dict(cmd_pos=[100, 0], cmd_formed=True)),
            snap(60, wing=dict(cmd_pos=[130, 0], cmd_formed=True), other=dict(cmd_pos=None)),
            snap(120, wing=dict(cmd_pos=[900, 0], cmd_formed=False)),
        ]
        rows = compare(checks, samples, '--midpoints')
        self.assertEqual([r['map_role'] for r in rows], ['setup', 'estimate', 'diagnostic', 'diagnostic'])
        self.assertEqual([r['relation_kind'] for r in rows], ['near', '', 'near', 'sector'])
        self.assertEqual([r['centroid_basis'] for r in rows], ['fighting', 'fighting', 'fighting', 'fugitives'])
        self.assertEqual([float(r['distance_m']) for r in rows], [0, 0, 0, 0])
        self.assertEqual(list(rows[0])[-4:], ['distance_m', 'map_role', 'relation_kind', 'centroid_basis'])

    def test_legacy_elements_reveal_a_change_of_centroid_basis(self):
        # The remaining line disappears, leaving only the fugitives already at x=900.
        line = dict(c='leaf', x=100, y=0, m=10, st='Steady')
        fugitives = dict(c='group', x=900, y=0, m=30, st='Broken')
        for precise in (False, True):
            with self.subTest(cmd_pos=precise):
                samples = [snap(0, line, fugitives), snap(60, fugitives)]
                left = 100.025 if precise else 100
                if precise:
                    # Some recordings have unrounded positions but no cmd_formed flag.
                    samples[0]['cmds']['wing'] = dict(cmd_pos=[left, 0])
                    samples[1]['cmds']['wing'] = dict(cmd_pos=[900, 0])
                checks = [anchor('before', '08:00', [left, 0]), anchor('after', '08:01', [900, 0])]
                rows = compare(checks, samples, '--midpoints')
                self.assertEqual([r['distance_m'] for r in rows], ['0.0', '0.0'])
                rows = compare([anchor('between', '08:00:30', [500, 0])], samples)
                self.assertEqual((rows[0]['sim_sample'], rows[0]['distance_m']), ('missing', ''))

    def test_irregular_samples_and_inferred_midpoint_are_distinct(self):
        checks = [anchor('last', '08:01:15', [60, 30]),
                  anchor('first', '08:00:15', [0, 30]),
                  anchor('leader', '08:00:45', [500, 150], leader=True),
                  anchor('shape', '08:00:45', None, kind='disposition')]
        samples = [snap(5, wing=dict(cmd_pos=[-7, 34], leader_pos=[500, 110])),
                   snap(45, wing=dict(cmd_pos=[33, 34], leader_pos=[500, 150])),
                   snap(80, wing=dict(cmd_pos=[68, 34], leader_pos=[500, 185]))]
        rows = compare(checks, samples, '--midpoints')
        self.assertEqual([r['reference'] for r in rows], ['checkpoint', 'inferred', 'checkpoint', 'checkpoint'])
        self.assertEqual([r['sim_sample'] for r in rows], ['interpolated', 'snapshot', 'interpolated', 'snapshot'])
        self.assertEqual([float(r['distance_m']) for r in rows], [5, 5, 5, 0])
        self.assertEqual([r['centroid_basis'] for r in rows], ['unknown', 'unknown', 'unknown', 'leader'])
        self.assertEqual(rows[-1]['subject'], 'leader')
        mid = rows[1]
        self.assertEqual((mid['from_id'], mid['to_id'], mid['aspect']), ('first', 'last', 'diagnostic'))
        self.assertEqual((float(mid['reference_x_m']), mid['clock']), (30, '08:00:45'))
        rows = compare(checks, samples, '--every', '20')
        self.assertEqual([r['clock'] for r in rows if r['reference'] == 'inferred'], ['08:00:35', '08:00:55'])

    def test_no_extrapolation_or_interpolation_through_an_absence(self):
        rows = compare([
            anchor('early', '08:00', [0, 0]), anchor('first', '08:00:10', [10, 0]),
            anchor('last', '08:01', [60, 0]), anchor('late', '08:02', [120, 0]),
            anchor('leader', '08:00:10', [10, 0], leader=True),
        ], [
            snap(10, wing=dict(cmd_pos=[10, 0])),
            snap(20, dict(c='wing', m=1, x=20, y=0, st='Steady'), wing=dict(cmd_pos=None)),
            snap(50, wing=dict(cmd_pos=[50, 0])),
            snap(60, wing=dict(cmd_pos=[55, 0])),
            snap(60, wing=dict(cmd_pos=[60, 0])),
        ], '--every', '5')
        self.assertEqual([r['sim_sample'] for r in rows],
                         ['outside_recording', 'snapshot', 'snapshot', 'outside_recording', 'missing'])
        self.assertEqual([r['distance_m'] for r in rows], ['', '0.0', '0.0', '', ''])
        self.assertEqual([r['centroid_basis'] for r in rows], ['missing', 'unknown', 'unknown', 'missing', 'missing'])

    def test_missing_neighbor_and_conflicting_positions_cannot_create_a_segment(self):
        rows = compare([
            anchor('before', '08:00:10', [10, 0]),
            anchor('left', '08:00:40', [40, 0]), anchor('right', '08:00:40', [80, 0]),
            anchor('last', '08:01', [60, 0]),
        ], [
            snap(0, wing=dict(cmd_pos=None)),
            snap(20, wing=dict(cmd_pos=[20, 0])),
            snap(60, wing=dict(cmd_pos={'x': 60, 'y': 0})),
        ], '--midpoints')
        self.assertEqual([r['sim_sample'] for r in rows],
                         ['missing', 'interpolated', 'interpolated', 'snapshot'])
        self.assertEqual([r['distance_m'] for r in rows], ['', '0.0', '40.0', '0.0'])

    def test_change_of_centroid_basis_blocks_only_command_interpolation(self):
        # The last formed body breaks. No body actually passes through x=505.
        samples = [
            snap(0, wing=dict(cmd_pos=[100, 0], cmd_formed=True, leader_pos=[10, 0])),
            snap(60, wing=dict(cmd_pos=[910, 0], cmd_formed=False, leader_pos=[70, 0])),
            snap(120, wing=dict(cmd_pos=[970, 0], cmd_formed=False)),
        ]
        rows = compare([
            anchor('formed', '08:00', [100, 0]),
            anchor('switch', '08:00:30', [505, 0], kind='disposition'),
            anchor('fugitives', '08:01', [910, 0]),
            anchor('flight', '08:01:30', [940, 0]),
            anchor('leader', '08:00:30', [40, 0], leader=True),
        ], samples)
        self.assertEqual([r['sim_sample'] for r in rows],
                         ['snapshot', 'missing', 'snapshot', 'interpolated', 'interpolated'])
        self.assertEqual([r['distance_m'] for r in rows], ['0.0', '', '0.0', '0.0', '0.0'])
        self.assertEqual([r['centroid_basis'] for r in rows],
                         ['fighting', 'missing', 'fugitives', 'fugitives', 'leader'])

    def test_rout_and_rally_inside_a_segment_block_inferred_rows(self):
        samples = [
            snap(0, wing=dict(cmd_pos=[10, 0], cmd_formed=True)),
            snap(30, wing=dict(cmd_pos=[40, 0], cmd_formed=True)),
            snap(30, wing=dict(cmd_pos=[900, 0], cmd_formed=False)),
            snap(60, wing=dict(cmd_pos=[70, 0], cmd_formed=True)),
        ]
        checks = [anchor('start', '08:00', [10, 0]), anchor('end', '08:01', [70, 0])]
        for flags in [('--midpoints',), ('--every', '10')]:
            with self.subTest(flags=flags):
                rows = compare(checks, samples, *flags)
                self.assertEqual([r['reference'] for r in rows], ['checkpoint', 'checkpoint'])
                self.assertEqual([r['distance_m'] for r in rows], ['0.0', '0.0'])


if __name__ == '__main__':
    unittest.main()
