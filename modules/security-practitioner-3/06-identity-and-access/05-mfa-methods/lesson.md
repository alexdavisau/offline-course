+++
key = "mfa-methods"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Joy gets an email linking to a page that looks exactly like Larkspur's sign-in. It's a relay: whatever she types there, the attacker types into the real sign-in page a second later, so he's in as soon as she is.

Which of these second factors would still keep him out?"""
hint = "anything Joy can read and type, she can type into the wrong page. Which method never gives her anything to type?"

[[check.items.options]]
text = "a six-digit code from the authenticator app on her phone"
why = "She types the code into the fake page, and the attacker uses it at once, well inside its 30 seconds."

[[check.items.options]]
text = "an eight-digit code from the key-fob hard token on her keyring"
why = "Hardware makes the code, but Joy still reads it and types it, so the relay passes it on just the same."

[[check.items.options]]
text = "a code sent by SMS to the phone in Joy's bag"
why = "It arrives on her own phone, and then she types it into the fake page. SMS is also open to SIM swaps."

[[check.items.options]]
text = "a passkey on her laptop, unlocked with her fingerprint"
correct = true
why = "The fingerprint only unlocks it; what matters is that the passkey signs a challenge for the site's real name. On the look-alike page it has nothing to sign that Larkspur would accept, so the relay gets nothing."

[[check.items]]
label = "Item 2"
question = """Kenji's key fob shows a new code each time he presses its button, and the number on its screen stays put while he waits. On Friday he pressed it but didn't use the code. On Monday morning that same code still lets him in.

Which kind of one-time password does the fob make?"""
hint = "would a code made from the time still work three days later?"

[[check.items.options]]
text = "TOTP, since every key fob keeps a clock to make each code from"
why = "A TOTP code changes every 30 seconds whether or not anyone presses anything, so Friday's code would be long gone by Monday."

[[check.items.options]]
text = "HOTP, made from a counter that moves on only with each new code"
correct = true
why = "An HOTP code comes from a counter. Nothing has moved the counter on since Friday, so the server still expects that code."

[[check.items.options]]
text = "a backup code, since it lasted the whole weekend without changing"
why = "Backup codes are printed in advance, each used once; they don't appear on a fob when a button is pressed."

[[check.items.options]]
text = "a soft token, since the fob runs the same app as a phone does"
why = "A key fob is a hard token: a separate device, not an app on a phone."

[[check.items]]
label = "Item 3"
question = """Lucia's only second factor is the authenticator app on her phone. Next month she flies to a conference with that phone. Rosa asks what happens if it's lost or stolen there, on a weekend when the help desk is closed.

What should Lucia set up before she goes?"""
hint = "it has to work without the phone and without the help desk."

[[check.items.options]]
text = "SMS codes to the same phone, as a second way to receive a code"
why = "If the phone is lost, the texts go with it."

[[check.items.options]]
text = "a security question, with an answer only Lucia would know"
why = "A security question is something you know, like the password, so it isn't a second factor of a different kind, and answers can often be found or guessed."

[[check.items.options]]
text = "backup codes, printed in advance and kept away from the phone"
correct = true
why = "Each backup code works once, needs no phone and no help desk, and stays safe as long as it's kept apart from the phone."

[[check.items.options]]
text = "a second authenticator app on the same phone, as a spare"
why = "Both apps are lost with the phone."
+++
# MFA methods

## Concept

**Security basics** showed that factors must differ in kind. The methods, roughly weakest first:

- A **security question** is something you know, like the password: never a second factor.
- **SMS codes**: SIM swaps and look-alike pages both steal them.
- **One-time passwords** (**OTP**) from a **soft token** (an app on a phone) or a **hard token** (a key fob). **HOTP** makes each code from a counter that moves on with each use; **TOTP** makes it from the clock, a new code every 30 seconds.
- **Passkeys** and **security keys** sign a challenge for the real site's name only, so a look-alike page gets nothing it can use: they're **phishing-resistant**. A passkey can replace the password too (**passwordless**).

**Biometrics** usually unlock a device or a passkey rather than cross the network. **Backup codes**, printed once and kept safe, get you in when the phone is lost.

## Example

A bakery's owner gets her login codes by SMS. A caller pretending to be her persuades her phone company to move her number to a new SIM card. Every code now arrives on the caller's phone, and hers shows "no service".

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A relay page passing on what Joy types |
| 2 | A fob code that still works days later |
| 3 | A lost phone with the help desk closed |

Item 1: the passkey, which signs only for the real site. The hard token is the tempting trap: hardware makes the code, but Joy still types it into the fake page. App codes and SMS are relayed the same way.

Item 2: HOTP, made from a counter. TOTP is the tempting trap: a time-based code would have changed thousands of times since Friday. Backup codes are printed in advance, and a fob is a hard token, not an app.

Item 3: backup codes, kept away from the phone. A security question is the tempting trap: it's another thing she knows, not a second factor. SMS and a second app on the same phone are lost with it.
