+++
key = "what-python-does"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)(no\b|nope\b|not\s+(new\s+)?enough\b|too\s+old\b).*'
match = "regex"
hint = "compare the parts one at a time, as whole numbers: the second parts are 9 and 10."
+++
# What Python is, and which one you need

## Concept

**Python** is a language for writing programs. It's also the name of the program that runs them: install Python, and it carries out the code you write. In the app on your computer, **Run** uses the Python installed there, so this chapter installs it. (On a training website, **Run** uses the site's own Python instead.)

Programs come in **versions**, numbered like `3.12.4`. Each part between the dots is a whole number. Compare the first parts; only if they're equal, compare the second parts, and so on.

So `3.10` is later than `3.9`: the second parts are 10 and 9, and 10 is bigger. A version isn't a decimal number.

This course needs Python **3.10 or later**.

## Example

Ana's computer has Python `3.12.4`. The first parts are both 3. The second parts are 12 and 10, and 12 is bigger, so her Python is later than 3.10. Is it new enough? **Yes**.

## Try it

Ben's computer has Python `3.9.6`. Is it new enough for this course?

Type yes or no in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Don't read the version as a decimal. Compare 9 with 10 as whole numbers.

## Check

The answer must be no (any capitals, with or without a reason after it, such as "no, too old"): the second part of 3.9.6, 9, is smaller than 10. "Yes" is the decimal mistake, reading 3.9 as more than 3.10.
