import unittest


def tip(cents, percent):
    """The tip on a bill of `cents`, at `percent` percent, in whole cents, rounded down."""
    return cents * percent // 100


# Write your test class below, then run it under the main guard.
class TipTests(unittest.TestCase):
    def test_exact(self):
        self.assertEqual(tip(5000, 10), 500)

    def test_rounds_down(self):
        self.assertEqual(tip(999, 15), 149)

    def test_no_tip(self):
        self.assertEqual(tip(4200, 0), 0)


if __name__ == "__main__":
    unittest.main()
