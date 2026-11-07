+++
key = "privilege-escalation"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Joel, a driver, opens his profile page on the tracking site, which saves with this request:

```
POST /api/profile
name=Joel+Ito&role=driver
```

He sends it again with `role=dispatcher`, and the server accepts it. Now his menu has the dispatch screen, where he can reassign every driver's route. What kind of attack did he carry out?"""
hint = "did Joel reach another driver's data at his own level, or gain powers his account was never given?"

[[check.items.options]]
text = "horizontal escalation, into other drivers' routes"
why = "Horizontal escalation reaches another user's data at the same level. Joel gained a whole role above his own: the routes came with it."

[[check.items.options]]
text = "a replay of a request a dispatcher once sent"
why = "Joel sent his own request, changed by hand, not a captured copy of someone else's."

[[check.items.options]]
text = "vertical escalation, to a higher role"
correct = true
why = "He raised his own account from driver to dispatcher, a role with more power: vertical escalation. The server should never take a role from the request."

[[check.items.options]]
text = "injection, since he put his own text into the role field"
why = "Injection makes input run as code. dispatcher is an ordinary value the server was wrong to accept, not code."
+++
# Privilege escalation

## Concept

**Privilege escalation** is gaining access an account was never given.

- **Vertical**: up a level, from user to admin, such as an account that makes itself a manager.
- **Horizontal**: sideways, to another user's data at the same level, such as changing an ID in the address to read someone else's record.

Both come from the same mistake: the server trusts something the request says (an ID, a role) instead of checking what the signed-in account may do. The fix is on the server: check every request against the account's own rights.

## Example

A library's site shows a member's loans at `/loans/5521`. A member changes it to `/loans/5522` and sees a stranger's loans. They're still an ordinary member, reaching another member's data: that's **horizontal** escalation.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Vertical escalation is the only right pick: Joel raised his own role from driver to dispatcher. Horizontal escalation is the tempting trap (he can now see other drivers' routes, but only because he gained a higher role). Replay fails: he changed and sent his own request. Injection fails: `dispatcher` is a value, not code.
