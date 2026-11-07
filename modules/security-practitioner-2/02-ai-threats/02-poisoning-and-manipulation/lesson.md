+++
key = "poisoning-and-manipulation"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Larkspur's mail filter is an AI model that scores each email. It retrains every Sunday on the emails staff mark as spam or not spam.

On Wednesday a phishing email reaches 40 staff. The filter's log shows the same sender tried 60 versions since Monday, each with a few letters swapped for lookalikes, until one scored under the block line. Nobody marked any of them.

What kind of attack is this?"""
hint = "when could the filter last have learnt anything new, and from whose marks?"

[[check.items.options]]
text = "poisoning: the 60 versions taught the filter to let it in"
why = "The filter learns only on Sundays, from staff's marks, and nobody marked these. It hasn't learnt anything since Monday."

[[check.items.options]]
text = "evasion: the sender reworked one email until it got past"
correct = true
why = "The filter didn't change; the email did, 60 times, until the model misjudged it."

[[check.items.options]]
text = "model manipulation: someone changed the filter's weights"

[[check.items.options]]
text = "a backdoor in the filter that fires on lookalike letters"
why = "A backdoor would let the first version through. It took 60 tries to find one the filter misjudged."

[[check.items]]
label = "Item 2"
question = """Sam needs a model that spots damaged parcels in the dock cameras' pictures. He downloads one from a public model hub, where it's posted under its publisher's name.

Its file's hash doesn't match the hash on the publisher's own site. It passes every damaged parcel that carries a small green sticker, while the publisher's own copy flags the same parcels.

What kind of attack is this?"""
hint = "compare Sam's copy with the publisher's: which one behaves differently, and why?"

[[check.items.options]]
text = "poisoning: the sticker was in the publisher's training images"
why = "Then the publisher's own copy would pass those parcels too. It flags them."

[[check.items.options]]
text = "evasion: the sticker slips damaged parcels past the model"
why = "The same sticker doesn't fool the publisher's copy, so the input isn't the whole story: Sam's copy is different."

[[check.items.options]]
text = "poisoning: someone retrained Sam's copy on stickered parcels"
why = "Changing his copy, by any means, is manipulation of the model he runs: Sam never trained it, and only his copy is different."

[[check.items.options]]
text = "model manipulation: Sam's copy was tampered with"
correct = true
why = "Its hash differs and only this copy has the blind spot: a tampered model with a backdoor, from a source posing as the publisher."
+++
# Poisoning and manipulation

## Concept

Three attacks on what a model has learnt, or on what it judges. Ask what the attacker changed.

- **Poisoning**: bad examples added to the training or tuning data, so the model learns the wrong lesson. Anyone who can add to that data, by posting reviews or marking emails, may be able to poison it.
- **Model manipulation**: the model itself is changed: tampered weights, a hidden **backdoor** that fires on a trigger (planted in the weights, or by poisoning the data it learns from), or a copy from an untrusted source posing as the real one.
- **Evasion**: the model stays as it is; the attacker reworks an input, such as a file or an email, until the model misjudges it.

Defences follow from each: know where training data comes from, download models from their publisher and compare the published hash, and test a model with known bad samples.

## Example

A sports club's site suggests volunteer coaches for new teams, using a model trained on members' star ratings. One coach's friends make 50 accounts and rate him five stars every week. At the next retraining the model suggests him for every team.

What changed was the data it learnt from: **poisoning**.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Telling evasion from poisoning (the filter hasn't retrained, and nobody marked the versions) |
| 2 | Telling model manipulation from poisoning and evasion (the hash differs, and only Sam's copy has the blind spot) |

Item 1: evasion is the only right pick; poisoning is the tempting trap (the filter does retrain, but only on Sundays, from staff's marks); a backdoor would have let the first version through. Item 2: model manipulation is the only right pick; poisoning fails because the publisher's own copy, trained on the same data, flags the parcels, and evasion fails for the same reason: the sticker fools only the tampered copy. Retraining Sam's copy on stickered parcels fails as an answer too: changing the copy he runs, by any means, is manipulation of that model.
