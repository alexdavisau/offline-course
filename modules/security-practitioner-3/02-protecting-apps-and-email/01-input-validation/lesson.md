+++
key = "input-validation"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Ana's team is adding a parcel lookup to the tracking API. A parcel reference is always `LK` and a hyphen followed by six digits. The tracking page checks the format in the browser before it sends anything, but the handheld scanners and two partners' systems call the API directly.

What should the API do with each reference it receives?"""
hint = "which of these still works when a request never passed through the tracking page?"

[[check.items.options]]
text = "compare it with the exact reference pattern, and refuse anything else"
correct = true
why = "An allow list on the server describes the only shape a good reference has, so every caller is held to it, and anything else, an attack included, never reaches the lookup."

[[check.items.options]]
text = "nothing more, once the page's check is copied into the scanner app and the partners' systems"
why = "Every copy runs on a device someone else controls, so an attacker simply sends a request without it. Checks outside the server only help honest users."

[[check.items.options]]
text = "remove quotes, semicolons and double hyphens from it before the lookup"
why = "That's a block list: it stops only the tricks someone thought to list, and attackers have plenty of others."

[[check.items.options]]
text = "put a backslash before every quote in it, then add it to the SQL text"
why = "Escaping by hand is fragile: one missed character set or code path and the injection is back. A pattern check plus a parameterised query doesn't depend on catching every trick."

[[check.items]]
label = "Item 2"
question = """Customers can add a delivery note of up to 200 characters when they book, such as:

> Leave with Mrs O'Brien at no. 12 — please don't ring (baby asleep)!

The note is saved in the booking database and shown to drivers in their app. Which treatment fits the note best?"""
hint = "would Mrs O'Brien's note survive each of these?"

[[check.items.options]]
text = "allow only letters, digits and spaces, and refuse any note with anything else"
why = "Free text can't be pinned to a tight pattern: this refuses the apostrophe, the dash and the brackets in an honest note."

[[check.items.options]]
text = "strip quotes and angle brackets out of each note before it's saved to the database"
why = "A block list again: it mangles O'Brien and still misses tricks nobody listed."

[[check.items.options]]
text = "a length limit, a parameterised query to save it, and escaping when it's shown"
correct = true
why = "The limit caps what can arrive, the parameterised query keeps the note as data in the database, and escaping on display stops the drivers' app treating it as code, all without changing what the customer wrote."

[[check.items.options]]
text = "the same checks in the customer's browser, so a harmful note never leaves it"
why = "An attacker skips the browser and sends the note straight to the server."
+++
# Input validation

## Concept

**Input validation** checks every value an app receives before using it. It must happen **on the server**: a browser check helps honest users fix typos, but attackers send requests straight to the server.

Two ways to decide what's valid:

- an **allow list** describes what a good value looks like (a postcode is four digits) and refuses everything else;
- a **block list** removes or refuses known bad characters, such as quotes. It misses every trick nobody listed, and it breaks honest values.

Escaping quotes by hand in SQL text is fragile too.

Some input, such as free text, can't be pinned to a tight pattern. There, limit its length and keep it as data: **parameterised queries** (part 2's **Injection**) store it safely, and **escaping** it when it's shown (writing `<` as `&lt;` in a page) stops it running as code.

## Example

A dental practice's booking form asks for a patient number of ten digits. Its server once removed `'` and `;` from the field: a block list. A tester typed `1234567890 UNION SELECT name FROM patients`, which has neither, and it reached the database.

The fix was an allow list on the server: exactly ten digits and nothing else. The tester's text **is refused**, whatever trick it uses.

## Try it

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Validating a fixed-format reference that several systems send |
| 2 | Handling free text that no tight pattern fits |

Item 1: comparing the reference with the exact pattern, on the server, is the only right pick. Copying the browser check into each client is the tempting trap (each copy runs on a device an attacker controls); removing characters is a block list; escaping by hand is fragile.

Item 2: a length limit, a parameterised query and escaping on display is the only right pick. A letters-and-digits allow list is the tempting trap (right for references, wrong for free text); stripping characters is a block list; browser checks are skipped.
