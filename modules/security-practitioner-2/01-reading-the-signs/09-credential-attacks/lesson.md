+++
key = "credential-attacks"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Sam prints the sign-in log for the account `nkovac` on Sunday night. Every line came from `198.51.100.40`, an address Nadia Kovac has never used:

```
22:41:07 password ok
22:41:08 push sent to phone
22:41:38 push denied
22:42:10 push sent to phone
22:42:40 push denied
22:43:15 push sent to phone
22:43:45 push denied
22:49:02 push sent to phone
22:49:09 push approved
```

Which attack is this?"""
hint = "the password was right first time. What was the attacker still trying to get past?"

[[check.items.options]]
text = "brute force on nkovac's password"
why = "Brute force means many password guesses. Here the password worked first time; it's the phone's approval the attacker kept asking for."

[[check.items.options]]
text = "MFA push fatigue, a way round the second step"
correct = true
why = "With the password known, the attacker sent push after push until a tired Nadia approved one: push fatigue, a way round MFA."

[[check.items.options]]
text = "password spraying from 198.51.100.40"
why = "Spraying tries a few passwords against many accounts. This log is one account, with one password tried once."

[[check.items.options]]
text = "user enumeration, from the replies to each push"
why = "Enumeration learns which accounts exist from different replies. The attacker already had the account and its password."
+++
# Credential attacks

## Concept

- **Brute force**: many password guesses against one account.
- **Password spraying**: a few common passwords against many accounts, each tried rarely, so no single account locks.
- **User enumeration**: a site that replies differently for unknown accounts tells an attacker which names exist.
- **Credential stuffing**: passwords leaked by one site, tried on another. **Replay**: a captured session token or sign-in, re-sent.
- **MFA bypass**: getting past the second step. **Push fatigue** sends approval request after request until the person taps yes; a **SIM swap** moves their number to the attacker's phone; **token theft** steals the session after sign-in.

## Example

A sports club's booking site logs 300 failed sign-ins for one member in ten minutes, all from one address, each with a different password. That's **brute force**: one account, many guesses.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. MFA push fatigue is the only right pick: the password was right, and the attacker sent pushes until one was approved. Brute force is the tempting trap (many repeated attempts, but at the push, not the password). Spraying fails: it's one account. User enumeration fails: the attacker already knew the account and its password.
