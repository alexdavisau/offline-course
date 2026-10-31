+++
key = "non-repudiation"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "how many people could have used the login or inbox in each option?"
+++
# Non-repudiation: no credible denial

## Concept

To **repudiate** an action is to deny you did it. **Non-repudiation** means having proof strong enough that a person can't credibly deny an action.

It needs every action tied to one person:

- each person signs in as themselves, never through a shared login;
- the sign-in is strong enough that nobody else could easily have used it;
- the record of the action can't be quietly edited afterwards.

A shared account defeats it at once. If five people know the password, the record shows only that one of five did it, and each of them can say "it wasn't me".

## Example

At a local council's front counter, staff all use one shared login to issue parking permits. A permit is issued to a friend of a staff member for free.

The system shows the shared login issued it, but any of six people could have. Nobody can be shown to have done it, so the council has no **non-repudiation**.

## Try it

**Kenji Mori**, Larkspur's finance officer, says he didn't approve a $40,000 payment. Which setup would let Larkspur show that he did?

- **(a)** Approval from the shared finance login.
- **(b)** An "approved" email from the shared finance inbox.
- **(c)** Approval under Kenji's own login with a code from his phone, recorded in a log nobody can edit.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c, and c followed by a reason). a and b fail: a shared login or inbox can't tie the approval to one person.
