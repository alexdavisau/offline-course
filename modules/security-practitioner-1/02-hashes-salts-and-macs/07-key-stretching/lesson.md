+++
key = "key-stretching"
work_area = "answer"

[check]
type = "answer"
expected = "100000"
match = "number"
hint = "each guess now costs as many hashes as there are iterations. Does that make guessing faster or slower?"
+++
# Key stretching

## Concept

SHA-256 is built to be fast, and that helps an attacker: a rig of graphics cards can try billions of password guesses a second against a stolen salted hash.

**Key stretching** makes each guess expensive. Instead of hashing once, it repeats the work many times, the **iterations**, so every guess costs the attacker that many hashes. One login costs the server a fraction of a second; for the attacker, billions of guesses a second shrink by the same factor as the iteration count.

- **PBKDF2** repeats a keyed hash a set number of times. The count is stored with the record, so it can be raised as computers get faster.
- **bcrypt** has a cost setting that does the same job.
- **scrypt** and **Argon2** are also **memory-hard**: each guess needs a lot of memory, so graphics cards and custom chips can't run as many at once.

For a rough figure, count each iteration as one hash.

## Example

A bakery's website stretches passwords with PBKDF2 at 1,000 iterations. An attacker's laptop manages 2,000,000 SHA-256 hashes a second.

Each guess costs 1,000 hashes, so the laptop tries 2,000,000 ÷ 1,000 = **2,000** guesses a second instead of two million.

## Try it

An attacker has a copy of Larkspur's salted password store. Their rig tries 10,000,000,000 SHA-256 guesses a second. Larkspur stretches each password with PBKDF2 at 100,000 iterations instead.

About how many guesses a second can the rig try now? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Each guess now takes 100,000 hashes. Divide, don't multiply.

## Check

The answer must be 100,000 as a number (100000, 100,000, 1e5): 10,000,000,000 ÷ 100,000. 10,000,000,000 fails (unchanged), and so do 1,000,000,000,000,000 (multiplied), 1,000,000 and 10,000 (a zero out).
