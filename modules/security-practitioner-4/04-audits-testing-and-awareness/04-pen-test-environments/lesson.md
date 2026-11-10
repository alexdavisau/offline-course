+++
key = "pen-test-environments"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The brief for next month's test of the depot network gives the testers the depots' internal address range, 10.20.0.0/16, and the sign-in of one ordinary driver. They get no diagrams and no server list.

Which environment is it?"""
hint = "they aren't told everything, but are they told only the name?"

[[check.items.options]]
text = "partially known, much like an insider's start"
correct = true
why = "Some inside details, here the internal address range and one ordinary account, but not the full picture: a partially known environment."

[[check.items.options]]
text = "unknown, as they have no diagram of the network"
why = "An unknown test gives only the name. An internal range and a working account are a real head start."

[[check.items.options]]
text = "known, as they can sign in from the first day"
why = "A known test hands over full details: diagrams, servers, privileged access. One driver's sign-in is only part."

[[check.items.options]]
text = "a physical test, as it's the depots' network"
why = "Physical testing tries the premises and people. This test works over the network."

[[check.items]]
label = "Item 2"
question = """On the second day of the network test, the testers message Tom before each step. His team checks whether an alert fired, tunes the rule if it didn't, and the testers try the step again before moving on.

What kind of test is it?"""
hint = "the testers are attacking, and Tom's team is defending. What are the two sides doing with each other?"

[[check.items.options]]
text = "defensive, as it's about what the alerts catch"
why = "A defensive test measures the defenders on their own. Here attack and defence share every step."

[[check.items.options]]
text = "offensive, as the testers are still attacking"
why = "They are, but each move is shared so the defence can improve during the test."

[[check.items.options]]
text = "integrated: attack and defence kept in step"
correct = true
why = "Attackers and defenders working step by step together, so the detection improves as the test runs: integrated."

[[check.items.options]]
text = "a partially known test, as Tom knows each step"
why = "The environment is about what the testers are told. Tom knowing their moves makes it integrated."

[[check.items]]
label = "Item 3"
question = """For Hollin's next audit, the firm proposes a second test. One night, unannounced to Tom's team, it plays recorded attack traffic into the depot network, and times how long the team takes to notice it, raise it and cut the affected host off.

What kind of test is it?"""
hint = "the attack traffic is only there to be caught. Whose performance is being measured?"

[[check.items.options]]
text = "offensive, as real attack traffic is sent in"
why = "An offensive test tries to reach targets. This traffic reaches nothing; it's there to see who notices."

[[check.items.options]]
text = "defensive, scoring the detection and response"
correct = true
why = "Testing how well the defenders detect, respond and contain, rather than what an attacker can reach: a defensive test."

[[check.items.options]]
text = "integrated, as attack and defence both feature"
why = "An integrated test shares each step with the defenders as it goes. Here Tom's team isn't even told."

[[check.items.options]]
text = "an unknown environment test, as nobody warned them"
why = "The environment is what the testers are told, not whether the defenders are warned."
+++
# Pen test environments

## Concept

Security basics' **Vulnerability scans and penetration tests** said what a pen test is. The exam names its **environment** by what testers are told first:

- **Known environment**: full details, such as diagrams, source code and accounts.
- **Partially known environment**: some inside details, such as an internal address range or one ordinary account, like an insider.
- **Unknown environment**: only the target's name, like an outside attacker.

What anyone could look up, such as a public website's address, doesn't count. Older material calls these white, grey and black box.

It also names tests by what they do (Security basics' **Red, blue and purple teams**):

- **Offensive**: attacking, to show what can be reached.
- **Defensive**: measuring how well the defenders detect, respond and contain.
- **Integrated**: both at once, sharing each step, so the defences improve during the test.

**Physical** testing (Security basics' **Physical penetration tests**) tries premises and people.

## Example

A school gives its testers the network diagram, the admin accounts for its student portal and the portal's source code, and asks them to find as much as they can in two days.

Full details from the start: a **known environment** test.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | An address range and one driver's sign-in |
| 2 | Testers and defenders working step by step |
| 3 | Attack traffic played to an unwarned team |

Item 1: partially known is the only right pick. Unknown is the tempting trap, as there's no diagram, but an unknown test gives only the name, and an internal range and a working account are a head start. Known means full details, and physical means premises and people.

Item 2: integrated is the only right pick: each step is shared so the defence improves during the test. Defensive is the tempting trap, but a defensive test measures the defenders on their own. The testers are attacking, but not alone, and the environment is about what testers are told.

Item 3: defensive is the only right pick: it scores the team's detection and response. Offensive is the tempting trap, because attack traffic is sent, but it's only there to be caught. Integrated shares each step, and the environment is what testers are told.
