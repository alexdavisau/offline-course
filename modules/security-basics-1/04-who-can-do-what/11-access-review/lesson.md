+++
key = "access-review"
work_area = "answer"
project = true
builds_on = ["least-privilege", "separation-of-duties", "access-control-models", "identity-lifecycle", "find-the-leaver", "privileged-and-service-accounts"]

[check]
type = "answers"

[[check.items]]
label = "A leaver's account that's still live"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(account|file|user|username|login)\s+|the\s+)?(pwalsh)(\s*[,;(—-].*|\s+(because|since|as|as\s+it|runs)\b.*)?'''
match = "regex"
hint = "check both leavers' accounts. Which one is still active?"

[[check.items]]
label = "The privilege creep"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(account|file|user|username|login)\s+|the\s+)?(nkovac)(\s*[,;(—-].*|\s+(because|since|as|as\s+it|runs)\b.*)?'''
match = "regex"
hint = "whose roles don't match their current job?"

[[check.items]]
label = "The separation-of-duties conflict"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(account|file|user|username|login)\s+|the\s+)?(kmori)(\s*[,;(—-].*|\s+(because|since|as|as\s+it|runs)\b.*)?'''
match = "regex"
hint = "which account could set up a supplier and pay it?"

[[check.items]]
label = "The account with no owner"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(account|file|user|username|login)\s+|the\s+)?(svc[\s-]?chatbot|chatbot)(\s*[,;(—-].*|\s+(because|since|as|as\s+it|runs)\b.*)?'''
match = "regex"
hint = "look down the Owner column."

[[check.items]]
label = "The access control model the role table uses"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(rbac|role[\s-]+based(\s+access(\s+control)?)?|role[\s-]+based\s+access[\s-]+control|roles)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "access comes with what?"

[[check.items]]
label = "Stretch: how many problems in all (a whole number)"
expected = "4"
match = "number"
hint = "count one per problem account; a disabled leaver isn't a problem."
optional = true
+++
# Project: Tom's access review

## Concept

This is the chapter's project. There's no new idea in it. It's 20 January, and Tom is running Larkspur's quarterly access review. You'll find the problems in the account list.

## Example

One line from a vet clinic's review:

| Account | Person and job | Roles | Status |
|---|---|---|---|
| `lchen` | Lee Chen, vet nurse | Nursing, Reception | active |

Lee moved from reception to nursing last year and kept the reception role. That's one finding of one kind (privilege creep); a real review checks every line for every kind.

## Try it

Larkspur's roles:

| Role | Permissions |
|---|---|
| Customer service | view deliveries, edit contacts |
| Operations | dock schedule, view deliveries |
| Finance clerk | create supplier |
| Finance approver | approve payment |
| IT admin | everything |

The account list:

| Account | Person and job | Roles | Status | Owner |
|---|---|---|---|---|
| `kmori` | Kenji Mori, finance officer | Finance clerk, Finance approver | active | Kenji |
| `nkovac` | Nadia Kovac, operations manager | Operations, Customer service | active | Nadia |
| `pwalsh` | Priya Walsh, customer service | Customer service | active | Priya |
| `hgrant` | Hannah Grant, customer service | Customer service | disabled | Hannah |
| `svc-chatbot` | (the chatbot) | IT admin | active | (blank) |
| `tellery` | Tom Ellery, IT and security lead | IT admin | active | Tom |

HR's leaver list since the last review: Hannah Grant (last day 12 December) and Priya Walsh (last day 9 January).

Fill in the boxes. Type an account name for each of the first four.

**Stretch goal:** how many problems did you find in all? Type a whole number. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Go down the list one account at a time and ask four questions: has this person left, do the roles match the person's current job, could this one account complete a money task alone, and does someone answer for it?

## Check

Five required boxes and one stretch, each matched on its own, ignoring capitals; account names accept lead-ins (the account, user, It's) and a reason after them:

- a leaver's account that's still live: pwalsh (hgrant is a leaver but already disabled);
- the privilege creep: nkovac;
- the separation-of-duties conflict: kmori;
- the account with no owner: svc-chatbot (also svc chatbot, svcchatbot, chatbot);
- the access control model of the role table: RBAC (also role-based, role-based access control);
- stretch: 4.

It draws on: Least privilege; Separation of duties; Access control models; Joiners, movers and leavers; Find the leaver's account; and Admin accounts and service accounts.
