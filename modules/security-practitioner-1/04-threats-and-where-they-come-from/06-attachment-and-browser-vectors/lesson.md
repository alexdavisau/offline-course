+++
key = "attachment-and-browser-vectors"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Kenji signs in to payroll each morning with his password and a code from his phone. Malware on his home PC, where he sometimes works, copies his browser's payroll session cookie. That afternoon an attacker loads the cookie into their own browser and goes straight into payroll. No code is asked for, and Kenji's phone never buzzes.

Why didn't multi-factor authentication stop it?"""
hint = "MFA runs at sign-in. What does the cookie tell payroll about that?"

[[check.items.options]]
text = "the cookie shows a session that has already passed MFA"
correct = true
why = "After Kenji signed in, code and all, payroll gave his browser a token that says so. Whoever presents it is treated as Kenji, signed in, so no new sign-in or code is asked for."

[[check.items.options]]
text = "the cookie holds Kenji's password and code, which were replayed"
why = "A session cookie holds neither. It's a token standing for a sign-in that already happened, which is why it skips the code."

[[check.items.options]]
text = "MFA codes stay valid all day, so his code was reused"

[[check.items.options]]
text = "the attacker must have cloned Kenji's phone"
+++
# Attachment and browser vectors

## Concept

**Attachments** carry code inside a document:

- **macros**: small programs in Office files, run once you allow them;
- **RTF** (rich text) files, whose embedded objects can exploit the program that opens them;
- **PDF** files with embedded scripts, links or exploits for the reader.

**Browser** vectors:

- **extensions**, which read every page;
- **JavaScript**: a compromised page's script runs in your browser;
- **password manager autofill**: it matches the saved site, so it won't fill a look-alike domain, but a hacked page on the real site can hide a form for it to fill;
- **cookies** and **session tokens**: once you sign in, MFA included, the site gives your browser a token meaning "already signed in". Anyone who copies it (malware, or a fake sign-in page relaying everything) is treated as you.

Short sessions, tokens tied to one device and asking again before risky actions limit the damage.

## Example

A dental practice's receptionist opens an emailed "invoice" in Word and clicks **Enable content**. A macro inside runs and downloads malware.

The route in was the attachment's **macro**.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The cookie standing for a session that already passed MFA is the only right pick. The cookie holding the password and code is the tempting trap (a session token holds neither; it stands for the finished sign-in). Codes from an authenticator app last seconds, not all day, and the attacker never needed Kenji's phone.
