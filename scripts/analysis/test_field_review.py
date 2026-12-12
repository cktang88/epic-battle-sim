"""Run the field review selector on tiny synthetic recordings."""
import json
import math
import unittest

if __package__:
    from . import field_review as review
else:
    import field_review as review


SCENE = dict(start='09:00', duration_h=4/60, name='Example, 0800',
             sides=[dict(id='a', name='One'), dict(id='b', name='Two')], map=dict(features=[]))


def unit(i=1, x=100, **kwargs):
    row = dict(i=i, x=x, y=100, f=0, w=20, d=8, cl=[[x, 100, 0, 20, 8]], gx=300, gy=100,
               a='Moving', md='Move', sh=False, st='Steady', c='column', n=f'Unit {i}',
               m=50, s='a', k=[], fm='hoplite_phalanx')
    row.update(kwargs)
    return row


def recording():
    rows = []
    for n in range(9):
        elements = [
            unit(1, cl=[[100, 98, 0, 20, 4], [100, 102 - int(n == 4), 0, 20, 4]]),
            unit(2, f=-179 if n % 2 else 179),
            unit(3, f=180 if n % 2 else 0, a='Idle'),
            unit(4, x=110+n*5, k=[[5, 0]] if n == 8 else []),
            unit(5, x=200, s='b', a='Idle'),
        ]
        rows.append(dict(type='snap', t=30*n, clock=f'09:{n//2:02}', els=elements))
    rows.append(dict(type='end', t=240, winner='a'))
    return rows


def select(rows):
    return review.select(map(json.dumps, rows), SCENE, 'a')


class FieldReview(unittest.TestCase):
    def test_real_frames_contact_and_short_way_across_the_angle_seam(self):
        rows = recording()
        rows.insert(2, dict(type='event', t=35))
        overlap, turns, pause, approach = select(rows)['clips']
        self.assertEqual((turns['unit'], turns['turns']), (3, 8))
        self.assertEqual(pause['path'], 0)
        self.assertEqual(approach['net'], 40)
        self.assertEqual(approach['frames'][-1]['contact'], [5])
        self.assertEqual([f['t'] for f in overlap['frames']], list(range(0, 241, 30)))
        frame = overlap['frames'][overlap['at']]
        self.assertEqual(frame['cells'][1], [1000, 1010, 0, 200, 40])
        self.assertEqual((frame['depth'], frame['share'], len(frame['patches'])), (1, 25, 1))
        self.assertEqual(review.turn(dict(f=179), dict(f=-179)), 2)

    def test_oblique_and_nonparallel_sat(self):
        a, b = [0, 0, 45, 8, 6], [4, -4, 45, 8, 6]
        self.assertAlmostEqual(review.penetration([a, b]), 6 - math.sqrt(32))
        self.assertAlmostEqual(review.penetration([a, [0, 0, -45, 8, 6]]), 7)

    def test_changed_goals_and_mid_episode_flight_exclude_candidates(self):
        rows = recording()
        for e in rows[1]['els'][:2]:
            e['gx'] += 1
        rows[5]['els'][2]['st'] = 'Routing'
        self.assertEqual([c['kind'] for c in select(rows)['clips']], ['Overlap', 'Approach'])

    def test_quiet_battle_remains_in_a_mixed_review_with_no_invented_clip(self):
        rows = recording()
        for row in rows[:-1]:
            row['els'] = [unit(a='Idle')]
        quiet = select(rows)
        self.assertEqual((quiet['samples'], quiet['winner'], quiet['clips']), (9, 'a', []))
        page = review.page([quiet, select(recording())], 'sample')
        payload = json.loads(page.split('type="application/json">')[1].split('</script>')[0])
        self.assertEqual([len(b['clips']) for b in payload['battles']], [0, 4])
        self.assertIn('No four-minute window met the selection rules', page)
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            select(rows[:-1])

    def test_reject_gaps_missing_geometry_duplicate_ids_and_inconsistent_end(self):
        for change in (lambda r: r.pop(3), lambda r: r[3]['els'][0].pop('cl'),
                       lambda r: r[3]['els'].append(unit()), lambda r: r.pop(),
                       lambda r: r[-1].update(winner='b'), lambda r: r[3].update(clock='12:30')):
            rows = recording()
            change(rows)
            with self.assertRaises(ValueError):
                select(rows)

    def test_embedded_names_are_data(self):
        name = '</script><b>name</b>'
        label = 'a & "b" </ScRiPt><b>label</b>'
        page = review.page([dict(name=name)], label)
        self.assertNotIn(name, page)
        self.assertNotIn(label, page)
        payload = page.split('type="application/json">')[1].split('</script>')[0]
        self.assertEqual(json.loads(payload)['battles'][0]['name'], name)
        self.assertEqual(json.loads(payload)['label'], label)
