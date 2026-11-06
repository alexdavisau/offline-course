+++
key = "identity-and-cloud-surfaces"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Ana's team pushes the tracking app's code to a public repository by mistake. Forty minutes later Sam spots it and makes the repository private again. The code held a live Larkspur key and the reporting database's password.

What must happen next?"""
hint = "making the repository private stops new readers. What about anyone who read or copied it in those forty minutes?"

[[check.items.options]]
text = "rotate the key and the password, as copies may already exist"
correct = true
why = "Once a secret has been public, assume someone has it. Replacing it and cancelling the old one is the only step that makes every copy useless."

[[check.items.options]]
text = "rewrite the repository's history so the commit holding the secrets is gone"
why = "That cleans Larkspur's own copy, but anyone who cloned or scraped the code in those forty minutes still holds working secrets."

[[check.items.options]]
text = "nothing more: forty minutes is too short for anyone to have noticed"

[[check.items.options]]
text = "move both secrets into environment variables from now on"
why = "Good practice for the future, but the secrets already published still work until they're replaced."
+++
# Identity and cloud surfaces

## Concept

Some weaknesses lie in how things are set up and who can get in:

- **identity providers** (IdPs) give one sign-in for many apps. Convenient, and a single target: take over the IdP, or an admin account on it, and every app trusts you;
- **misconfiguration**: a setting left wrong, such as a default password or an open admin page;
- **public object storage**: cloud storage buckets set to public read, open to anyone with the address;
- **public repositories**: code shared openly, where a secret committed once stays in the history, and automated scanners may copy it within minutes;
- **unmanaged or stale credentials**: accounts and keys nobody owns, or that outlived their purpose, such as a leaver's account.

Once a secret has been public, treat it as known and **rotate** it: issue a new one and cancel the old. Hiding it again doesn't recall copies.

## Example

During a move to new storage, a library's bucket of scanned membership forms is left set to public read for a day. Someone notices and makes it private.

That was a **misconfiguration** exposing **public object storage**, and private again doesn't undo any downloads, so the library checks the bucket's access log to see who fetched the forms, and whose details it must tell.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Rotating the key and the password is the only right pick: anything public for forty minutes may have been copied, and only replacing the secrets makes every copy useless. Rewriting the history is the tempting trap (it cleans Larkspur's copy, not anyone else's). Doing nothing fails: scanners can find a public secret within minutes. Environment variables fail as the answer: good for the future, but the published secrets still work.
