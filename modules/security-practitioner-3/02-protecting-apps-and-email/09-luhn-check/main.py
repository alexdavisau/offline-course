import re

# A DLP rule for Larkspur's call-centre notes: card numbers are written
# as 16 digits, often in groups of four with spaces.


def looks_like_card(text):
    # Your code: True when the text, with its spaces removed, is exactly
    # 16 digits from 0 to 9 that pass the Luhn check; False otherwise.
    return False


# Two published test numbers, not real cards: the first passes Luhn,
# the second has its last digit changed.
print(looks_like_card("4111 1111 1111 1111"))
print(looks_like_card("4111 1111 1111 1112"))
