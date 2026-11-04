+++
key = "catastrophic-backtracking"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Which pattern is at risk of running for ages in Python on a long text that nearly matches?"
hint = "Look for a repeat inside a repeat, where one piece of text could be shared out between them in many ways."

[[check.items.options]]
text = "`^[0-9]{4}$`"
why = "A fixed count of one class: there's only one way to try it, so it fails at once."

[[check.items.options]]
text = "`^[a-z]+@[a-z]+$`"
why = "Two repeats one after the other, kept apart by `@`, which neither class matches: few ways to try, even on a long text."

[[check.items.options]]
text = "`^(\\w+\\s?)+$`"
correct = true
why = "A repeat inside a repeat, and because `\\s?` can match nothing, a run of letters can be split between the inner `\\w+` and the outer `+` in a vast number of ways. A long line of words ending in `!` makes Python try them all."
+++
# When a pattern takes forever

## Concept

Python's `re`, like PCRE, **backtracks**: when one way of matching fails, it goes back and tries another. A repeat inside a repeat, such as `(a+)+$`, has a vast number of ways: a run of `a`s can be split between the inner `+` and the outer one anyhow. On a text that nearly matches, `aaaa…a!`, every split is tried before the match fails, and each extra `a` doubles the work.

Sending such a text to a service that checks input with a pattern can freeze it: **ReDoS**, regular-expression denial of service, an attack on availability.

The fixes: no repeat inside a repeat; neighbouring pieces that can't match the same characters; a length limit before matching. grep's and Rust's engines don't backtrack, so they're safe from it.

A check here that runs too long is stopped and says `the check took longer than 15 s — is there an infinite loop?`.

## Example

`^(a+)+$` in Python, on a's followed by `!`, against the safe `^a+$`:

| Text | `^(a+)+$` | `^a+$` |
| --- | --- | --- |
| 20 a's and `!` | about 0.05 s | instant |
| 24 a's and `!` | about 0.8 s | instant |
| 30 a's and `!` | about a minute | instant |

## Try it

Pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

Choice (c): `^(\w+\s?)+$`. It's a repeat inside a repeat whose pieces can match the same letters; (a) has no repeat to share out, and in (b) the `@` keeps the two repeats apart.
