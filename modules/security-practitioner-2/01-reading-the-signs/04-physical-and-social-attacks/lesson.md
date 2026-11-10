+++
key = "physical-and-social-attacks"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Kenji, Larkspur's finance officer, gets a video call from an account called "Margaret Osei". It's her face and her voice, asking him to pay a new supplier $48,000 before the bank closes. Her lips run slightly behind her words, and when he asks her to turn towards the window, she says her camera is stuck. Margaret was on a plane at the time.

What kind of attack is this?"""
hint = "whaling is decided by who is targeted. Who was the target here?"

[[check.items.options]]
text = "whaling, since it imitates the managing director"
why = "Whaling targets a senior executive. Here the executive was imitated, and the target was Kenji."

[[check.items.options]]
text = "a deepfake: an AI-made copy of her face and voice"
correct = true
why = "The lagging lips and the face that can't turn are a synthetic copy's tells, and the real Margaret was in the air: a deepfake."

[[check.items.options]]
text = "vishing, since the request came in a call, not an email"
why = "It came in a call, but the call showed a copy of a real person's face and voice. Deepfake names that exactly; vishing is any scam phone call."

[[check.items.options]]
text = "spear phishing, since it was aimed at him with real names"
+++
# Physical and social attacks

## Concept

Security basics covered phishing, smishing, vishing, impersonation and tailgating. The objectives add:

- **shoulder surfing**: reading a screen or PIN over someone's shoulder;
- **skimming**: a hidden reader copying cards at a terminal or door reader;
- **forced entry**: breaking a door, window or lock;
- **spear phishing**: aimed at one person or team, using real names and details;
- **whaling**: spear phishing aimed at a senior executive. The target decides it, not whoever is imitated;
- **quishing**: phishing through a QR code, such as a sticker over a real one;
- **deepfake**: AI-made video or voice of a real person. Tells: lips out of time with the words, a face that won't turn, odd lighting, pressure to act now.

Name the most exact term the facts support. Against all of them: check through a channel you already trust, such as calling back on a known number.

## Example

A council car park's pay machines have new QR code stickers over the printed ones. Scanning one opens a look-alike payment page.

Phishing through a QR code: that's **quishing**.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The deepfake is the only right pick: the lagging lips and the face that can't turn are a synthetic copy's tells, and Margaret was on a plane. Whaling is the tempting trap (the managing director was imitated, but whaling is about who is targeted, and Kenji is the finance officer). Vishing fails: it was a call, but a call showing a copy of a real person's face and voice is exactly what deepfake names. Spear phishing fails for the same reason: the attack was aimed at Kenji, but the copied face and voice are what set it apart.
