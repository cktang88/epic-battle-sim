"""Fixed interpretations, common claims and missing evidence at Hastings."""
import json
import unittest

if __package__:
    from . import source_sensitivity as source
else:
    import source_sensitivity as source


SCENARIO = json.loads(source.SCENARIO.read_text(encoding='utf-8'))
EARLY, NOON, LATE = 5400, 11700, 24300  # elapsed seconds from 08:45


def snap(t, breton=80, centre=100, franco=120):
    cmds = {cmd: dict(cmd_pos=[x, 0] if x is not None else None, cmd_formed=True)
            for cmd, x in zip(source.COMMANDS, (breton, centre, franco))}
    return dict(type='snap', t=t, cmds=cmds)


def compare(*records):
    return source.compare(SCENARIO, map(json.dumps, records))


class SourceSensitivity(unittest.TestCase):
    def test_swapping_wings_preserves_the_shared_claim(self):
        for b, f, wp in ((80, 120, True), (120, 80, False)):
            result = compare(*(snap(t, b, 100, f) for t in (EARLY, NOON, LATE)))
            self.assertEqual(result['all_clocks'], dict(
                centre_between=True, william_of_poitiers=wp, carmen=not wp))
            self.assertEqual([r['clock'] for r in result['rows']], ['10:15', '12:00', '15:30'])
            self.assertEqual(result['rows'][0]['breton_east_m'], b - 100)

    def test_account_cannot_change_from_one_clock_to_the_next(self):
        result = compare(snap(EARLY), snap(NOON, 120, 100, 80), snap(LATE))
        self.assertEqual(result['all_clocks'], dict(
            centre_between=True, william_of_poitiers=False, carmen=False))

    def test_same_side_matches_neither_and_breaks_are_flagged(self):
        end = dict(type='end', sides=[dict(id='en', broke=10050), dict(id='nm', broke=None)])
        result = compare(snap(EARLY), snap(NOON, breton=105), snap(LATE), end)
        self.assertTrue(all(result['rows'][1][key] is False for key in source.CLAIMS))
        self.assertEqual([r['sides_already_broken'] for r in result['rows']], [[], ['en'], ['en']])
        self.assertIn('after army break (en 11:32:30)', source.report(result))

    def test_absence_ties_and_truncated_recording_are_unresolved(self):
        result = compare(snap(EARLY, breton=None), snap(NOON, breton=100))
        early, noon, late = result['rows']
        self.assertEqual(early['samples']['breton'], 'missing')
        self.assertEqual(early['franco_east_m'], 20)
        self.assertEqual(noon['breton_east_m'], 0)
        self.assertEqual(late['samples']['centre'], 'outside_recording')
        self.assertTrue(all(v is None for v in result['all_clocks'].values()))
        self.assertIn('unknown', source.report(result))

    def test_interpolation_uses_fighting_centres_only(self):
        first = snap(EARLY - 30, breton=70)
        second = snap(EARLY + 30, breton=90)
        row = compare(first, second)['rows'][0]
        self.assertEqual(row['samples']['breton'], 'interpolated')
        self.assertEqual(row['sample_times_s'], [EARLY - 30, EARLY + 30])
        self.assertEqual(row['breton_east_m'], -20)
        second['cmds']['breton']['cmd_formed'] = False
        row = compare(first, second)['rows'][0]
        self.assertIsNone(row['breton_east_m'])
        second['t'] = EARLY
        row = compare(first, second)['rows'][0]
        self.assertEqual(row['samples']['breton'], 'fugitives')
        self.assertIsNone(row['william_of_poitiers'])


if __name__ == '__main__':
    unittest.main()
