+++
key = "what-is-a-test"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "A function meant to double a number was written as `n + 2` by mistake. Test A checks that doubling 2 gives 4. Test B checks that doubling 5 gives 10. Which test fails?"
hint = "work each test out with the function as written, n + 2, not as it was meant to be."

[[check.items.options]]
text = "Test A only"

[[check.items.options]]
text = "Test B only"
correct = true
why = "2 + 2 is 4, which happens to be 2 doubled, so Test A passes by luck. 5 + 2 is 7, not 10, so Test B fails and shows the bug."

[[check.items.options]]
text = "Both tests"

[[check.items.options]]
text = "Neither test"
+++
# What a test is

## Concept

A **test** is a small piece of code that runs your code on an example and checks the result against the answer you worked out by hand. If they match, the test **passes**, quietly. If they don't, it **fails**, loudly, and tells you which example broke.

Tests are worth having because they're quick to run again. Change the code, run the tests, and you know in seconds whether you broke something that used to work.

A test can only show a bug for the examples it tries. A bug can give the right answer by luck for one example and the wrong answer for another, so good tests try several, chosen to be different from each other.

## Example

A function meant to work out 10% of a price was written as `price // 100`. A test that checks 10% of 0 is 0 passes, because `0 // 100` is 0 too. A test that checks 10% of 500 is 50 fails, because `500 // 100` is 5. Only the second test finds the bug.

## Try it

Pick the test that fails, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer is Test B only: with `n + 2`, doubling 2 gives 4 (right, by luck) and doubling 5 gives 7 (wrong). The lesson: one passing example proves little; try several.
