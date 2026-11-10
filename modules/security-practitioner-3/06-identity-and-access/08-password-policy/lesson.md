+++
key = "password-policy"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hugo is drafting the password policy for Larkspur's staff accounts that still sign in with a password alone, until MFA reaches them. Each of the four drafts gets something right.

Which draft matches current guidance best?"""
hint = "check each draft against all three of length, the breached-password check and when a password must change."

[[check.items.options]]
text = "at least 15 characters, any characters allowed, a forced change every 60 days"
why = "The length is right, but forced changes on a timer push people to predictable tweaks (`Harbour-Crane-58` becomes `-59`). Change on evidence of compromise instead."

[[check.items.options]]
text = "checked against breached lists, 8 or more characters with a symbol and a digit"
why = "The breached-list check is right, but 8 characters is too short for a password used alone, and symbol and digit rules make people predictable."

[[check.items.options]]
text = "at least 12 characters, no reuse of the last 24, minimum age 1 day, 90-day expiry"
why = "These are the classic rules the exam still names, but the 90-day expiry is no longer advised, and a history rule does nothing against a password leaked from another site."

[[check.items.options]]
text = "at least 15 characters, checked against breached lists, changed on compromise"
correct = true
why = "Length, a breached-password check and change only on evidence of compromise: that's current guidance for a password used alone."

[[check.items]]
label = "Item 2"
question = """Larkspur's compromised credential monitoring reports that Nadia's work address and her current Larkspur password appear together in data stolen from another website. The password is 18 characters long and was set three weeks ago.

What should happen now?"""
hint = "the length of a password doesn't help once an attacker has it written down."

[[check.items.options]]
text = "force a new password for Nadia today, and look over her recent sign-ins"
correct = true
why = "This is the evidence of compromise that current guidance says should trigger a change. Her recent sign-ins show whether someone used it already."

[[check.items.options]]
text = "leave it until her next scheduled change, as it's long and recently set"
why = "Length protects against guessing. The attacker isn't guessing: the password is in the stolen data."

[[check.items.options]]
text = "make every member of staff choose a new password before the end of today"
why = "Only Nadia's password is in the data. A company-wide change costs everyone time and pushes people towards weaker choices, while the real fix is one account."

[[check.items.options]]
text = "add a symbol rule, so that Nadia's next password is harder to guess"
why = "Nobody needs to guess: the password is known. And a symbol rule makes passwords more predictable, not less."

[[check.items]]
label = "Item 3"
question = """Larkspur's old booking system remembers each user's last 10 passwords and refuses any of them. After a forced change, Kenji's password history shows 11 changes in two minutes, ending with the one he started on.

Which setting would have stopped him?"""
hint = "a longer history only means more changes in a row. What stops changes in a row?"

[[check.items.options]]
text = "a history of the last 24 passwords instead of 10, so more are refused"
why = "He'd make 25 changes in a row instead of 11. A longer list only makes the loop longer."

[[check.items.options]]
text = "a minimum password age of one day before it can be changed again"
correct = true
why = "Minimum age stops changes in quick succession, so the history rule can work. Better still, current guidance drops the forced change that made him want to loop back."

[[check.items.options]]
text = "a complexity rule requiring at least one symbol in each new password"
why = "He can add a symbol to each step of the loop and still finish on his old password."

[[check.items.options]]
text = "an expiry every 30 days instead of every 90, so it changes more often"
why = "More forced changes give him more reasons to loop back, not fewer."
+++
# Password policy

## Concept

Current guidance (NIST SP 800-63B) has changed the old rules the exam still names:

- **Length** matters most: at least 15 characters for a password used alone (8 alongside MFA), and long passphrases allowed.
- **Complexity** rules (a capital, a digit, a symbol) are out: people meet them predictably.
- **Expiration**, forced changes every 90 days, is out: change a password when there's evidence it's compromised.
- **Reuse**: refuse known **breached** and common passwords, which catches one leaked from another site. A history of recent passwords is the older rule.
- **Minimum age** stops someone cycling through changes back to an old password. It only matters alongside forced changes and a history rule, which current guidance drops.

**Compromised credential monitoring** watches breach data for your users' passwords and forces a change when one turns up. **Passkeys** remove the password (**passwordless**). Policy reports and account audits show whether the rules apply.

## Example

A community radio station's volunteers used to change passwords every month. They went from `Studio2026!` to `Studio2026@`, then `Studio2027!`. The station dropped the monthly change, asked for passphrases of four or more words, and now checks each new one against a breached-password list. One volunteer's choice, `on-air-on-air`, is refused: four words, but it's in that list.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Four drafts of a password policy |
| 2 | A password found in stolen data |
| 3 | 11 changes in two minutes |

Item 1: at least 15 characters, checked against breached lists, changed on compromise. A password manager (Security basics' **Strong passwords**) is what makes 15 or more unique characters for every account practical. Each wrong draft is partly right: length with a 60-day change, a breached-list check with 8 characters and composition rules, and the classic history, minimum age and 90-day expiry.

Item 2: force a new password for Nadia now and check her sign-ins. Waiting because the password is long is the tempting trap: length doesn't help once it's stolen. A company-wide change and a symbol rule miss the point.

Item 3: a minimum password age. A longer history is the tempting trap: he'd just loop 25 times. Complexity and shorter expiry don't stop the loop, and shorter expiry makes it more tempting.
