# One character short on purpose: the app must refuse it.
TOO_SHORT = "lsk_test_7W6D6kUGDynW6t9pD2rHyH4"


def test_short_key_is_short():
    assert len(TOO_SHORT.split("_")[2]) == 23
