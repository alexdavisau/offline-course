+++
key = "awareness-programme"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """In August's round of the phishing simulation, three dispatchers typed their passwords into the fake sign-in page. That week Tom sits with each of them for 15 minutes and goes through the email they fell for.

Which type of training is it?"""
hint = "why these three, and not everyone in their job?"

[[check.items.options]]
text = "corrective, each after a slip of their own"
correct = true
why = "Training that follows a person's own mistake, aimed at that mistake: corrective. Here it's delivered one-to-one."

[[check.items.options]]
text = "targeted, as dispatchers handle the most email"
why = "Targeted training picks a group for its role's risk, before anything goes wrong. These three were picked by what they did."

[[check.items.options]]
text = "ongoing, part of this year's programme"
why = "Ongoing training goes to everyone, regularly. This goes to three people, because of August."

[[check.items.options]]
text = "initial, as it's their first session with Tom"
why = "Initial training is onboarding, as a person's access starts."

[[check.items]]
label = "Item 2"
question = """Larkspur's new payments system starts in December. Before then, Kenji's three-person finance team gets an hour on fake invoices and requests to change a supplier's bank details, because they're the ones who release payments.

Which type of training is it?"""
hint = "what did these three do to be chosen?"

[[check.items.options]]
text = "corrective, as finance is where the fraud lands"
why = "Corrective training follows a person's own mistake. Nobody here has made one: they're chosen by role."

[[check.items.options]]
text = "ongoing, as the whole of Larkspur gets it yearly"
why = "Only the finance team gets this session."

[[check.items.options]]
text = "targeted: chosen for the risk their jobs carry"
correct = true
why = "A group picked for the risk its role carries, before anything has gone wrong: targeted training."

[[check.items.options]]
text = "initial, as the payments system is new to them"
why = "Initial training is for people starting. The team isn't new; the system is."

[[check.items]]
label = "Item 3"
question = """A driver's public post shows a selfie at the Brisbane depot's back gate, its keypad clearly in frame, and the caption: "Hollin run again! 40 boxes of vaccines, every Tuesday 6 am."

Which topic should Tom's next session for the drivers cover?"""
hint = "nobody tricked the driver. What did the driver give away, and to whom?"

[[check.items.options]]
text = "situational awareness, about who stands nearby"
why = "Situational awareness is noticing who's around you. The risk here is what the driver published."

[[check.items.options]]
text = "OPSEC: details a thief could plan around"
correct = true
why = "A regular high-value load, its time and a gate keypad, handed to anyone who looks: an operational security lesson."

[[check.items.options]]
text = "social engineering, as the post can be used"
why = "An attacker might use it later, but the lesson is about not giving the details away in the first place."

[[check.items.options]]
text = "BEC, as a thief could pose as Hollin"
why = "BEC is a payment request from a real or lookalike email account. No mailbox is involved here: the driver published the details himself."
+++
# An awareness programme

## Concept

Security basics' **Security is everyone's job** said training should be short, regular and practical. A programme plans three things.

**Type**: **initial** (onboarding, as access starts), **ongoing** (regular, for everyone), **targeted** (a group chosen for its role's risk) and **corrective** (after a person's own mistake or failed test).

**Delivery**: an **LMS** (learning management system) assigns courses and records who finished; a **self-service portal** lets people look things up or report something when they need to; sessions are **one-to-one** or **one-to-many**.

**Topics**: social engineering; password and credential management; **BEC** (business email compromise: a payment request from a real or lookalike account); removable media and cables; **situational awareness** (noticing who's near, such as tailgaters and shoulder surfers); **OPSEC** (operational security: not giving away useful details, such as schedules, in public); remote and hybrid work; BYOD; and emerging topics.

## Example

A vet clinic's new nurse finishes its privacy and phishing modules in the clinic's LMS in her first week, before she can open the records system.

That's **initial** (onboarding) training, delivered through an **LMS**.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Three people who fell for a simulation |
| 2 | A team chosen before a new system starts |
| 3 | A driver's public post |

Item 1: corrective is the only right pick: each person's own slip, one-to-one. Targeted is the tempting trap, but targeted picks a group by role before anything goes wrong. Ongoing goes to everyone, and initial is onboarding.

Item 2: targeted is the only right pick: chosen for the risk their role carries. Corrective is the tempting trap, as finance is where invoice fraud lands, but nobody has made a mistake. Ongoing goes to everyone, and the team isn't new.

Item 3: OPSEC is the only right pick: the post gives away a regular load, its time and the gate. Situational awareness is the tempting trap, but that's about noticing people nearby. Social engineering might come later, and BEC needs an email asking for a payment.
