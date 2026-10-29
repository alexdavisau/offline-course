+++
key = "what-neovim-does"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)(no\b|nope\b|not\s+(new\s+)?enough\b|too\s+old\b).*'
match = "regex"
hint = "compare the parts one at a time, as whole numbers: the second parts are 9 and 10."
+++
# Which Neovim you need

## Concept

This module practises in **Neovim**, a text editor that runs in a terminal. In the app on your computer, the Neovim panel runs the Neovim installed there, so this chapter installs it.

Programs come in **versions**, numbered like `0.10.4`. Each part between the dots is a whole number. Compare the first parts; only if they're equal, compare the second parts, and so on.

So `0.10` is later than `0.9`: the second parts are 10 and 9, and 10 is bigger. A version isn't a decimal number.

This module needs Neovim **0.10 or later**.

## Example

Ana's computer has Neovim `0.11.3`. The first parts are both 0. The second parts are 11 and 10, and 11 is bigger, so her Neovim is later than 0.10. Is it new enough? **Yes**.

## Try it

Ben's computer has Neovim `0.9.5`. Is it new enough for this module?

Type yes or no in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Don't read the version as a decimal. Compare 9 with 10 as whole numbers.

## Check

The answer must be no (any capitals, with or without a reason after it, such as "no, too old"): the second part of 0.9.5, 9, is smaller than 10. "Yes" is the decimal mistake, reading 0.9 as more than 0.10.
