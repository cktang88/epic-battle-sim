import unittest

if __package__:
    from .battle_attribution import attribution
    from .test_battle_changes import fixture
else:
    from battle_attribution import attribution
    from test_battle_changes import fixture


class AttributionTests(unittest.TestCase):
    def test_interaction_can_disappear_under_an_outcome_ceiling(self):
        text = attribution(fixture(), fixture(1), fixture(1), fixture(1))
        self.assertIn('| Uncapped | Engine on original scenario | +25.00 | +25.00 | 2 / 0 / 0 |', text)
        self.assertIn('| Uncapped | Interaction | -25.00 | -25.00 |', text)
        self.assertIn('| Final | Combined change | +0.00 | +0.00 | 0 / 2 / 0 |', text)

    def test_distinguish_engine_and_scenario_labels(self):
        text = attribution(fixture(), fixture(.2), fixture(.6), fixture(1))
        self.assertIn('| Uncapped | Engine on original scenario | +5.00 |', text)
        self.assertIn('| Uncapped | Engine on revised scenario | +10.00 |', text)
        self.assertIn('| Uncapped | Scenario on original engine | +15.00 |', text)
        self.assertIn('| Uncapped | Scenario on revised engine | +20.00 |', text)
        self.assertIn('| Uncapped | Interaction | +5.00 |', text)
        self.assertIn('| Final | Interaction | +0.00 |', text)

    def test_one_unpaired_cell_invalidates_the_comparison(self):
        with self.assertRaisesRegex(ValueError, 'matching seeds'):
            attribution(fixture(), fixture(), fixture(offset=1), fixture())
