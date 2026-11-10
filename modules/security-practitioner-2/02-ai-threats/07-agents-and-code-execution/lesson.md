+++
key = "agents-and-code-execution"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Sam's agent reads failed-delivery tickets and fixes them by running shell commands on the booking server, such as `requeue LK-204118`. It already runs as an ordinary user, and every command it runs goes to the security log.

Sam's worry: a ticket could hold text that makes it run some other command, such as one that empties the bookings table, which that user is allowed to change.

Which control most directly stops that, while it keeps fixing tickets?"""
hint = "the log and the ordinary account are already there. What would stop an unexpected command from running at all?"

[[check.items.options]]
text = "allow it only `requeue` with a parcel number"
correct = true
why = "An allow-list means any other command, however a ticket words it, simply isn't available to the agent."

[[check.items.options]]
text = "send every command it runs to the security log"
why = "It already does. A log records the damage afterwards; it doesn't stop the command."

[[check.items.options]]
text = "run its commands in a sandbox with no booking data"
why = "That would stop the damage, and the fixing too: re-queueing needs the real booking data."

[[check.items.options]]
text = "a person approves each refund it raises"
why = "Refunds aren't the risk Sam named, and the bad command would run without one."
+++
# Agents and code execution

## Concept

An **agentic** tool doesn't only answer: it acts, by running code, calling systems or sending messages. That makes **code execution** the big risk: a mistake, or an injection in something it reads, becomes a command on a real system.

Match each control to the risk it stops:

- **least privilege**: its account reaches only what the task needs, so any action can harm less;
- **a sandbox**: code runs walled off from real systems and data;
- **allow-listed tools**: it may call only named tools or commands, with checked inputs, and nothing else;
- **human approval**: a person confirms risky or irreversible actions, such as deleting, paying or sending data out;
- **logging**: every action is recorded, which helps find and investigate misuse but stops nothing.

## Example

A school's agent books rooms in the timetable system. The worry: a teacher's request could make it delete a booking it shouldn't.

The school gives it an account that can add bookings but not delete them: **least privilege**. It still logs every action, for when something odd turns up.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The allow-list (only `requeue` with a parcel number) is the only right pick: it stops any other command from running, whatever a ticket says, while the agent keeps fixing tickets. Logging is the tempting trap (it's already in place, and records the damage without stopping it). A sandbox with no booking data would stop the damage and the agent's job with it. Approving refunds addresses a risk Sam didn't name.
