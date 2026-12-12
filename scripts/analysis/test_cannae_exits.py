"""Roman infantry departures and surrenders in synthetic Cannae recordings."""
from contextlib import redirect_stdout
from io import StringIO
import json
import unittest

if __package__:
    from . import cannae_exits as exits
else:
    import cannae_exits as exits


def unit(i, **changes):
    e = dict(i=i, n=f'Legion {i}', s='rom', c='rom_inf_r', m=520,
             st='Steady', md='Withdraw', a='Moving', x=2050, y=20)
    e.update(changes)
    return e


def snap(t, *elements):
    return dict(type='snap', t=t, els=elements)


def event(t, kind, **fields):
    return dict(type='event', t=t, kind=kind, **fields)


def read(*records):
    return exits.audit(map(json.dumps, records))


def output(run):
    buf = StringIO()
    with redirect_stdout(buf):
        exits.report('seed-1.snap', run, True)
    return buf.getvalue()


class CannaeExits(unittest.TestCase):
    def test_earlier_exits_and_interval_containing_break_are_separate(self):
        a, b, c = unit(1, st='Routing'), unit(2), unit(3)
        run = read(snap(0, a, b, c), event(5, 'army_broken', side=1),
                   snap(40, b, c), event(65, 'army_broken', side=0),
                   snap(90, unit(3, m=400)), event(160, 'end'), snap(160))
        self.assertEqual([(u['lo'], u['hi'], u['when']) for u in run['units']],
                         [(0, 40, 'before'), (40, 90, 'overlap'), (90, 160, 'after')])
        # A routing unit with a Withdraw order goes in just the fleeing column.
        self.assertIn('legions 3/1560 3/1440 1/520 2/920 0/0 0/0 0 0 0 3 1/1/1',
                      ' '.join(output(run).split()))
        self.assertIn('(06:30:40, 06:31:30]', output(run))
        self.assertEqual(run['gap'], 70)
        self.assertTrue(run['finished'])

    def test_events_and_terminal_states_count_once_without_using_previous_strength(self):
        a, b, c, d = unit(1), unit(2), unit(3, c='rom_vel'), unit(4, c='rom_cav_l')
        run = read(snap(0, a, b, c, d),
                   event(15, 'surrender', el=1, text='Legion 1 lays down its arms (96 surrendered)'),
                   event(17, 'destroyed', el=2),
                   snap(30, dict(a, st='Surrendered', m=0), dict(c, st='Surrendered', m=0)),
                   snap(60, dict(a, st='Surrendered', m=0), dict(c, st='Surrendered', m=0)))
        self.assertEqual([u['fate'] for u in run['units']], ['surrender', 'gone', 'surrender'])
        self.assertIn('1/96', output(run))
        self.assertIn('1/?', output(run))
        self.assertIn('No command totals', output(run))

    def test_returning_units_count_only_their_last_absence(self):
        a, b, c = unit(1), unit(2), unit(3, a='Pursuing')
        run = read(snap(0, a, b, c), snap(60), snap(120, unit(1, m=100), b),
                   snap(180, b), dict(type='end', t=180))
        self.assertFalse(run['finished'])  # --until also writes an end summary
        self.assertEqual([u['fate'] for u in run['units']], ['exit', 'present', 'unclear'])
        self.assertEqual(run['units'][0]['hi'], 180)
        self.assertEqual(run['units'][0]['when'], 'unknown')

    def test_no_edge_or_multiple_reachable_edges_are_unclear(self):
        run = read(snap(0, unit(1, y=1300), unit(2, x=5), unit(3, x=5995, y=1300)), snap(60))
        self.assertEqual([u['fate'] for u in run['units']], ['unclear', 'unclear', 'exit'])
        self.assertEqual(run['units'][2]['edge'], 'east')

    def test_command_totals_keep_last_sample_and_final_counts_distinct(self):
        a, b, c = unit(1), unit(2, c='rom_inf_c'), unit(3, c='rom_vel')
        totals = dict(id='rom_inf_r', left=100, dispersed=43, present=0, absent=0, off_field=0,
                      killed=150, wounded=127, captured=100, surrendered=80)
        commands = [totals, dict(totals, id='rom_inf_c'), dict(totals, id='rom_vel'),
                    dict(totals, id='rom_army', left=4000)]
        run = read(snap(0, a, b, c), snap(60), dict(type='end', t=60, commands=commands))
        self.assertEqual(exits.end_strength(run, 'legions')['left'], 200)
        self.assertEqual(exits.end_strength(run, 'velites')['left'], 100)
        self.assertIn('2/1040', output(run))
        self.assertIn('off_field=0.0', output(run))
        self.assertIn('captured=200.0 surrendered=160.0', output(run))
        del run['commands']['rom_inf_c']
        self.assertIsNone(exits.end_strength(run, 'legions'))

    def test_reject_missing_deployment_duplicate_ids_and_reversed_time(self):
        a = unit(1)
        for records in [(snap(10, a), snap(15)), (snap(0, a, a), snap(10)),
                        (snap(0, a), snap(30, a), snap(15))]:
            with self.assertRaises(ValueError):
                read(*records)


if __name__ == '__main__':
    unittest.main()
