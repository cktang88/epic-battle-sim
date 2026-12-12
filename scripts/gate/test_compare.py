"""Synthetic gate fixtures. No simulator, battle data or build required."""
from contextlib import redirect_stderr
from hashlib import sha256
from io import StringIO
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

if __package__:
    from . import compare
else:
    import compare


def evaluation(offset, variant):
    # Both fidelities round to 50.0 in the text report. Legacy passes fall.
    close, passed = (0.50004, 0.25) if variant else (0.5, 0.5)
    doc = dict(scoring_version='historical-v3.1', runs=4, seed0=offset)

    def battle(name):
        points = [dict(id=cid, aspect='disposition', grade='A', weight=3, weight_points=50,
                       closeness=close, points_lost=50 * (1 - close), commands=['line'],
                       test=dict(kind='position', relation=dict(kind='near', reference='other',
                                                                 within_m=100)),
                       z=dict(relation=0.5), z_n=dict(relation=4), **{'pass': passed})
                  for cid in ('first', 'second')]
        aspect = dict(aspect='disposition', n=2, evidence=6, weight_set=3, weight=3,
                      closeness=close * 100, points_lost=100 * (1 - close))
        return dict(doc, scenario=name, checkpoints=points, aspects=[aspect],
                    fidelity=close * 100, fidelity_score=passed * 100)

    return dict(doc, battles=[battle('alpha'), battle('beta')])


class Gate(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.addCleanup(os.chdir, Path.cwd())
        os.chdir(root.name)
        self.out = Path('results')
        self.tune = Path('candidate.json')
        self.binary = Path('fake engine')
        self.tune.write_text('{"x": 1}')
        self.binary.write_bytes(b'mocked')
        Path('scenarios/terrain').mkdir(parents=True)
        Path('scenarios/terrain/alpha.u16').write_bytes(b'height')
        Path('scenarios/alpha.json').write_text('{"map":{"dem":{"file":"terrain/alpha.u16"}}}')
        Path('scenarios/beta.json').write_text('{}')
        self.calls = []

    def fake_eval(self, cmd, *, env, **kwargs):
        offset = int(cmd[cmd.index('--seed0') + 1])
        self.assertIn('--json', cmd)
        self.assertEqual(cmd[cmd.index('--runs') + 1], '4')
        self.assertEqual(cmd[2:4], ['scenarios/alpha.json', 'scenarios/beta.json'])
        self.assertIn(env['BSIM_TUNE'], ('', self.tune.read_text()))
        variant = bool(env['BSIM_TUNE'])
        self.calls.append((offset, variant))
        data = json.dumps(evaluation(offset, variant)).encode()
        return subprocess.CompletedProcess(cmd, 0, stdout=data)

    def resume(self, runner=None):
        with patch.object(compare.subprocess, 'run', side_effect=runner or self.fake_eval), redirect_stderr(StringIO()):
            return compare.gate(self.out, (self.tune, self.binary))

    def test_invalid_tuning_fails_before_scheduling_or_creating_a_cache(self):
        for raw in ('{"x": 1, "x": 2}', r'{"x": 1, "\u0078": 1}'):
            self.tune.write_text(raw)
            with self.subTest(raw=raw), self.assertRaisesRegex(ValueError, 'duplicate tuning key'):
                self.resume()
        for token in ('NaN', 'Infinity', '-Infinity', '1e999', '-1e39', '9' * 400):
            self.tune.write_text('{"x": ' + token + '}')
            with self.subTest(token=token), self.assertRaisesRegex(ValueError, 'nonfinite'):
                self.resume()
        self.assertFalse(self.out.exists())
        self.assertFalse(self.calls)

    def test_empty_overrides_and_identical_controls_remain_valid(self):
        def identical(cmd, **kwargs):
            result = self.fake_eval(cmd, **kwargs)
            result.stdout = json.dumps(evaluation(self.calls[-1][0], False)).encode()
            return result

        for name, raw in [('empty', '{}'), ('explicit', '{"post_stay_k": 1.0}')]:
            self.out = Path(name)
            self.tune.write_text(raw)
            with self.subTest(name=name):
                self.assertIn('SUM +0.000', self.resume(identical))
                self.assertEqual(self.calls[-2:], [(20, True), (20, False)])

    def test_paired_gate_uses_exact_fidelity_and_shared_comparison(self):
        report = self.resume()
        self.assertEqual(self.calls, [(i, v) for i in range(0, 24, 4) for v in (True, False)])
        self.assertIn('6 paired chunks (24 seeds), 2 battles', report)
        self.assertIn('SUM +0.008   mean 50.000 -> 50.004', report)
        self.assertIn('## Comparison', report)
        self.assertIn('### Sensitivity of the comparison', report)
        self.assertEqual(compare.gate(self.out), report)
        self.assertEqual(self.resume(), report)
        self.assertEqual(len(self.calls), 12)

    def test_failure_is_resumable_but_incomplete_data_is_not_reported(self):
        def interrupt(cmd, **kwargs):
            if len(self.calls) == 3:
                raise subprocess.CalledProcessError(1, cmd)
            return self.fake_eval(cmd, **kwargs)
        with self.assertRaises(subprocess.CalledProcessError):
            self.resume(interrupt)
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            compare.gate(self.out)
        self.resume()
        self.assertEqual(len(self.calls), 12)
        for side in 'vb':
            (self.out / side / 'c8.json').unlink()
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            compare.gate(self.out)

    def test_manifest_rejects_untracked_files_and_changed_inputs(self):
        self.out.mkdir()
        old = self.out / 'legacy.txt'
        old.write_text('old output')
        with self.assertRaisesRegex(ValueError, 'without a manifest'):
            self.resume()
        old.unlink()
        self.resume()
        for path in (self.tune, self.binary, Path('scenarios/alpha.json'),
                     Path('scenarios/terrain/alpha.u16')):
            original = path.read_bytes()
            path.write_bytes(original + b' ')
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, 'inputs changed'):
                self.resume()
            path.write_bytes(original)
        extra = self.out / 'b/c24.json'
        extra.write_text('{}')
        with self.assertRaisesRegex(ValueError, 'unexpected'):
            self.resume()
        extra.unlink()
        (self.out / 'v/c0.json').write_bytes((self.out / 'b/c0.json').read_bytes())
        with self.assertRaisesRegex(ValueError, 'checksum'):
            self.resume()
        self.assertEqual(len(self.calls), 12)

    def test_inputs_changed_during_eval_are_never_published(self):
        def change(cmd, **kwargs):
            result = self.fake_eval(cmd, **kwargs)
            self.binary.write_bytes(b'new binary')
            return result
        with self.assertRaisesRegex(ValueError, 'changed during'):
            self.resume(change)
        self.assertFalse((self.out / 'v/c0.json').exists())

    def test_shell_keeps_invariants_and_both_audits_after_valid_resume(self):
        # Exercise the shell plumbing with tiny stand-ins for the two audit tools.
        self.binary.write_text('''#!/bin/bash
set -eu
case "$1" in
  inv) test -n "$BSIM_TUNE"; echo "$2 {}";;
  run) test "$BSIM_SNAP_OUTLINE" = 1; echo "$BSIM_TUNE" > "$6";;
  *) exit 2;;
esac
''')
        self.binary.chmod(0o755)
        self.resume()
        scripts = Path('scripts')
        analysis = scripts / 'analysis'
        analysis.mkdir(parents=True)
        (scripts / 'gate').symlink_to(Path(compare.__file__).resolve().parent)
        (analysis / 'realism_audit.py').write_text('print(\'{"overlap": 0}\')\n')
        (analysis / 'formation_audit.py').write_text('''from pathlib import Path
import sys
d = Path(sys.argv[1])
files = list(d.glob('*.jsonl'))
assert len(files) == 8
assert all(bool(p.read_text().strip()) == (d.name == "snap_v") for p in files)
print('SUITE complete')
''')
        cmd = ['bash', 'scripts/gate/gate.sh', self.out, self.tune, self.binary.resolve()]
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE='1')
        result = subprocess.run(cmd, env=env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('GATE_DONE', result.stdout)
        self.assertEqual(result.stdout.count('SUITE complete'), 2)
        self.assertEqual(len((self.out / 'inv.txt').read_text().splitlines()), 8)
        self.assertIn('## Comparison', (self.out / 'score.txt').read_text())
        self.tune.write_text('{}')
        rejected = subprocess.run(cmd, env=env, capture_output=True, text=True)
        self.assertNotEqual(rejected.returncode, 0)
        self.assertNotIn('GATE_DONE', rejected.stdout)

    def test_invalid_chunks_even_with_matching_hashes(self):
        self.resume()
        key = 'b/c4.json'
        manifest = self.out / 'manifest.json'
        state = json.loads(manifest.read_text())
        for error, mutate in (
            ('seed0', lambda d: d.update(seed0=0)),
            ('runs', lambda d: d.update(runs=3)),
            ('metadata', lambda d: d['battles'][0].update(runs=3)),
            ('battle set', lambda d: d['battles'].pop()),
            ('duplicate', lambda d: d['battles'].append(d['battles'][0])),
            ('scoring_version', lambda d: [r.update(scoring_version='historical-v2')
                                           for r in [d, *d['battles']]]),
            ('test', lambda d: d['battles'][0]['checkpoints'][0]['test']['relation'].update(within_m=10)),
            ('weight_points', lambda d: d['battles'][0]['checkpoints'][0].update(weight_points=60)),
            ('fidelity', lambda d: d['battles'][0].update(fidelity=99)),
        ):
            with self.subTest(error=error):
                doc = evaluation(4, False)
                mutate(doc)
                raw = json.dumps(doc).encode()
                (self.out / key).write_bytes(raw)
                state['chunks'][key] = sha256(raw).hexdigest()
                manifest.write_text(json.dumps(state))
                with self.assertRaisesRegex(ValueError, error):
                    compare.gate(self.out)


if __name__ == '__main__':
    unittest.main()
