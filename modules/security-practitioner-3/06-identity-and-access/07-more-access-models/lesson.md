+++
key = "more-access-models"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """From next week Sam's account holds no admin rights on the booking servers. When a change he has raised is approved, Larkspur's PAM tool adds the rights to his account and records his session, and it takes them away again when that change's window closes.

Which access model is this?"""
hint = "the rights do end at a set time, but what makes them appear in the first place?"

[[check.items.options]]
text = "time-based access, since his rights last only for the change window"
why = "Time-based access opens the same hours for everyone, every week, whether or not there's work. Here the rights appear only because a particular change was approved."

[[check.items.options]]
text = "role-based access, since platform engineers hold the admin role"
why = "With RBAC the role would carry the admin rights all the time. Here Sam holds none until a change needs them."

[[check.items.options]]
text = "just-in-time access: rights that exist only while a job needs them"
correct = true
why = "Just-in-time access grants privilege for a specific piece of work and removes it afterwards, so most of the time there are no standing rights to steal."

[[check.items.options]]
text = "rule-based access, since the PAM tool follows a rule about changes"
why = "Rule-based access applies the same condition to everyone's connections. This grant is made for one person, for one task."

[[check.items]]
label = "Item 2"
question = """From Monday, Larkspur's drivers can sign in to the delivery app from 05:00 to 15:00 on weekdays, when their shifts run. A driver who opens it at 16:00 in the depot yard is refused; the same driver on the same phone, in the same yard, gets straight in at 06:00 the next day.

Which access model is this?"""
hint = "what is different between the refused sign-in and the one that works?"

[[check.items.options]]
text = "just-in-time access, since each driver gets in only for a shift's work"
why = "Just-in-time access is granted for one approved task and removed after it. Here nothing is requested or approved: the same window opens every weekday."

[[check.items.options]]
text = "attribute-based access, since the hour is an attribute of each request"
why = "ABAC weighs several attributes of the person, the resource and the situation together in one policy. Here one thing decides, the clock, for every driver alike: the narrower model the exam names time-based."

[[check.items.options]]
text = "rule-based access, since the rule depends on where the phone connects from"
why = "Rule-based access checks a condition such as the network a connection comes from, but both attempts come from the same phone in the same yard. Only the hour differs, and a window of hours and days is time-based access."

[[check.items.options]]
text = "time-based access, since one set window of the week decides it"
correct = true
why = "Time-based access allows sign-in only in set hours and days. It shrinks the time a stolen account can be used."

[[check.items]]
label = "Item 3"
question = """The jump host in front of the cold-room controllers accepts sign-ins only from `10.20.60.0/24`, the PCs in the depot's facilities office. Ben, the depot supervisor who looks after the cold rooms, is refused when he tries from his desk on the depot floor; the refrigeration contractor gets in from a facilities office PC.

Which access model is this?"""
hint = "Ben's job didn't help him, and the contractor's didn't stop her. What changed between the two attempts?"

[[check.items.options]]
text = "rule-based access: one condition, set centrally, for every connection"
correct = true
why = "Rule-based access applies an administrator's rules, here the network a connection comes from, the same way to every user."

[[check.items.options]]
text = "role-based access: a cold-room role is what lets someone connect"
why = "With RBAC the role would decide, but the supervisor who looks after the cold rooms is refused and a contractor gets in: the PC's network decides. The two names are easy to mix up."

[[check.items.options]]
text = "discretionary access: the controllers' owner chose who may connect to them"
why = "DAC lets an owner pick named people. This rule names no people at all, only a network."

[[check.items.options]]
text = "time-based access: admin sign-ins are allowed only in set windows"
why = "Nothing in the scene turns on the hour: the two attempts differ only in the PC they come from."
+++
# More access models

## Concept

**Security basics** taught four models (DAC, MAC, RBAC, ABAC) that decide who gets which permissions. Three more decide by a rule, or by when:

- **Rule-based access control**: rules an administrator sets apply to every user, whatever their role, such as "only connections from the depot network" or "no sign-ins from overseas". RBAC, role-based, is a different thing.
- **Time-based access**: access only in set hours or days, such as working hours.
- **Just-in-time** (**JIT**) access: privilege granted for a specific, approved piece of work, then removed automatically. Nobody holds standing admin rights, so a stolen account has little to take. A **privileged access management** (**PAM**) tool usually runs it, and records the session. (Not the PAM in sshd's `UsePAM`, the server's sign-in modules.)

ABAC can weigh the hour or network too, with other attributes. When one fixed condition decides for everyone, it's time-based (hours and days) or rule-based (anything else).

## Example

A school's IT:

- teachers' laptops allow sign-in from 07:00 to 18:00 on school days: time-based;
- the network refuses any connection from outside the country, for staff and students alike: rule-based;
- the technician asks for admin rights for one ticket, and they vanish when he closes it: just-in-time.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Admin rights that appear for a change |
| 2 | Drivers' sign-in hours |
| 3 | A jump host that accepts one subnet |

Item 1: just-in-time access. Time-based is the tempting trap: the rights do end with the window, but they appear only because a change was approved. RBAC would give standing rights, and rule-based treats everyone alike.

Item 2: time-based access. Just-in-time is the tempting trap, but nothing is requested or approved. Rule-based is the other trap, but the phone and the yard are the same both times, and ABAC weighs several attributes where here one decides.

Item 3: rule-based access. Role-based is the tempting trap (the names are close), but Ben's role makes no difference here. DAC names people, and the hour plays no part.
