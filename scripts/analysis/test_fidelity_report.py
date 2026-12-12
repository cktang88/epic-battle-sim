"""Pool small eval summaries with uneven chunks and incomplete observations."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

if __package__:
    from . import fidelity_report as report
else:
    import fidelity_report as report


def chunk(seed0=0, runs=1):
    hit = int(seed0 > 0)
    error = 20 * (1 - hit)
    pos = dict(observed=1, missing=runs - 1, mean=error, max=error, worst_seed=seed0 + 1)
    point = dict(id='line', aspect='disposition', grade='A', weight=3, weight_points=75,
                 closeness=hit, closeness_sd=0, points_lost=75 * (1 - hit), median=error,
                 measured=f'chunk {seed0}', z=dict(pos=error / 10), z_n=dict(pos=1, facing=0),
                 position_error_m=pos, commands=['wing'])
    point['pass'] = hit
    stable = dict(id='hold', aspect='disposition', grade='B', weight=2, weight_points=25,
                  closeness=1, closeness_sd=0, points_lost=0)
    wing = dict(command='wing', points_lost=point['points_lost'], phys_hard=hit,
                disp_z=dict(pos=error / 10, n=1 / runs), disp_z_n=dict(pos=1),
                contact_z=2 * hit, contact_n=1 + hit, phys=dict(facing=hit),
                phys_body_minutes_per_run=dict(facing=3 - 2 * hit))
    score = 100 - point['points_lost']
    return dict(scenario='battle', seed0=seed0, runs=runs, scoring_version='historical-v2',
                winners={'blue' if hit else 'red': runs}, fidelity=score, fidelity_score=40 + 60 * hit,
                constant_share=100, aspects=[dict(aspect='disposition', weight=1, n=2,
                closeness=score, points_lost=100 - score)], checkpoints=[point, stable], commands=[wing],
                physical=dict(overlap=hit, facing=hit))


class FidelityReport(unittest.TestCase):
    def test_pooled_rates_counts_population_variance_and_constant_share(self):
        a, b = chunk(), chunk(1, 3)
        b['checkpoints'].reverse()  # eval ranks each chunk by its losses
        b['commands'].append(dict(command='extra', points_lost=0, phys_hard=4))
        merged = report.merge([b, a])['battle']
        self.assertEqual((merged['seed0'], merged['runs']), (0, 4))
        self.assertEqual(merged['winners'], {'blue': 3, 'red': 1})
        self.assertEqual(merged['fidelity'], 81.25)
        self.assertEqual(merged['fidelity_score'], 85)
        self.assertEqual(merged['constant_share'], 25)
        self.assertEqual(merged['hard_violations'], {'overlap': 0.75})
        cp = merged['checkpoints'][0]
        self.assertEqual(cp['pass'], 0.75)
        self.assertAlmostEqual(cp['closeness_sd']**2, 3 / 16)
        self.assertNotIn('median', cp)
        self.assertNotIn('measured', cp)
        self.assertEqual(cp['z'], {'pos': 1})
        self.assertEqual(cp['z_n'], {'pos': 2, 'facing': 0})
        self.assertEqual(cp['position_error_m'], dict(observed=2, missing=2, mean=10, max=20, worst_seed=1))
        wing, extra = merged['commands']
        self.assertEqual(wing['disp_z']['pos'], 1)
        self.assertEqual(wing['disp_z_n']['pos'], 2)
        self.assertAlmostEqual(wing['contact_z'], 12 / 7)
        self.assertEqual(wing['phys']['facing'], 0.5)
        self.assertEqual(extra['phys_hard'], 3)

    def test_legacy_counts_and_missing_component(self):
        chunks = [chunk(), chunk(5, 3)]
        for b in chunks:
            del b['scoring_version']
            for c in b['checkpoints']:
                del c['weight_points']
                c.pop('z_n', None)
        chunks[1]['checkpoints'][0]['z'] = {}
        result = report.merge(chunks)['battle']
        self.assertNotIn('seed0', result)  # a gap in the seed range
        self.assertEqual(result['checkpoints'][0]['z'], {'pos': 2})
        self.assertEqual(result['constant_share'], 40)
        self.assertEqual(report.merge([chunks[0]])['battle'], chunks[0])

    def test_duplicate_seeds_or_incompatible_measurements_are_rejected(self):
        with self.assertRaisesRegex(ValueError, 'overlapping'):
            report.merge([chunk(2, 3), chunk(0, 3)])
        for field, value in [('scoring_version', 'older'), ('runs', 0), ('checkpoints', []), ('aspects', [])]:
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, field if field != 'runs' else 'run'):
                report.merge([chunk(), dict(chunk(1), **{field: value})])
        for field, value in [('weight_points', 50), ('grade', 'C'), ('commands', ['other']), ('test', {'pos': [10, 20]})]:
            other = chunk(1)
            other['checkpoints'][0][field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, field):
                report.merge([chunk(), other])

    def test_unobserved_position_does_not_become_zero_error(self):
        a, b = chunk(), chunk(1, 2)
        for part in (a, b):
            c = part['checkpoints'][0]
            c.update(z={}, z_n={'pos': 0}, position_error_m=dict(
                observed=0, missing=part['runs'], mean=None, max=None, worst_seed=None))
        cp = report.merge([a, b])['battle']['checkpoints'][0]
        self.assertEqual(cp['z_n'], {'pos': 0})
        self.assertIsNone(cp['position_error_m']['mean'])
        self.assertEqual(cp['position_error_m']['missing'], 3)
        self.assertEqual(report.measured(cp), 'No positions observed')

    def test_comparison_pairs_battles_and_allows_matching_seeds(self):
        base = report.merge([chunk(), dict(chunk(3), scenario='other')])
        variant = report.merge([chunk()])
        text = report.compare_section(base, variant, 'same seeds')
        self.assertIn('| disposition | 25.0 | 25.0 | +0.0 |', text)
        variant['battle']['scoring_version'] = 'different'
        with self.assertRaisesRegex(ValueError, 'scoring_version'):
            report.compare_section(base, variant, 'mixed versions')

    def test_suite_separates_setup_and_missing_locations(self):
        a, b = chunk(0, 3), chunk(2)
        b['scenario'] = 'absent'
        a['checkpoints'].append(dict(a['checkpoints'][0], id='deployment', aspect='setup'))
        b['checkpoints'][0]['position_error_m'] = dict(
            observed=0, missing=1, mean=None, max=None, worst_seed=None)
        lines = report.position_section(report.merge([a, b]))
        self.assertIn('| battle | 1/3 | 2 | 20.0 | 20.0 | `line` | 1 |', lines)
        self.assertIn('| absent | 0/1 | 1 | – | – | – | – |', lines)
        self.assertNotIn('constant closeness', report.suite_section(report.merge([b]), 1))

    def test_comparison_rejects_different_seed_samples(self):
        with self.assertRaisesRegex(ValueError, 'matching seed'):
            report.compare_section(report.merge([chunk()]), report.merge([chunk(1)]), 'different seeds')

    def test_comparison_recognises_matching_gaps_across_chunk_boundaries(self):
        a = report.merge([chunk(), chunk(1), chunk(4)])
        b = report.merge([chunk(0, 2), chunk(4)])
        self.assertIn('battle', report.compare_section(a, b, 'same seeds'))
        with self.assertRaisesRegex(ValueError, 'matching seed'):
            report.compare_section(a, report.merge([chunk(0, 2), chunk(3)]), 'different gap')

    def test_cli_combines_documents_and_eval_lines(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)
            (path / 'one.json').write_text(json.dumps(dict(battles=[chunk()])))
            (path / 'three.log').write_text('EVAL_JSON ' + json.dumps(chunk(1, 3)))
            cli = [sys.executable, report.__file__, directory]
            text = subprocess.check_output(cli, text=True)
            self.assertIn('75.0%', text)
            self.assertIn('pos 1.00 (2/4)', text)
            self.assertIn('Mean 10.0 m', text)
            self.assertNotIn('chunk 0', text)
            duplicate = subprocess.run(cli + [path / 'one.json'], capture_output=True, text=True)
            self.assertNotEqual(duplicate.returncode, 0)
            self.assertIn('overlapping', duplicate.stderr)
            self.assertNotIn('Traceback', duplicate.stderr)


if __name__ == '__main__':
    unittest.main()
