"""Paired, synthetic comparisons with known changes in rank."""
from copy import deepcopy
import unittest

if __package__:
    from .witness_sensitivity import witness_sensitivity
else:
    from witness_sensitivity import witness_sensitivity


def check(cid, reference=None, at='08:30', grade='B', relation=None):
    if reference:
        relation = dict(kind='near', reference=reference, within_m=100)
    return dict(id=cid, aspect='disposition', grade=grade, weight={'A': 3, 'B': 2, 'C': 1}[grade],
                closeness=0.5, test=dict(kind='disposition', command=cid, at=at, relation=relation))


def pair(checks, gains, budget=100, other_delta=0):
    evidence = sum(c['weight'] for c in checks)
    for cp in checks:
        cp['weight_points'] = budget * cp['weight'] / evidence
    base = dict(checkpoints=checks, fidelity=50)
    variant = deepcopy(base)
    variant['checkpoints'].reverse()  # CLI orders checks by loss.
    for cp in variant['checkpoints']:
        gain = gains.get(cp['id'], 0)
        cp['closeness'] += gain
        variant['fidelity'] += gain * cp['weight_points']
    variant['fidelity'] += other_delta
    return variant, base


class WitnessSensitivity(unittest.TestCase):
    def test_shared_references_compare_uncapped_components_even_when_outcomes_reverse_rank(self):
        checks = [check('a', 'line'), check('b', 'line'), check('other')]
        variant, base = pair(checks, {'a': 0.2, 'b': 0.2}, budget=60, other_delta=-2)
        for battle, limited in ((base, 25), (variant, 10)):
            battle.update(weighted_fidelity=battle['fidelity'], fidelity=limited, outcome_checks=['loss'])
        # The paired checks gain eight weighted points. Grouping cuts that
        # gain to six, with the two-point loss in other aspects unchanged.
        self.assertEqual(variant['weighted_fidelity'] - base['weighted_fidelity'], 6)
        self.assertAlmostEqual(witness_sensitivity(variant, base)[0][3], 4)
        self.assertAlmostEqual(witness_sensitivity(base, variant)[0][3], -4)

        del variant['weighted_fidelity']
        with self.assertRaisesRegex(ValueError, 'weighted_fidelity'):
            witness_sensitivity(variant, base)

    def test_zama_four_wings_can_reverse_a_small_gain(self):
        wings = tuple('zd0830_rom_' + name for name in ('prin_e', 'prin_w', 'tri_e', 'tri_w'))
        checks = [check(name, 'rom_hast') for name in wings]
        checks += [check('zd0730_car_vets')] + [check(str(i)) for i in range(7)]
        budget = 100 * 3 / (15 + 1/3)
        variant, base = pair(checks, dict.fromkeys(wings, 0.1) | {'zd0730_car_vets': -0.25}, budget)
        saved = deepcopy((variant, base))
        self.assertAlmostEqual(variant['fidelity'] - base['fidelity'], 0.2445652174)
        (at, ref, ids, delta), = witness_sensitivity(variant, base)
        self.assertEqual((at, ref, ids), ('08:30', 'rom_hast', wings))
        self.assertAlmostEqual(delta, -0.3260869565)
        self.assertAlmostEqual(witness_sensitivity(base, variant)[0][3], -delta)
        self.assertEqual((variant, base), saved)

    def test_mixed_grades_preserve_other_aspects_and_budget(self):
        checks = [check('a', 'line', grade='A'),
                  check('c', at='08:30:00', grade='C', relation=dict(kind='offset', reference='line')),
                  check('elsewhere', 'line', at='08:31')]
        variant, base = pair(checks, {'a': 0.5, 'c': -0.5, 'elsewhere': 0.1}, budget=60, other_delta=4)
        # One mean-weight B at +0.25, one B at +0.10. Other aspects gained 4 points.
        for battle in (variant, base):
            battle['aspects'] = [dict(aspect='disposition', weight=3), dict(aspect='contact', weight=2)]
            for cp in battle['checkpoints']:
                del cp['weight_points']
        row, = witness_sensitivity(variant, base)
        self.assertEqual(row[:3], ('08:30', 'line', ('a', 'c')))
        self.assertAlmostEqual(row[3], 14.5)

    def test_between_participates_in_two_independent_trials(self):
        checks = [check('a', 'west'), check('b', 'east'),
                  check('mid', relation=dict(kind='between', a='west', b='east', axis='x'))]
        variant, base = pair(checks, {'a': 0.5, 'b': -0.5})
        east, west = witness_sensitivity(variant, base)
        self.assertEqual(east[:3], ('08:30', 'east', ('b', 'mid')))
        self.assertEqual(west[:3], ('08:30', 'west', ('a', 'mid')))
        self.assertAlmostEqual(east[3], 12.5)
        self.assertAlmostEqual(west[3], -12.5)

    def test_ignores_setup_positions_sectors_different_clocks_and_legacy(self):
        checks = [check('a', 'line'), check('b', 'line', at='09:00'),
                  dict(check('start', 'line'), aspect='setup'),
                  dict(check('lead', 'line'), aspect='position'),
                  check('x', relation=dict(kind='sector', x=[0, 80])),
                  check('y', relation=dict(kind='sector', x=[0, 80])),
                  dict(id='old', aspect='disposition')]
        battle = dict(checkpoints=checks)
        self.assertEqual(witness_sensitivity(battle, battle), [])


if __name__ == '__main__':
    unittest.main()
