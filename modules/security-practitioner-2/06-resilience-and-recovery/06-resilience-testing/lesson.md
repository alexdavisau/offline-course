+++
key = "resilience-testing"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Ana has rebuilt the recovery booking system at the second cloud provider. Hollin's contract forbids moving live bookings to any system that hasn't been proven. Tom wants to know whether, over a full week, it works out every invoice to the cent as the live system does.

Which test gives that proof?"""
hint = "which test proves the results without moving a single live booking?"

[[check.items.options]]
text = "a failover test: switch booking to the recovery system for a day"
why = "It moves live bookings onto a system nobody has proven yet, which Hollin's contract forbids, and it covers one day, not a week."

[[check.items.options]]
text = "a simulation: staff act out a disaster on a copy of last month's data"
why = "It tests the people and the plan's steps. Nothing compares the two systems' invoices."

[[check.items.options]]
text = "a tabletop exercise: walk the invoice steps through with the team"
why = "Talking it through can't show what the system actually works out."

[[check.items.options]]
text = "parallel processing: give it the same real bookings, then compare"
correct = true
why = "Both systems do the same week's work and the invoices are compared, while customers only ever use the live one."

[[check.items]]
label = "Item 2"
question = """Hollin's auditor asks how Larkspur knows that booking can be running on the recovery system within 30 minutes of losing the main one, and back afterwards. So far Larkspur has only a written plan.

Which test gives the auditor evidence?"""
hint = "the auditor asks about a time. Which test actually measures it?"

[[check.items.options]]
text = "parallel processing, comparing a week of invoices from both"
why = "It shows the results match, but nothing is ever switched, so nothing is timed."

[[check.items.options]]
text = "a failover test, timed, in a quiet Sunday night maintenance window"
correct = true
why = "Only really switching shows how long it takes and that it comes back. A quiet window limits the risk to customers."

[[check.items.options]]
text = "a simulation, with staff working through the plan's steps on a copy"
why = "It practises the steps, but on a copy: the real switch is never made or timed."

[[check.items.options]]
text = "a tabletop exercise with Sam, Ana and Hugo, timed with a stopwatch"
why = "A stopwatch on a conversation times the conversation, not the switch."

[[check.items]]
label = "Item 3"
question = """If the Geelong depot were lost, the plan moves its work to Melbourne, an hour's drive away:

- Melbourne's dispatch servers run at 40% and could take Geelong's load as well.
- The plan needs four Melbourne staff trained on Geelong's routes, and six are.
- Melbourne's dock has six loading bays, all busy from 5 to 9 am. Geelong's trucks would need four more at those hours.

Where does the plan fall short?"""
hint = "check each of the three parts of capacity planning against the facts."

[[check.items.options]]
text = "people: Melbourne's staff would be stretched across two depots"
why = "The plan needs four trained staff, and six are trained."

[[check.items.options]]
text = "technology: the servers couldn't take the load"
why = "At 40%, the servers have room for Geelong's load."

[[check.items.options]]
text = "infrastructure: no free dock bays at the busiest hours"
correct = true
why = "Geelong's trucks need four more bays from 5 to 9 am, and Melbourne's six are all in use then. Bays are infrastructure."

[[check.items.options]]
text = "nowhere: Melbourne's servers and staff both have room to spare"
why = "They do, but the trucks still need somewhere to load."
+++
# Resilience testing

## Concept

A recovery plan nobody has tested is a hope. Security basics' tabletop exercise talks one through; these go further:

- **Simulation**: a realistic scenario played out by the people involved, on mock data or a copy, without failing real systems. It tests the people and the plan's steps.
- **Failover test**: really switching the live service to its standby, and back. It proves the switch works and how long it takes, and briefly puts real users on the standby.
- **Parallel processing**: the recovery system does the same real work beside the live one, and the results are compared. Users stay on the live system.

**Capacity planning** asks whether the recovery side could carry the load: enough trained **people**, enough **technology** (servers, licences, bandwidth) and enough **infrastructure** (space, power, network, and for a depot, loading bays).

## Example

A local council's IT team gathers the rates staff on a Saturday. A facilitator announces that ransomware has hit the rates system, and over the morning each person does their part of the recovery plan for real, on a test copy, while the live system runs untouched.

People acting out the plan on a copy: that's a **simulation**.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Proving a recovery system gives the same results, with no risk to customers |
| 2 | Evidence that a switch meets the RTO |
| 3 | The three parts of capacity planning |

Item 1: parallel processing is the only right pick: both systems do the same week's work and the invoices are compared, with customers on the live system throughout. A failover test is the tempting trap (it puts live bookings on an unproven system, which the contract forbids); a simulation and a tabletop exercise never compare the systems' results. Item 2: a timed failover test is the only right pick: only a real switch shows the 30 minutes and the return. Parallel processing never switches; a simulation works on a copy; a stopwatch on a tabletop times a conversation. Item 3: infrastructure is the only right pick: Geelong's trucks need four more bays at the hours all six of Melbourne's are busy. People and technology both have room, which makes "nowhere" the tempting trap.
