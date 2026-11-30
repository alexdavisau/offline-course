import unittest


def split_bill(total, people, tip_percent=0):
    """Split a bill of `total` cents, plus a tip of `tip_percent` percent (rounded down to the
    cent), between `people` people.

    Gives back a list of what each pays, in cents, adding up to exactly the bill plus the tip.
    When the cents don't divide evenly, the first people pay one cent more:
    split_bill(1000, 3) is [334, 333, 333]. Fewer than 1 person raises ValueError.
    """
    if people < 1:
        raise ValueError("people must be 1 or more")
    to_pay = total + total * tip_percent // 100
    share = to_pay // people
    extra = to_pay % people
    shares = []
    for person in range(people):
        if person < extra:
            shares.append(share + 1)
        else:
            shares.append(share)
    return shares


# Write your test class below, then run it under the main guard.
