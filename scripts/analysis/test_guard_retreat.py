"""Tick-level Leuctra turn, command continuity and destination probes."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

if __package__:
    from . import guard_retreat as audit
else:
    import guard_retreat as audit


def body(i, command, **fields):
    element = dict(i=i, c=command, m=100, x=1500, y=1600, w=40, d=8,
                   C=0.97, f=0, a='Moving', md='Move', k=[], st='Steady')
    element.update(fields)
    return element


def frame(t, heading=0, contact=False, king=(1500, 1600)):
    elements = [body(3, 'theban_column'), body(5, 'spartiates'),
                body(12, 'lac_right', f=heading), body(14, 'sacred_band')]
    if contact:
        elements[3]['k'] = [[12, 0]]
    commands = dict(spartan_army=dict(leader_pos=king), spartiates=dict(leader_pos=None),
                    lac_right=dict(k='Move' if t else 'Hold'))
    return dict(type='snap', t=t, els=elements, cmds=commands)


def event(t, kind, name, cmd=7):
    return dict(type='event', t=t, kind=kind, cmd=cmd, text=name)


class GuardRetreat(unittest.TestCase):
    def test_reversal_vs_turn_and_stop_at_standing_band_contact(self):
        rows = [frame(0, -0.1), frame(2, 179.9), frame(4, 7.8), frame(6, 10),
                frame(8, 10, True), frame(10, -170), frame(12, 10)]
        rows[2]['els'][2]['x'] += 0.8
        result = audit.measure(rows, {})
        self.assertEqual(result['reversals'], 1)
        self.assertEqual(result['first_reversal'],
                         dict(t=2, headings=[-0.1, 179.9, 7.8], net_m=0.8))
        self.assertEqual((result['turn_s'], result['band'], result['band_cohesion']), (2, 8, 0.97))

    def test_bearing_wrap_and_contact_with_fugitives(self):
        rows = [frame(0, 179), frame(2, -179, True), frame(4, -168), frame(6, -168, True)]
        rows[1]['els'][3]['st'] = 'Routing'
        result = audit.measure(rows, {})
        self.assertEqual((result['turn_s'], result['reversals'], result['band']), (4, 0, 6))

    def test_chief_co_location_with_rotated_guard_ends_at_flight(self):
        rows = [frame(0), frame(2, king=(1500, 1610)), frame(4, king=(1510, 1600)),
                frame(6), frame(8)]
        for row in rows:
            row['els'][0]['k'] = [[5, 0]]
            row['els'][1]['f'] = 90
        result = audit.measure(rows, dict(guard=6))
        self.assertEqual((result['guard_contact_s'], result['chief_in_guard_s']), (4, 2))

    def test_missing_position_wound_and_rumour_do_not_vacate_a_post(self):
        rows = [frame(0), event(2, 'leader_wounded', 'King Cleombrotus is wounded', 5),
                event(2, 'chief_rumour', 'King Cleombrotus is believed dead', 5), frame(2, king=None),
                event(4, 'leader_killed', 'Deinon the polemarch is killed!'), frame(4),
                event(6, 'leader_succeeds', 'Different officer', 8), frame(6),
                event(8, 'leader_succeeds', 'Senior officer takes command'), frame(8)]
        result = audit.measure(rows, {})
        self.assertNotIn('chief_vacant', result)
        self.assertEqual((result['guard_vacant'], result['guard_restored']), (4, 8))

    def test_horse_fallback_and_ordered_crossing_are_separate_from_refuge(self):
        rows = [frame(t) for t in range(0, 10, 2)]
        for row in rows:
            row['els'].append(body(21, 'spartan_cav', y=2400, st='Routing', a='Fleeing'))
            row['els'][1].update(y=2400, md='Withdraw')
            row['cmds']['spartiates'].update(k='Withdraw', tg='1500,4800')
        rows[0]['els'][-1]['a'] = 'Moving'  # controlled repulse
        rows[2]['els'][-1]['st'] = 'Rallying'
        rows[2]['els'][1]['st'] = 'Broken'
        rows[4]['cmds']['spartiates']['tg'] = '1500,2400'
        result = audit.measure(rows, dict(guard=2))
        self.assertEqual((result['horse_fleeing'], result['horse_formed']), (2, 4))
        self.assertEqual((result['right_to_off_map'], result['right_to_camp']), (6, 8))

    def test_reject_gaps_or_missing_deployment(self):
        for rows in ([], [frame(2)], [frame(0), frame(4)], [frame(0), frame(0)]):
            with self.subTest(rows=len(rows)), self.assertRaises(ValueError):
                audit.measure(rows, {})

    def test_partial_replay_cannot_claim_retention(self):
        rows = [frame(0), frame(2), dict(type='end', t=2)]
        with TemporaryDirectory() as directory:
            path = Path(directory) / 'clip.snap'
            path.write_text('\n'.join(map(json.dumps, rows)))
            result = audit.audit(path)
        self.assertTrue(result['partial'])
        self.assertEqual(result['retention'], 'partial')


if __name__ == '__main__':
    unittest.main()
