+++
key = "define-a-role"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "match each permission to a task. Which one is left over?"
+++
# Define a role

## Concept

RBAC works only if the roles are well made. To define a role:

1. List the **tasks** the job involves.
2. For each task, list the **permissions** it needs.
3. Give the role those permissions and nothing else.

Then give each job one role and avoid one-off extras for individuals. One-off grants pile up, and nobody remembers why they were given. When a job genuinely changes, change the role.

A permission that no task on the list needs shouldn't be in the role, however handy it might be one day.

## Example

A library's front desk role:

| Tasks | Permissions |
|---|---|
| Lend and return books | Loans system: check out, check in |
| Sign up new members | Members: create |

The draft also had "Members: delete". No task deletes members, so it comes out of the **role**.

## Try it

Tom drafts Larkspur's Customer service role.

| Tasks |
|---|
| Look up deliveries |
| Update customers' contact details |

Permissions in the draft:

- **(a)** view deliveries
- **(b)** edit contact details
- **(c)** export all customers

Which permission does no task need? Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c, and c followed by a reason). a fails: looking up deliveries needs it. b fails: updating contact details needs it.
