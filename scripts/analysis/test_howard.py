"""Keep script decisions, execution, contact and disposition independent."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

if __package__:
    from . import howard
else:
    import howard


START = 'ORD fire t=600 idx=0 to=brline kind=Attack at_s=600 routed=[]\n'


class Howard(unittest.TestCase):
    def test_distribution_separates_the_two_responses_and_ignores_ai_orders(self):
        text = START + """ORD fire t=2000 idx=5 to=washington kind=Attack at_s=1500
ORD dist t=2000 cmd=washington kind=Attack tgt=Some(Named("drag_r"))
ORD fire t=2500 idx=6 to=howard kind=Withdraw at_s=2100
ORD dist t=2500 cmd=howard kind=Withdraw tgt=Some(Pos([1150.0, 740.0]))
ORD fire t=2580 idx=9 to=washington kind=Attack at_s=2580
ORD fire t=2740 idx=7 to=howard kind=Attack at_s=2280
ORD dist t=2740 cmd=howard kind=Attack tgt=Some(Named("brline"))
ORD dist t=3006 cmd=washington kind=Attack tgt=Some(Named("brline"))
ORD dist t=4500 cmd=howard kind=Withdraw tgt=Some(Pos([1234.0, -2100.0]))
"""
        self.assertEqual(howard.orders(text),
                         dict(intercept=2000, against_line=3006, withdraw=2500, counterattack=2740))
        self.assertIsNone(howard.orders(START + 'ORD dist t=4500 cmd=howard kind=Attack '
                                        'tgt=Some(Named("brline"))')['counterattack'])

    def test_first_reverse_is_specific_to_the_17th_and_survives_a_rally(self):
        log = """07:18 [rout] Militia bn 2 routs!
07:20 [broke_before_contact] 17th Light Dragoons breaks before Mounted militia (McCall)'s charge
07:35 [rally] 17th Light Dragoons rallies
07:40 [cav_gives_way] 17th Light Dragoons gives way to 3rd Continental Light Dragoons
08:15 [end] Battle ends.
"""
        event = howard.first_reverse(log)
        self.assertEqual((event['minute'], event['kind']), ('07:20', 'broke_before_contact'))
        self.assertIn('McCall', event['description'])
        self.assertIsNone(howard.first_reverse('08:15 [end] Battle ends.'))
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            howard.first_reverse(log.split('08:15')[0])

    def test_hold_can_pass_the_position_check_without_a_counterattack_or_contact(self):
        checks = [dict(id='dp_howard_charges', **{'pass': 1.0})]
        checks.extend(dict(id=k, event_times_s=[None]) for k in howard.CONTACTS)
        battle = dict(runs=1, run_scores=[dict(seed=8)], checkpoints=checks)
        with TemporaryDirectory() as temp:
            path = Path(temp) / '8.json'
            path.with_suffix('.log').write_text('08:15 [end] Battle ends.\n[B] PASS dp_howard_charges value=0')
            path.with_suffix('.ord').write_text(START + 'INV s8 scenario')
            row = howard.trace(path, battle)
            self.assertTrue(row['position_pass'])
            self.assertIsNone(row['counterattack'])
            self.assertIsNone(row['k_71st_right'])
            path.with_suffix('.ord').write_text(START + 'INV s9 scenario')
            with self.assertRaisesRegex(ValueError, 'seed'):
                howard.trace(path, battle)

    def test_absent_contact_is_excluded_from_the_median(self):
        self.assertEqual(howard.times([None, 0, 8]), dict(n=2, median_s=4))
        self.assertEqual(howard.times([None]), dict(n=0, median_s=None))
        with self.assertRaisesRegex(ValueError, 'BSIM_ORDLOG'):
            howard.orders('')


if __name__ == '__main__':
    unittest.main()
