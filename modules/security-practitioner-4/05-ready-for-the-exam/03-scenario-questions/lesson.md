+++
key = "scenario-questions"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """On his way home on Monday, Ben leaves his work laptop on a train. It holds a spreadsheet of the patients Hollin delivers medicines to at home: names, addresses and medicines. He realises at his stop.

What should Ben do FIRST?"""
hint = "FIRST: which of these can Ben himself do, and which can't wait for anything else?"

[[check.items.options]]
text = "report the loss to Tom straight away"
correct = true
why = "Every other option needs someone to know first, and reporting is the step Ben can take himself, now. FIRST asks for the step that comes before the rest."

[[check.items.options]]
text = "turn on full-disk encryption on every laptop"
why = "It's the best fix for the future, but it can't help a laptop already lost, and it isn't Ben's to do."

[[check.items.options]]
text = "send a remote wipe command to the laptop at once"
why = "Tom may well do this, but only once he knows; Ben can't send it, and it works only if the laptop goes online."

[[check.items.options]]
text = "work out whether the loss must be notified"
why = "Rosa decides that in the days after; it isn't what Ben does at the station."

[[check.items]]
label = "Item 2"
question = """Tom wants a laptop lost in future to expose nothing, whether or not it ever goes online again.

Which control is BEST?"""
hint = "BEST: which option meets the whole goal, including a laptop that never connects again?"

[[check.items.options]]
text = "report the loss to Tom straight away"
why = "Reporting matters for each loss, but doesn't protect the data on the next one."

[[check.items.options]]
text = "turn on full-disk encryption on every laptop"
correct = true
why = "Encryption protects the data on any lost laptop, connected or not, so it meets the whole goal. BEST asks which option meets all of it."

[[check.items.options]]
text = "send a remote wipe command to the laptop at once"
why = "A wipe works only when the laptop goes online, and the goal includes one that never does."

[[check.items.options]]
text = "work out whether the loss must be notified"
why = "That deals with a loss after it happens; it protects nothing."

[[check.items]]
label = "Item 3"
question = """The laptop's disk wasn't encrypted, and it hasn't come online since.

Which question is MOST important for Rosa, the privacy officer, to settle in the next few days?"""
hint = "MOST important for Rosa: which of these is her job, with a clock on it?"

[[check.items.options]]
text = "report the loss to Tom straight away"
why = "Ben has already reported it; it's not Rosa's question now."

[[check.items.options]]
text = "turn on full-disk encryption on every laptop"
why = "Right for the future, and Tom's, but it doesn't settle anything about this loss."

[[check.items.options]]
text = "send a remote wipe command to the laptop at once"
why = "Tom can keep trying, but the laptop hasn't come online, and the wipe isn't Rosa's to decide."

[[check.items.options]]
text = "work out whether the loss must be notified"
correct = true
why = "Patients' names, addresses and medicines, unencrypted, are personal health information out of Larkspur's control, so Rosa must assess whether the loss is a notifiable breach, within the scheme's time limit. MOST ranks the true options for the person and the facts given."

[[check.items]]
label = "Item 4"
question = """On Tuesday morning Lucia's PC shows a ransom note, and its files won't open. Nothing else is affected yet.

Which two steps come FIRST?"""
hint = "two steps that stop it spreading and start the response, without losing anything the investigation needs."

[[check.items.options]]
text = "switch it off at the wall to stop the encryption"
why = "Switching off loses the memory, which may show how it got in."

[[check.items.options]]
text = "restore its files from last night's backup"
why = "Restoring is recovery, after the cause is removed; done now, the files could be encrypted again."

[[check.items.options]]
text = "pull its network cable, leaving it switched on"
correct = true
why = "Cutting it off the network stops the spread, and leaving it on keeps its memory for the investigation (Incidents and investigations)."

[[check.items.options]]
text = "report it to Tom, who leads incident response"
correct = true
why = "Telling the incident lead starts the response; nobody handles ransomware alone."
+++
# Reading scenario questions

## Concept

Security basics' **Read the question** taught you the key words, to use only the facts given and to strike out what's plainly wrong. Here most items say "given a scenario", and every option left is a step a practitioner might really take, so the key word does more work:

- **FIRST**: the step the rest depend on, which you can take now, at your own level.
- **BEST**: the option that meets the **whole** goal stated, not just part of it.
- **MOST** (likely, important, effective): rank the true options for the person and facts given.
- **LEAST**: the one that helps least, or is least likely; read it twice, as it flips the question.

The same options can come back under another key word, with another right answer.

Some items ask you to **choose two**; whether SY0-801 uses them is unverified, so check [comptia.org](https://www.comptia.org) before you book.

## Example

A sports club's treasurer finds an unknown $50 standing payment leaving its account each month.

- What should she do **FIRST**? Tell the bank and stop the payment: the money keeps going until she does.
- What **BEST** stops it happening again? Two signatures for every new payment, so no one person can set one up.

Same facts, two key words, two right answers.

## Try it

Four questions on one bad week at Larkspur. Items 1 to 3 share the same four options: watch how the key word changes the answer. Pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Four questions, four options each; item 4 has two right options.

| Item | Key word | Right |
|---|---|---|
| 1 | FIRST, for Ben | report the loss to Tom |
| 2 | BEST, for Tom's goal | full-disk encryption on every laptop |
| 3 | MOST important, for Rosa | whether the loss must be notified |
| 4 | FIRST two, ransomware | pull the cable, leave it on; report it to Tom |

Items 1 to 3: the remote wipe is the tempting trap each time. It's true that Tom may send one, but it isn't Ben's step, it can't stop a laptop that never connects, and it isn't Rosa's decision. Each key word picks a different true option: FIRST is the step that comes before the rest, BEST meets the whole goal, and MOST ranks for the person named.

Item 4: cut the PC off the network, leaving it on to keep its memory, and tell the incident lead. Switching it off loses evidence, and restoring now is recovery, before the cause is gone.
