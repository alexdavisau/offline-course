+++
key = "which-neovim"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)(no\b|nope\b|not\s+(new\s+)?enough\b|too\s+old\b).*'
match = "regex"
hint = "compare the parts one at a time, as whole numbers: the second parts are 9 and 10."
+++
# Which Neovim a config needs

## Concept

This module starts where the Vim module's **Moving** and **Changing text** chapters end, and uses their keys without teaching them again. In the app on your computer, its lessons run the Neovim installed there, so this chapter installs it.

A config calls on things Neovim provides, and each new version of Neovim adds some. So a config written for a newer Neovim can fail on an older one.

Versions are numbered like `0.10.4`. Each part between the dots is a whole number: compare the first parts, and only if they're equal, the second parts, and so on. So `0.10` is later than `0.9`, because 10 is bigger than 9. A version isn't a decimal number.

This module needs Neovim **0.10 or later**.

## Example

Ana's computer has Neovim `0.11.3`. The first parts are both 0; then 11 against 10, and 11 is bigger. Is it new enough? **Yes**.

## Try it

Ben's computer has Neovim `0.9.5`. Is it new enough for this module?

Type yes or no in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Don't read the version as a decimal. Compare 9 with 10 as whole numbers.

## Check

The answer must be no (any capitals, with or without a reason after it, such as "no, too old"): the second part of 0.9.5, 9, is smaller than 10. "Yes" is the decimal mistake, reading 0.9 as more than 0.10.
