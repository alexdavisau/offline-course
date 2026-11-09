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
question = """Larkspur's drivers can sign in to the delivery app only from 05:00 to 15:00 on weekdays. A driver who opens it at 16:00 is refused, though nothing about their role or account has changed, and nobody approves anything when they sign in at 06:00.

Which control is this?"""
hint = "nobody asks for anything, and nobody approves anything. What decides whether a driver gets in?"

[[check.items.options]]
text = "just-in-time access, since drivers get in only when they need to work"
why = "Just-in-time access is granted for a specific approved task and removed after it. Nobody requests or approves anything here."

[[check.items.options]]
text = "role-based access, since only people in the driver role can sign in"
why = "The role is the same at 06:00 and at 16:00, so the role isn't what refuses the driver."

[[check.items.options]]
text = "mandatory access control, since drivers can't change the setting"
why = "MAC is about labels on information, such as secret or public, that users can't change. Opening hours aren't labels."

[[check.items.options]]
text = "time-based access: one fixed window of hours and days for a group"
correct = true
why = "Time-based access allows sign-in only in set hours and days. It shrinks the time a stolen account can be used."

[[check.items]]
label = "Item 3"
question = """The cold-room controllers accept admin connections only from addresses in `10.20.40.0/24`, the facilities network. Sam, Hugo and the refrigeration contractor are each refused from anywhere else, whatever their job.

Which access model is this?"""
hint = "the job title makes no difference to the answer the controllers give. What does?"

[[check.items.options]]
text = "rule-based access: one condition, set centrally, checked on each connection"
correct = true
why = "Rule-based access applies an administrator's rules, here the network a connection comes from, the same way to every user."

[[check.items.options]]
text = "role-based access: the facilities role is what lets someone connect"
why = "With RBAC the role would decide, but here the role makes no difference: a connection from the wrong network is refused for anyone. The two names are easy to mix up."

[[check.items.options]]
text = "discretionary access: the controllers' owner chose who may connect to them"
why = "DAC lets an owner pick named people. This rule names no people at all, only a network."

[[check.items.options]]
text = "just-in-time access: connections are allowed only at the moments they're needed"
why = "Nothing is requested or granted for a task: the same network rule applies all the time."
+++
# More access models

## Concept

**Security basics** taught four models (DAC, MAC, RBAC, ABAC) that decide who gets which permissions. Three more decide by a rule, or by when:

- **Rule-based access control**: rules an administrator sets apply to every user, whatever their role, such as "only connections from the depot network" or "no sign-ins from overseas". A firewall's rule list is the classic case. RBAC, role-based, is a different thing.
- **Time-based access**: access only in set hours or days, such as working hours.
- **Just-in-time** (**JIT**) access: privilege granted for a specific, approved piece of work, then removed automatically. Nobody holds standing admin rights, so a stolen account has little to take. A **privileged access management** (**PAM**) tool usually runs it, and records the session.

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
| 3 | Controllers that accept one network |

Item 1: just-in-time access. Time-based is the tempting trap: the rights do end with the window, but they appear only because a change was approved. RBAC would give standing rights, and rule-based treats everyone alike.

Item 2: time-based access. Just-in-time is the tempting trap, but nothing is requested or approved. The role doesn't change between 06:00 and 16:00, and MAC is about labels.

Item 3: rule-based access. Role-based is the tempting trap (the names are close), but the role makes no difference here. DAC names people, and nothing is granted for a task.
