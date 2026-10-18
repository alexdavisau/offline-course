+++
key = "policy-and-standard"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((option|statement|letter)\s+)?\(?\s*b\s*\)?'''
match = "regex"
hint = "a standard is exact enough that you could check every value against it."
+++
# Policy and standard

## Concept

A **policy** says what an organisation commits to, and why, in plain words. It's a promise, so on its own it's too broad to test.

A **standard** says exactly what the policy means for the data: exact enough that each value either meets it or doesn't. The standard is how you'd know whether the policy is being kept. Each standard is checked by one or more rules (see **Data quality**).

Something done "when there's time" is neither. It's a habit, and nobody can tell whether it happened.

(In Alation, policies are kept in the *Policy Center*.)

## Example

A vet clinic:

- "**We can always reach a pet's owner in an emergency.**" A **policy**: a commitment, and the reason for it.
- "**Every animal has an owner phone number of ten digits.**" A **standard**: you can test each row.
- "**The nurse fixes phone numbers when she notices them.**" Neither: a habit.

## Try it

Three statements about the café's customer emails:

- **(a)** "We look after customers' personal details."
- **(b)** "Every email is stored in lower case."
- **(c)** "Ben tidies emails when he has time."

Which one is the standard? Type its letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: B, (b), b), b., option b, statement b, it's b, it is b, with a straight or curly apostrophe). a (the policy), c (a habit) and hedged answers such as "b or c" fail.
