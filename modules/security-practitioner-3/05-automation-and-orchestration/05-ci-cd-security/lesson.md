+++
key = "ci-cd-security"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Ana's change to the tracking app only moves the PDF library it uses for delivery dockets from version 4.2 to 4.3. She changed none of the team's own code. Last week 4.3 was found to have a serious security hole, now listed in the public databases.

Which check in the pipeline should fail her change?"""
hint = "where is the flaw: in code the team wrote, or in code they brought in?"

[[check.items.options]]
text = "static code analysis, which reads the change for risky patterns"
why = "Static analysis reads the team's own source. The flaw is inside a library, and Ana's change touched none of the code it reads."

[[check.items.options]]
text = "secrets scanning, which looks through the change for keys and tokens"
why = "Nothing secret was added: the change is a version number."

[[check.items.options]]
text = "the unit tests, which run the app's own functions on known inputs"
why = "Tests check that the app still works. A library can work perfectly and still hold a published flaw."

[[check.items.options]]
text = "dependency scanning, which matches libraries with published flaws"
correct = true
why = "The flaw is in a library the app depends on, and it has been published, so a dependency scan matches 4.3 against the list and fails the change."

[[check.items]]
label = "Item 2"
question = """Larkspur's developers each have a pre-commit hook that scans for secrets, but a hook can be skipped, and a new laptop may not have it yet. Ana wants a leaked `lsk_live_` key never to reach the main branch or production.

Where should the secrets scan that enforces this run?"""
hint = "which place does every change pass through, whatever is installed on the laptop it came from?"

[[check.items.options]]
text = "in each developer's pre-commit hook, made stricter and harder to remove"
why = "Keep the hook, as it catches keys early, but it still lives on the laptop, where it can be skipped or missing. It can't be the gate."

[[check.items.options]]
text = "in the pipeline, on every push, where any finding blocks the merge"
correct = true
why = "Every change passes through the pipeline, whatever is on the laptop, and a finding blocks the merge, so the key never reaches main or production."

[[check.items.options]]
text = "on the production servers, in a scan of the deployed files each night"
why = "By then the key has shipped, and it has been in the repository's history since the push."

[[check.items.options]]
text = "in static code analysis, which already reads every line the team writes"
why = "Static analysis looks for risky code patterns; finding keys and tokens is the job of secrets scanning."

[[check.items]]
label = "Item 3"
question = """When the SIEM confirms a brute-force alert, Tom wants the source address blocked at the firewall and a ticket opened with the evidence, at any hour, within a minute.

Which design does this?"""
hint = "it has to start from the alert, at 03:00 as well as at noon, and act in two other tools."

[[check.items.options]]
text = "a pipeline stage that adds the address to the firewall's rules in its next release"
why = "A pipeline ships changes to code and configuration, on the next release. It doesn't answer an alert within a minute."

[[check.items.options]]
text = "a dashboard tile that shows the address to the analyst on call that night"
why = "Someone still has to see it and block the address by hand, which won't happen within a minute at 03:00."

[[check.items.options]]
text = "a workflow: the alert triggers calls to the firewall's and service desk's APIs"
correct = true
why = "The alert starts the workflow, and the integrations (each tool's API) let it block the address and open the ticket within seconds, at any hour."

[[check.items.options]]
text = "a nightly desired-state job that puts the firewall back to its approved rules"
why = "That would remove a block rather than add one, and only once a night."
+++
# Security in CI/CD

## Concept

**CI/CD** (continuous integration and continuous deployment) builds and tests every change as soon as it's pushed, and releases each change that passes, through a **pipeline**: a fixed series of automated stages. Security checks are stages, and a finding fails the change before it ships:

- **unit tests**: the code still does what it should;
- **static code analysis**: risky patterns in the team's own code;
- **secrets scanning**: keys and tokens in what was pushed;
- **dependency scanning**: libraries with published flaws.

Running them in the pipeline is part of **SecOps**: security built into everyday operations, not added at the end.

Outside the pipeline, a **workflow** is a series of automated steps started by an event. **Integrations** let it act in other tools through their **APIs**, the interfaces programs use to talk to each other: a SIEM alert can open a ticket and update a firewall.

## Example

A sports club's booking app runs its pipeline on every change. Last week a volunteer's change passed the tests, but the secrets scan found the payment provider's test key pasted into a config file, so the change was blocked before it reached the live site. The key was rotated the same day.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Ana's change to the PDF library's version |
| 2 | Where the secrets scan that's the gate runs |
| 3 | Blocking a brute-force address within a minute |

Item 1: dependency scanning is the only right pick: the flaw is in a library and published. Static analysis is the tempting trap, but it reads only the team's own code, which the change didn't touch.

Item 2: the pipeline, on every push, blocking the merge, is the only right pick. A stricter pre-commit hook is the tempting trap: it still lives on the laptop. A nightly production scan is too late, and static analysis doesn't look for keys.

Item 3: a workflow calling the firewall's and service desk's APIs is the only right pick. A pipeline stage is the tempting trap: pipelines ship releases, they don't answer alerts. A dashboard needs a person, and a desired-state job would undo the block.
