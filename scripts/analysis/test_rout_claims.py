"""A change of observation must not change a window, threshold or published verdict."""
import unittest

if __package__:
    from . import rout_claims as audit
else:
    import rout_claims as audit


def campaign():
    samples = [dict(t=t, clock=str(t), legacy=legacy, flight=flight, formations=formations)
               for t, legacy, flight, formations in [
                   (0, 0, 0, 0), (60, 0.51, 0, 0), (120, 0.53, 0.49, 0.5), (180, 1, 0.95, 1)]]
    check = dict(id='breton_rout', event_s=60, from_s=60, to_s=120,
                 test=dict(kind='routs', command='bre_inf', frac=0.5, never=False,
                           **{'from': '10:00', 'to': '10:01'}))
    check['pass'] = True
    return dict(scenario='scenarios/hastings.json', scoring_version='historical-v3.7',
                diagnostic='active-flight-v1', seed=2, commands=dict(bre_inf=samples),
                checks=[check], summary=dict(t=180))


class RoutClaims(unittest.TestCase):
    def test_inventory_covers_all_authored_routs(self):
        claims = audit.inventory()
        self.assertEqual(len(claims), 50)
        self.assertEqual(claims['hastings', 'breton_rout']['intent'], 'flight')
        self.assertEqual(claims['pharsalus', 'cae_cav_gives_ground']['intent'], 'withdrawal')
        self.assertEqual(claims['cowpens', 'drag_r_routed']['intent'], 'repulse')

    def test_first_crossing_and_both_inclusive_bounds(self):
        row, = audit.compare(campaign(), audit.inventory())
        self.assertTrue(row['legacy']['passed'])
        self.assertEqual(row['at_legacy']['flight'], 0)
        self.assertTrue(row['formations']['passed'])
        self.assertEqual(row['formations']['t'], 120)
        self.assertFalse(row['flight']['passed'])
        self.assertEqual(row['flight']['peak'], 0.49)
        self.assertEqual(row['flight']['t'], 180)

    def test_never_preserves_the_published_first_crossing_rule(self):
        run = campaign()
        cp = run['checks'][0]
        cp['test']['never'] = True
        cp['pass'] = False
        row, = audit.compare(run, audit.inventory())
        self.assertFalse(row['legacy']['passed'])
        self.assertFalse(row['formations']['passed'])
        self.assertTrue(row['flight']['passed'])
        # An earlier crossing stays earlier even if still over threshold.
        cp['from_s'] = 120
        cp['pass'] = True
        row, = audit.compare(run, audit.inventory())
        self.assertTrue(row['legacy']['passed'])

    def test_absent_command_does_not_prove_a_hold(self):
        run = campaign()
        cp = run['checks'][0]
        cp['test']['never'] = True
        for sample in run['commands']['bre_inf']:
            sample['flight'] = None
        result = audit.crossing(run['commands']['bre_inf'], cp, 'flight')
        self.assertIsNone(result['passed'])
        self.assertIsNone(result['peak'])

    def test_rejects_cropped_history_and_wrong_recorded_judge(self):
        run = campaign()
        run['commands']['bre_inf'].pop()
        with self.assertRaisesRegex(ValueError, 'complete ordered history'):
            list(audit.compare(run, audit.inventory()))
        run = campaign()
        run['checks'][0]['event_s'] = 120
        with self.assertRaisesRegex(ValueError, 'recorded judge'):
            list(audit.compare(run, audit.inventory()))


if __name__ == '__main__':
    unittest.main()
