import unittest


def tip(cents, percent):
    """The tip on a bill of `cents`, at `percent` percent, in whole cents, rounded down."""
    return cents * percent // 100


# Write your test class below, then run it under the main guard.
