"""Local score plumbing fixtures. No engine build, simulator or network connection."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

if __package__:
    from . import track
else:
    import track
from analysis.test_weight_audit import example, outcomes


SCRIPTS = Path(__file__).resolve().parents[1]
POD = SCRIPTS / 'runpod'


def compact(version='historical-v3.6', offset=0, runs=4, score=37):
    return (f'# scoring_version {version} seed0 {offset} runs {runs} scenarios 2\n'
            f'cannae.json {score}\ntests/line_2.json 100\n')


class ScoreScripts(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.work = Path(work.name)

    def script(self, name, source):
        path = self.work / name
        path.write_text(source)
        path.chmod(0o700)
        return path

    def command(self, path, *args, stdin=None, **env):
        local = dict(os.environ, POD_AB_SEEDS='', NOISE='3', BSIM_TUNE='',
                     BSIM_BASE_TUNE='', BSIM_VARIANT_TUNE='')
        return subprocess.run([path, *args], env={**local, **env}, cwd=self.work, text=True,
                              input=stdin, capture_output=True, timeout=10)

    def test_compare_recomputes_the_pair_on_matching_versions(self):
        cli = self.script('fixture cli', '''#!/bin/sh
echo "$BSIM_TUNE $4" >> calls
echo "  scoring version: ${VERSION:-historical-v3.7}"
echo "  Weighted components 94.2%."
case "$BSIM_TUNE" in
  *variant*) score=45.1;;
  *) score=44.1;;
esac
echo "  BATTLE FIDELITY (outcome-limited closeness): $score%"
echo "  HISTORICAL FIDELITY SCORE: 85.1%"
''')
        result = self.command(SCRIPTS / 'compare.sh', cli, cli, 'cannae.json',
                              BSIM_BASE_TUNE='{"base":1}', BSIM_VARIANT_TUNE='{"variant":1}')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('44.1', result.stdout)
        self.assertIn('45.1', result.stdout)
        self.assertIn('historical-v3.7, runs 6', result.stdout)
        self.assertEqual((self.work / 'calls').read_text().splitlines(),
                         ['{"base":1} 4', '{"variant":1} 4', '{"base":1} 6', '{"variant":1} 6'])
        for version in ('historical-v3.5', ''):
            old = self.script('old', f'''#!/bin/sh
echo "  scoring version: {version}"
echo "  BATTLE FIDELITY (aspect-weighted closeness): 73.2%"
''')
            rejected = self.command(SCRIPTS / 'compare.sh', old, cli, 'cannae.json')
            self.assertNotEqual(rejected.returncode, 0)
            self.assertIn('scoring version', rejected.stderr)
            self.assertNotIn('delta', rejected.stdout)

    def test_worker_retains_seed_range_full_output_and_final_score(self):
        text = ('=== eval 4 runs in 0.4s  [cannae]\n  scoring version: historical-v3.6\n'
                '  BATTLE FIDELITY (outcome-limited closeness): 37.0%\n'
                '  HISTORICAL FIDELITY SCORE: 6.0%\n')
        second = text.replace('[cannae]', '[line_2]').replace('37.0%', '100%')
        args = [POD / 'qworker.sh', '--summarize', self.work, '4', '8',
                'scenarios/cannae.json', 'scenarios/tests/line_2.json']
        result = self.command(*args, stdin=text + second + '=== SUITE (2 battles)\n')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, compact(offset=8, score='37.0'))
        self.assertEqual((self.work / 'tests_line_2.json.txt').read_text(), second)
        for invalid in (text, text * 2, text + second.replace('v3.6', 'v3.7'),
                        text + second.replace('BATTLE FIDELITY', 'WEIGHTED')):
            self.assertNotEqual(self.command(*args, stdin=invalid).returncode, 0)

    def test_pod_patch_required_and_binary_terrain_preserved(self):
        # Capture uploads in a local repository and skip retry delays.
        pod = self.work / 'scripts/runpod'
        pod.mkdir(parents=True)
        for name in ('podsuite.sh', 'qworker.sh'):
            shutil.copy(POD / name, pod / name)
        self.script('scripts/runpod/pod.py', '''import os, shutil, sys
if sys.argv[1] == '--put':
    dest = sys.argv[3].split('.')[-1]
    if dest == 'patch' and os.environ.get('FAIL_UPLOAD'):
        sys.exit(1)
    shutil.copyfile(sys.argv[2], dest)
else:
    print('queued')
''')
        self.script('sleep', '#!/bin/sh\nexit 0\n')
        source, terrain = self.work / 'crates/source', self.work / 'scenarios/hill.u16'
        for path in (source, terrain):
            path.parent.mkdir()
        source.write_text('original')
        terrain.write_bytes(b'original\x00')

        def git(*args):
            subprocess.run(['git', *args], cwd=self.work, capture_output=True, check=True)

        def submit(**env):
            return self.command(pod / 'podsuite.sh', 'sample', PATH=f"{self.work}:{os.environ['PATH']}", **env)

        def apply(patch):
            return self.command('bash', '-c', 'source "$1"; apply_job_patch "$2"', 'test', pod / 'qworker.sh', patch)

        git('init')
        git('add', 'scripts', 'crates', 'scenarios')
        git('-c', 'user.name=Fixture', '-c', 'user.email=test@example.org', 'commit', '-m', 'base')
        job = self.work / 'job'
        self.assertEqual(submit().returncode, 0)
        self.assertIn('PATCH=\n', job.read_text())
        self.assertEqual(apply('').returncode, 0)
        job.unlink()
        source.write_text('changed')
        terrain.write_bytes(b'new\x00elevation')
        self.assertNotEqual(submit(FAIL_UPLOAD='1').returncode, 0)
        self.assertFalse(job.exists())
        self.assertEqual(submit().returncode, 0)
        self.assertIn('PATCH=/workspace/q/sample.patch\n', job.read_text())
        git('restore', 'crates', 'scenarios')
        self.assertEqual(apply('patch').returncode, 0)
        self.assertEqual(source.read_text(), 'changed')
        self.assertEqual(terrain.read_bytes(), b'new\x00elevation')
        self.assertNotEqual(apply('patch').returncode, 0)  # already applied
        self.assertNotEqual(apply('missing.patch').returncode, 0)
        (self.work / 'empty.patch').touch()
        self.assertNotEqual(apply('empty.patch').returncode, 0)

    def mock_pod(self):
        # Only these local files are reachable from the copied shell scripts.
        for name in ('podget.sh', 'podwait.sh', 'podab.sh', 'paired_scores.py'):
            shutil.copy(POD / name, self.work / name)
        self.script('pod.py', '''import re, sys
from pathlib import Path
print(Path(re.search(r"/res/([^.]+[.]txt)", sys.argv[1])[1]).read_text(), end="")
''')
        self.script('podsuite.sh', '''#!/bin/sh
echo "$1 $2 $5" >> queued
echo queued
''')

    def test_pod_deltas_require_complete_compatible_results(self):
        self.mock_pod()
        (self.work / 'old.txt').write_text(compact())
        new = self.work / 'new.txt'
        new.write_text(compact(score=50))
        output = self.command(self.work / 'podget.sh', 'old', 'new')
        self.assertEqual(output.returncode, 0, output.stderr)
        self.assertIn('real battles (1) +13.0', output.stdout)
        for invalid in (compact('historical-v3.7'), compact(offset=1), compact(runs=6),
                        compact().replace('line_2', 'line_3'), compact().replace('tests/line_2', 'cannae'),
                        compact().split('tests/')[0], 'cannae.json 55\n'):
            new.write_text(invalid)
            result = self.command(self.work / 'podget.sh', 'old', 'new')
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('Rerun both', result.stderr)
            self.assertNotIn('delta', result.stdout)

    def test_ab_cost_limit_matching_stages_and_no_uncalibrated_verdict(self):
        self.mock_pod()
        for n, runs in ((4, 4), (8, 4), (16, 8)):
            for side, score in (('b', 0), ('v', 100 if n == 16 else 50)):
                (self.work / f'job_{side}{n}.txt').write_text(compact(offset=n-runs, runs=runs, score=score))
        args = (self.work / 'podab.sh', 'job', '{}')
        result = self.command(*args)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn('BETTER', result.stdout)
        self.assertEqual((self.work / 'queued').read_text().splitlines(), ['job_b4 4 0', 'job_v4 4 0'])
        result = self.command(*args, POD_AB_SEEDS='16')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('seeds 1–16', result.stdout)
        self.assertIn('real battles (1) +75.0', result.stdout)
        for side in 'bv':
            (self.work / f'job_{side}8.txt').write_text(compact(offset=0))
        self.assertNotEqual(self.command(*args, POD_AB_SEEDS='16').returncode, 0)
        self.assertNotEqual(self.command(*args, POD_AB_SEEDS='32').returncode, 0)

    def test_tracking_separates_scoring_versions_from_archived_rows(self):
        path = self.work / 'history.md'
        path.write_text('## Legacy\n\n| old row |\n')
        track.record(example(offset=0), 'a', 2, path)
        track.record(outcomes(), 'b', 2, path)
        track.record(outcomes(), 'c', 2, path)
        history = path.read_text()
        self.assertIn('| old row |', history)
        self.assertIn('## historical-v2', history)
        self.assertEqual(history.count('## historical-v3.6'), 1)
        self.assertIn('| c | 1–2 | 30.0 | 30.0 |', history)
        with self.assertRaises(ValueError):
            track.record(outcomes(), 'd', 4, path)
        self.assertEqual(path.read_text(), history)


if __name__ == '__main__':
    unittest.main()
