"""Unscored leader, withdrawal and contact observations from Leuctra snapshots."""
import json
import unittest

if __package__:
    from . import leuctra_audit as audit
else:
    import leuctra_audit as audit


def sample(t, contact=False, y=1600, state='Steady', target=None):
    # Non-contiguous IDs and a one-sided contact list exercise replay lookup.
    els = [dict(i=3, c='theban_column', x=1600, y=y-30, k=[], m=3500, st='Steady'),
           dict(i=9, c='spartiates', x=1600, y=y, k=[[3, 0]] if contact else [], m=670, st=state)]
    cmds = {'spartan_allies': dict(k='Withdraw', tg=target)} if target else {}
    return dict(type='snap', t=t, cmds=cmds, els=els)


def event(t, kind, text='', **fields):
    return dict(type='event', t=t, kind=kind, text=text, **fields)


def result(*rows):
    return audit.audit(map(json.dumps, rows))


class LeuctraAudit(unittest.TestCase):
    def test_flight_before_losses_cannot_be_repaired_by_a_later_death(self):
        s = result(sample(0), event(20, 'chief_rumour', 'King Cleombrotus is believed dead'),
                   event(23, 'broke_before_contact', el=9),
                   event(25, 'leader_killed', 'Deinon the polemarch is killed!'),
                   event(29, 'leader_killed', 'Pelopidas is killed!'), sample(30),
                   dict(type='end', t=30, winner='spartan'))
        notes = list(audit.flags(s))
        self.assertIn('guard fled before any recorded king casualty', notes)
        self.assertIn('no Deinon death by guard flight', notes)
        self.assertIn('Pelopidas killed', notes)
        self.assertEqual(s['guard'], 23)

    def test_wound_then_death_and_no_false_king_death_from_a_successor(self):
        s = result(sample(0), event(2, 'leader_wounded', 'King Cleombrotus is wounded'),
                   event(3, 'leader_wounded', 'Deinon the polemarch is wounded'),
                   event(5, 'leader_killed', 'Deinon the polemarch is killed!'),
                   event(7, 'leader_killed', 'Successor is killed!'), sample(10, state='Routing'),
                   dict(type='end', t=10, winner='boeotian', sides=[dict(id='spartan', killed=43, lost=600)]))
        self.assertEqual(list(audit.flags(s)), [])
        self.assertNotIn(('king', 'killed'), s)
        self.assertEqual(s['dead'], 43)
        self.assertIn('W 13:00:03, K 13:00:05', audit.report([('run', s)]))

    def test_camp_control_contact_and_fleeing_are_distinct(self):
        s = result(sample(0), sample(100, contact=True, y=2400, target='1150,2400'),
                   event(200, 'zone', 'Thebans take spartan_camp', side=audit.BOEOTIAN),
                   sample(5400, contact=True, target='1118,4804'),
                   sample(5500, y=2400, state='Broken'))
        self.assertEqual((s['last_camp'], s['last_field'], s['taken']), (100, 5400, 200))
        self.assertEqual(s['spartan_army'], 'fleeing')
        self.assertEqual(s['spartan_allies'], 'absent')
        self.assertEqual(s['diverted'], 5400)
        self.assertIn('Boeotians took camp', list(audit.flags(s)))

    def test_order_and_cohesion_at_first_sampled_contact(self):
        wheel = sample(50)
        wheel['cmds']['lac_right'] = dict(k='Attack', tg='theban_column')
        hit = sample(90)
        hit['els'].extend([dict(i=6, c='sacred_band', k=[[7, 0]]),
                           dict(i=7, c='lac_right', k=[], x=1700, y=1600, st='Steady', m=800, C=.99)])
        s = result(sample(0), wheel, hit)
        self.assertEqual(s['cohesion'], .99)
        self.assertIn('wheel ordered before observed Band contact', list(audit.flags(s)))
        self.assertNotIn('column', s)

    def test_partial_trace_and_tied_contact_give_no_order_or_survival_claim(self):
        both = sample(30, contact=True, state='Routing')
        both['els'].extend([dict(i=7, c='boeotian_cav', k=[[5, 0]]),
                            dict(i=5, c='spartan_cav', k=[])])
        s = result(both)
        self.assertEqual(list(audit.flags(s)), ['partial recording', 'horse and column order unresolved'])
        summary = audit.report([('first', s), ('second', result(sample(0)))])
        for label in ('first', 'second'):
            self.assertEqual(summary.count(f'| {label} |'), 3)
        self.assertNotIn('survived', summary)

    def test_reject_empty_wrong_and_reversed_recordings(self):
        for rows in ([], [dict(type='snap', t=0, els=[], cmds={})], [sample(50), sample(10)]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                result(*rows)


if __name__ == '__main__':
    unittest.main()
