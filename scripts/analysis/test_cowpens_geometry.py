"""Check recorded formation footprints on plain backgrounds without encoding video."""
import io
import json
import math
import unittest
from unittest.mock import patch

try:
    import numpy as np
    from PIL import Image
    if __package__:
        from . import cowpens_replay as replay
        from . import cowpens_route as route
    else:
        import cowpens_replay as replay
        import cowpens_route as route
except ModuleNotFoundError as exc:
    if exc.name not in ('PIL', 'numpy'):
        raise
    replay = None


def unit(i, x=48, y=48, f=0, w=40, d=2, **changes):
    e = dict(i=i, c='howard', s='us', st='Steady', m=40, fm='awi_line',
             x=x, y=y, f=f, w=w, d=d, cl=[[x, y, f, w, d]])
    e.update(changes)
    return e


def ink(*elements, scale=1, west=0, north=0, size=(96, 96)):
    im = Image.new('RGB', size, 'black')
    replay.draw_units(im, iter(elements), scale, west, north, palette=lambda e: '#ffffff')
    return np.asarray(im)[:, :, 0]


@unittest.skipIf(replay is None, 'Cowpens replay requires Pillow and NumPy')
class CowpensGeometry(unittest.TestCase):
    def test_attack_frame_keeps_the_gap_between_companies_13_and_27(self):
        # At 07:28:30 the projected gap is about 6 px. The old symbols overlapped.
        a = unit(13, 1066.6, 742.2, -110.5, 40.9, 2)
        b = unit(27, 1056.1, 746.2, 69.5, 49, 2, c='71st', s='br')
        view = dict(scale=0.66, west=535, north=604, size=(726, 518))
        masks = []
        for e in (a, b):
            pixels = ink(e, **view)
            masks.append(pixels > 64)
            expected = e['w'] * e['d'] * view['scale'] ** 2
            self.assertAlmostEqual(pixels.sum() / 255, expected, delta=0.35 * expected)
        self.assertFalse((masks[0] & masks[1]).any())
        self.assertLess(ink(a, b, **view)[91:94, 346:349].max(), 64)

    def test_nearby_friends_stay_separate_and_true_intersections_remain(self):
        a, b = unit(8, y=40, f=180), unit(9, y=46)
        masks = [ink(e, scale=0.8) > 64 for e in (a, b)]
        self.assertTrue(all(m.any() for m in masks))
        self.assertFalse((masks[0] & masks[1]).any())
        self.assertLess(ink(a, b, scale=0.8)[34, 28:48].max(), 64)
        pair = [unit(1, d=6), unit(2, f=90, d=6)]
        cross = [ink(e) > 128 for e in pair]
        self.assertGreater((cross[0] & cross[1]).sum(), 20)
        self.assertGreater(ink(*pair)[48, 48], 128)

    def test_two_cells_leave_the_middle_of_the_parent_empty(self):
        e = unit(9, w=70, d=12, cl=[[20, 48, 0, 12, 4], [76, 48, 0, 2, 4]])
        pixels = ink(e)
        self.assertGreater(pixels[48, 20], 128)
        self.assertGreater(pixels[48, 76], 128)
        self.assertLess(pixels[:, 30:66].max(), 64)
        self.assertLess(pixels[:, 79:].max(), 64)

    def test_rotated_cells_have_no_external_facing_or_flight_markers(self):
        for f, state in [(45, 'Steady'), (180, 'Steady'), (-180, 'Routing')]:
            with self.subTest(f=f, state=state):
                e = unit(10, st=state, cl=[[44, 36, f, 30, 2]])
                pixels = ink(e, scale=2, west=20, north=12)
                # Project pixel centres back onto the cell axes. Allow one edge pixel.
                y, x = np.nonzero(pixels > 32)
                x, y = x + 0.5 - 48, y + 0.5 - 48
                c, s = math.cos(math.radians(f)), math.sin(math.radians(f))
                u, v = abs(x*c + y*s), abs(x*s - y*c)
                self.assertGreater(len(u), 0)
                self.assertGreater(u.max(), 28)
                self.assertLessEqual(u.max(), 31.5)
                self.assertLessEqual(v.max(), 3.5)

    def test_skirmishers_leave_space_between_recorded_points(self):
        e = unit(1, fm='skirmish', m=2, w=70, d=8, dots=[[28, 44], [68, 52]])
        pixels = ink(e)
        for x, y in e['dots']:
            self.assertGreater(pixels[y-2:y+3, x-2:x+3].max(), 0)
        self.assertLess(pixels[:, 34:62].max(), 32)

    def test_missing_geometry_cannot_fall_back_to_an_envelope(self):
        formed = unit(1)
        del formed['cl']
        for e in [formed, unit(2, cl=[]), unit(3, fm='skirmish')]:
            with self.subTest(i=e['i']), self.assertRaises(ValueError):
                ink(e)

    def test_both_renderers_reject_stale_input_before_opening_the_encoder(self):
        def snap(t, e):
            return json.dumps(dict(type='snap', t=t, els=[e],
                                   cmds={'howard': dict(k='Hold', cmd_pos=[1, 2])})) + '\n'

        formed = unit(27)
        del formed['cl']
        for script, field, e in [(replay, 'cl', formed), (route, 'dots', unit(27, fm='skirmish'))]:
            with self.subTest(field=field):
                t = script.START + 2
                data = snap(script.START, unit(27)) + snap(t, e)
                with patch('sys.argv', ['render', 'old.snap', 'other.snap', 'out.mp4']), \
                        patch('builtins.open', return_value=io.StringIO(data)), \
                        patch.object(replay, 'encode') as encode, self.assertRaises(ValueError) as error:
                    script.main()
                encode.assert_not_called()
                for hint in ('old.snap', replay.clock(t), 'unit 27', field,
                             'BSIM_SNAP_OUTLINE=1', '--snap-loose-dots'):
                    self.assertIn(hint, str(error.exception))

    def test_preflight_only_requires_geometry_for_visible_units(self):
        loose = unit(1, fm='skirmish', dots=[[10, 15]])
        del loose['cl']
        replay.check_geometry('good.snap', 0, [loose, unit(2), unit(3, m=0, cl=[]),
                                               unit(4, st='Gone', cl=[]), unit(5, st='Surrendered', cl=[])])
        for e in [unit(6, cl=[]), unit(7, cl=[[1, 2]]), unit(8, fm='skirmish', dots=[[1, None]])]:
            with self.subTest(i=e['i']), self.assertRaises(ValueError):
                replay.check_geometry('bad.snap', 0, [e])


if __name__ == '__main__':
    unittest.main()
