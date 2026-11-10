+++
key = "functional-and-behavioural-tests"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hugo's standard says an account locks for 15 minutes after five wrong passwords. Sam types five wrong passwords into a test account, then the right one, and the sign-in is refused until 15 minutes have passed.

What kind of test did Sam run?"""
hint = "the system reacted, but to what, and against what was it judged?"

[[check.items.options]]
text = "behavioural, as it shows how the system acts"
why = "It shows one control meeting its specification, with a clear pass. Behavioural tests look at what people or systems do in real use."

[[check.items.options]]
text = "functional: the rule did what it should"
correct = true
why = "Setting up the condition and checking one control's result against its specification: a functional test."

[[check.items.options]]
text = "a known environment test, as Sam knows the rules"
why = "Environments describe what pen testers are told. Sam is checking one setting, not attacking."

[[check.items.options]]
text = "a compliance audit of Hugo's standard"
why = "An audit would check many controls and records against the standard. Sam tested one setting."

[[check.items]]
label = "Item 2"
question = """For three weeks, someone walks the Melbourne depot's offices after the 6 pm shift change and counts the desks with printed delivery lists left out and the screens left unlocked. Nobody at the depot is told.

What kind of test is it?"""
hint = "there's no setting to switch on here. What is actually being counted?"

[[check.items.options]]
text = "functional, of the clean-desk policy"
why = "A policy isn't a mechanism you can trigger. The count measures what people actually do."

[[check.items.options]]
text = "a self-assessment by the depot's staff"
why = "The staff aren't rating themselves. They don't even know it's happening."

[[check.items.options]]
text = "a physical penetration test of the offices"
why = "A physical pen test tries to get in. This counts what's left out for an intruder to find."

[[check.items.options]]
text = "behavioural: real habits, counted unseen"
correct = true
why = "What people really do, measured unannounced against what they should do: a behavioural test."

[[check.items]]
label = "Item 3"
question = """Tom's list for next quarter's testing has four lines.

Which one is a functional test?"""
hint = "which line checks one control's result against what it's set to do, with no person's choice in it?"

[[check.items.options]]
text = "a known-bad test file sent in, to see the filter hold it"
correct = true
why = "The mail filter is set to hold known-bad files. Sending one and checking it's held tests one control against its specification."

[[check.items.options]]
text = "a fake supplier email asking Kenji to change bank details"
why = "This tests what Kenji does with a convincing request: a behavioural test."

[[check.items.options]]
text = "watching whether drivers lock their vans at each stop"
why = "This measures what drivers actually do: behavioural."

[[check.items.options]]
text = "a survey asking drivers whether they lock their vans"
why = "A survey gathers what people say they do. It tests nothing directly."
+++
# Functional and behavioural tests

## Concept

The exam names two more kinds of test, by what they check:

- **Functional testing**: does a control do what its specification says? The tester sets up the condition and checks the result, such as a lockout after the fifth wrong password, an alarm at the set temperature, or a firewall rule that drops a port. There's a clear pass or fail.
- **Behavioural testing**: what do people, or systems in real use, actually do, compared with what they should? Whether staff challenge a stranger, follow the clean-desk rule at night or check a request to change bank details. The result is often a rate, and the test is usually unannounced.

The exam spells it "Behavioral testing"; it's the same term.

A control can pass its functional test and still fail in practice, because people work around it. So assurance plans use both.

## Example

A library sets its self-checkout to refuse any card reported lost, then scans a card it has just marked lost. The machine refuses it.

One control, one condition, a clear pass: that's a **functional** test.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | An account lockout tried on a test account |
| 2 | An unannounced count of desks and screens |
| 3 | Four lines of a testing plan |

Item 1: functional is the only right pick: one control against its specification. Behavioural is the tempting trap, as the system does react, but behavioural tests look at real use, not one setting. Environments are for pen tests, and an audit covers far more.

Item 2: behavioural is the only right pick: what people do, counted unannounced. Functional is the tempting trap, but a clean-desk rule isn't a mechanism to trigger. The staff aren't assessing themselves, and nobody is trying to get in.

Item 3: the test file is the only right pick: the filter's result against its setting. The fake supplier email is the tempting trap, because it's a test too, but it measures what Kenji does. Watching drivers is behavioural, and a survey tests nothing directly.
