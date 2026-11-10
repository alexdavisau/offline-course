+++
key = "traversal-and-forgery"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """The tracking site lets drivers attach a delivery photo by pasting a link: the site fetches the picture from that link and saves it. Last night, this request from `203.0.113.58` left a list of staff accounts saved as a delivery photo:

```
POST /pod/attach
link=http://localhost:9000/admin/users
```

Port 9000 is the site's admin page, which only answers the machine the site runs on. Which attack is this?"""
hint = "who sent the request to the admin page: the attacker, a signed-in victim's browser, or the site itself?"

[[check.items.options]]
text = "server-side request forgery (SSRF)"
correct = true
why = "The attacker gave the server an address, and the server fetched it: a request from itself, to a page only it may reach."

[[check.items.options]]
text = "cross-site request forgery (CSRF)"
why = "CSRF borrows a signed-in person's browser. Here no browser fetched the admin page: the server did, because the link told it to."

[[check.items.options]]
text = "directory traversal, climbing out of the photos folder"
why = "There's no ../ in the request: it doesn't climb folders, it names a whole other address for the server to visit."

[[check.items.options]]
text = "a replay of a request the server made earlier"
why = "A replay re-sends a captured request. This one was written fresh, with an address the attacker chose."
+++
# Traversal and forgery

## Concept

**Directory traversal** climbs out of the folder a site meant to serve: `../` means the folder above, so `/docs/../../etc/passwd` reaches a system file. Encoded, it's `%2e%2e%2f`, in any mix and capitals.

**Forgery** makes someone else send a request:

- **Cross-site request forgery (CSRF)**: a page on another site makes a signed-in person's browser send a request, which arrives with their session.
- **Server-side request forgery (SSRF)**: the attacker hands the server an address, and the server sends that request itself, reaching pages only it may.

A **buffer overflow** sends input far longer than the program expects, spilling into the memory beside it. A **replay** re-sends a captured valid request, such as one that approves a payment.

## Example

A council's site changes a resident's email with one form. A page elsewhere holds a hidden copy of that form, filled in with the attacker's address. A signed-in resident visits it; their browser posts the form, with their session: that's **CSRF**.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Server-side request forgery is the only right pick: the link made the server send a request to itself, reaching the admin page that trusts only the server. Cross-site request forgery is the tempting trap (both are forgery, but CSRF works through a signed-in person's browser). Directory traversal fails: there's no `../`. Replay fails: the request wasn't captured and re-sent.
