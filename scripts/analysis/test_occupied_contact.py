"""Tick alignment and missed contacts in the Leuctra cell audit."""
import unittest

if __package__:
    from . import occupied_contact as audit
else:
    import occupied_contact as audit


def frame(t, gap=1, width=0):
    els = []
    for i, cmd in enumerate(('theban_column', 'spartiates', 'lac_left', 'sacred_band', 'lac_right')):
        y = -3 if i else 0
        f = 180 if i else 0
        cells = [[0, -2-gap if i else 0, f, 2, 2]]
        els.append(dict(i=i, c=cmd, n=cmd, x=0, y=y, f=f, d=2, w=2, cl=cells, st='Steady',
                        k=[[1-i, 0]] if i < 2 else [],
                        kw=[[1-i, 0, width]] if width and i < 2 else []))
    return dict(type='snap', t=t, els=els)


class OccupiedContact(unittest.TestCase):
    def test_use_the_nearest_occupied_cells_before_displacement(self):
        first = frame(0, 6)
        first['els'][0]['cl'].append([0, -2, 0, 2, 2])
        result = audit.measure([first, frame(2, width=2), frame(4, 9, width=2)], at=0)
        guard = result['pairs']['guard']
        self.assertEqual((guard['exchanges'], guard['distant_exchanges']), (2, 1))
        self.assertEqual(guard['sample']['cells'], [1, 0])
        self.assertEqual((guard['sample']['box_m'], guard['sample']['gap_m']), (1, 4))
        self.assertTrue(result['partial'])
        self.assertNotIn('unpaused_empty', guard)

    def test_pause_is_decremented_before_the_following_tick(self):
        debug = audit.diagnostics([
            'give t=2 spartiates by theban_column mag 0.1 held 0 cramped 0 want 0.1 got 0.0 share 1',
            'lull\t2\tspartiates\t1\t4\tmore', 'lull\t4\tspartiates\t1\t2\tmore',
            'lull\t6\tspartiates\t1\t0\tmore', 'lull\t8\tspartiates\t1\t0\tmore'])
        rows = [frame(0), frame(2, width=2), frame(4, 2.6), frame(6, 4), frame(8)]
        guard = audit.measure(rows, debug)['pairs']['guard']
        self.assertEqual((guard['pushes'], guard['stationary']), (1, 1))
        self.assertEqual((guard['pauses'], guard['unpaused_empty']), (1, 2))
        self.assertEqual((guard['edge'], guard['over_3m']), (1, 1))
        self.assertEqual(guard['longest_empty_s'], 4)
        self.assertEqual(guard['empty_interval_s'], [4, 8])

    def test_only_mutual_frontal_contact_continues_a_streak(self):
        rows = [frame(t, 8) for t in (0, 2, 4, 6)]
        rows[2]['els'][1]['k'] = [[0, 1]]
        guard = audit.measure(rows)['pairs']['guard']
        self.assertEqual((guard['nominal'], guard['longest_apart_s']), (2, 2))

    def test_reject_sparse_or_missing_cells(self):
        bad = frame(2)
        bad['els'][1].pop('cl')
        for rows in ([], [frame(2)], [frame(0), frame(4)], [frame(0), bad]):
            with self.assertRaises(ValueError):
                audit.measure(rows)


if __name__ == '__main__':
    unittest.main()
