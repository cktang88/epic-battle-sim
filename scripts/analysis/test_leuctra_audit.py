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


def camp(t, right=100, allies=0, horse=0, foes=0, state='Steady'):
    frame = sample(t, state='Routing')
    for i, (cmd, men) in enumerate((('lac_left', right), ('spartan_allies', allies),
                                    ('spartan_cav', horse), ('boeotian_cav', foes)), 10):
        if men:
            frame['els'].append(dict(i=i, c=cmd, m=men, x=1200, y=2400,
                                     st=state if cmd == 'lac_left' else 'Steady'))
    return frame


def end(t=audit.END, **fields):
    return dict(type='end', t=t, **fields)


def result(*rows):
    return audit.audit(map(json.dumps, rows))


class LeuctraAudit(unittest.TestCase):
    def test_flight_before_losses_cannot_be_repaired_by_a_later_death(self):
        s = result(sample(0), event(20, 'chief_rumour', 'King Cleombrotus is believed dead'),
                   event(23, 'broke_before_contact', el=9),
                   event(25, 'leader_killed', 'Deinon the polemarch is killed!'),
                   event(29, 'leader_killed', 'Pelopidas is killed!'), sample(30),
                   sample(audit.END), end(winner='spartan'))
        notes = list(audit.flags(s))
        self.assertIn('guard fled before any recorded king casualty', notes)
        self.assertIn('no Deinon death by guard flight', notes)
        self.assertIn('Pelopidas killed', notes)
        self.assertEqual(s['guard'], 23)
        self.assertEqual((s['king_order'], s['deinon_order']), ('absent', 'after'))

    def test_wound_then_death_and_no_false_king_death_from_a_successor(self):
        s = result(sample(0), event(2, 'leader_wounded', 'King Cleombrotus is wounded'),
                   event(3, 'leader_wounded', 'Deinon the polemarch is wounded'),
                   event(5, 'leader_killed', 'Deinon the polemarch is killed!'),
                   event(7, 'leader_killed', 'Successor is killed!'), event(9, 'rout', el=9),
                   sample(audit.END, state='Routing'),
                   end(winner='boeotian', sides=[dict(id='spartan', killed=43, lost=600)]))
        self.assertEqual(list(audit.flags(s)), [])
        self.assertEqual((s['king_order'], s['deinon_order']), ('before', 'before'))
        self.assertNotIn(('king', 'killed'), s)
        self.assertEqual(s['dead'], 43)
        self.assertIn('W 13:00:03, K 13:00:05', audit.report([('run', s)]))

    def test_same_tick_and_sample_only_flight_cannot_prove_precedence(self):
        hit = event(10, 'leader_wounded', 'King Cleombrotus is wounded')
        death = event(10, 'leader_killed', 'Deinon the polemarch is killed!')
        s = result(sample(0), hit, event(10, 'rout', el=9), death, sample(audit.END), end())
        self.assertEqual((s['king_order'], s['deinon_order']), ('same tick', 'same tick'))
        self.assertEqual(list(audit.flags(s)), [])
        s = result(sample(0), hit, sample(15, state='Routing'),
                   event(20, 'leader_killed', 'Deinon the polemarch is killed!'), sample(audit.END), end())
        self.assertEqual((s['king_order'], s['deinon_order']), ('unresolved', 'after'))
        s = result(sample(0), hit, sample(12), sample(15, state='Routing'), sample(audit.END), end())
        self.assertEqual(s['king_order'], 'before')

    def test_controlled_repulse_does_not_count_as_guard_flight(self):
        falling_back = sample(12, state='Routing')
        falling_back['els'][1].update(a='Moving', md='Withdraw')
        repulse = event(10, 'repulsed', el=9)
        for rows in ([falling_back], [repulse, sample(12, state='Routing')]):
            s = result(sample(0), *rows, sample(audit.END), end())
            self.assertNotIn('guard', s)
            self.assertEqual(s['retention'], 'no flight')
        s = result(sample(0), repulse, falling_back, event(15, 'rout', el=9),
                   sample(audit.END, state='Routing'), end())
        self.assertEqual(s['guard'], 15)

    def test_king_wounded_after_flight_and_right_holds_only_after_flight(self):
        s = result(sample(0), event(20, 'rout', el=9), camp(20),
                   event(25, 'leader_wounded', 'King Cleombrotus is wounded'),
                   camp(30), camp(audit.CAMP_SAMPLE, right=40, allies=300, horse=80, foes=30),
                   camp(audit.END), end())
        self.assertEqual(s['king_order'], 'after')
        self.assertEqual((s['stand'], s['retention']), (30, 'held'))
        text = audit.report([('run', s)])
        self.assertIn('40 / 300 / 80 / 30', text)
        self.assertIn('13:00:30 | – | held', text)

    def test_allies_horse_fugitives_and_exactly_three_quarters_cannot_hold_for_the_right(self):
        for kwargs in (dict(right=0, horse=1000), dict(right=0, allies=5000),
                       dict(right=300, foes=100), dict(right=0),
                       *(dict(state=state) for state in ('Routing', 'Broken', 'Gone', 'Surrendered'))):
            with self.subTest(kwargs=kwargs):
                s = result(sample(0), event(10, 'rout', el=9), camp(20, **kwargs),
                           camp(audit.END, **kwargs), end())
                self.assertNotIn('stand', s)
                self.assertEqual(s['retention'], 'no stand')

    def test_late_takeover_or_gap_breaks_retention_even_if_the_right_returns(self):
        start = [sample(0), event(10, 'rout', el=9), camp(20, right=301, foes=100)]
        taken = event(30, 'zone', 'Thebans take spartan_camp', side=audit.BOEOTIAN)
        for middle in (taken, camp(30, right=0), camp(30, foes=300)):
            with self.subTest(middle=middle['type']):
                s = result(*start, middle, camp(audit.END), end())
                self.assertEqual((s['stand'], s['lost_stand'], s['retention']), (20, 30, 'lost'))
        s = result(sample(0), event(10, 'rout', el=9), taken, camp(30), camp(audit.END), end())
        self.assertEqual(s['retention'], 'unresolved')
        s = result(sample(0), event(10, 'rout', el=9), camp(audit.END), end())
        self.assertEqual(s['retention'], 'last sample only')
        self.assertNotIn('camp_1430', s)

    def test_cropped_recording_or_missing_end_frame_has_no_sequence_or_retention_claim(self):
        for start, tail in ((sample(5), [camp(audit.END), end()]),
                            (sample(0), [camp(100), end(100)]),
                            (sample(0), [camp(audit.END - 10), end()]),
                            (sample(0), [camp(audit.END)])):
            with self.subTest(start=start['t'], last=tail[0]['t']):
                s = result(start, event(8, 'leader_killed', 'King Cleombrotus is killed!'),
                           event(10, 'rout', el=9), camp(20), *tail)
                self.assertTrue(s['partial'])
                self.assertEqual((s['king_order'], s['retention']), ('partial', 'partial'))
                self.assertIn('Complete runs 0/1', audit.report([('cropped', s)]))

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
        hit['cmds'] = wheel['cmds']
        self.assertIn('wheel and Band contact order unresolved', list(audit.flags(result(sample(0), hit))))

    def test_partial_trace_and_tied_contact_give_no_order_or_survival_claim(self):
        both = sample(30, contact=True, state='Routing')
        both['els'].extend([dict(i=7, c='boeotian_cav', k=[[5, 0]]),
                            dict(i=5, c='spartan_cav', k=[])])
        s = result(both)
        self.assertEqual(list(audit.flags(s)), ['partial recording', 'horse and column order unresolved'])
        summary = audit.report([('first', s), ('second', result(sample(0)))])
        for label in ('first', 'second'):
            self.assertEqual(summary.count(f'| {label} |'), 4)
        self.assertNotIn('survived', summary)

    def test_reject_empty_wrong_and_reversed_recordings(self):
        for rows in ([], [dict(type='snap', t=0, els=[], cmds={})], [sample(50), sample(10)]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                result(*rows)


if __name__ == '__main__':
    unittest.main()
