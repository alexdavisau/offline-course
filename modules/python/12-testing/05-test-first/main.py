import unittest


# Write badge(name) here, until the tests below pass. Don't change the tests.


class BadgeTests(unittest.TestCase):
    def test_one_word(self):
        self.assertEqual(badge("sam"), "Sam")

    def test_spaces_dropped(self):
        self.assertEqual(badge("  priya  "), "Priya")

    def test_two_words(self):
        self.assertEqual(badge("lee chen"), "Lee Chen")

    def test_middle_names_dropped(self):
        self.assertEqual(badge("mary jane watson"), "Mary Watson")

    def test_empty(self):
        self.assertEqual(badge(""), "Guest")

    def test_only_spaces(self):
        self.assertEqual(badge("   "), "Guest")


if __name__ == "__main__":
    unittest.main()
