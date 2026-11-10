+++
key = "code-weaknesses"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Ana finds this in the tracking site's sign-in code:

```
check the password against the store
if the store can't be reached:
    sign the customer in anyway
```

The comment beside it says: "so customers aren't locked out during an outage". Which describes the weakness and its fix?"""
hint = "what does the code do when something goes wrong, and what should it do instead?"

[[check.items.options]]
text = "a hardcoded secret: move the store's password into the environment"
why = "No secret is written into this code. The problem is what it does when the check can't run."

[[check.items.options]]
text = "an availability fault: add a standby password store for outages"
why = "A standby store makes outages rarer, but when both are down the code still lets everyone in. The error handling itself must change."

[[check.items.options]]
text = "unsafe exception handling: refuse sign-in while the store is down"
correct = true
why = "When the check fails, the code carries on as if it had passed: it fails open. Handling the error safely means failing closed, refusing the sign-in and logging it."

[[check.items.options]]
text = "a race condition: check the password and sign in as one single step"
+++
# Weaknesses in code

## Concept

The exam objectives name two weaknesses in code:

- **Hardcoded secrets**: a password, key or token typed into the code or its config. Anyone who can read the code, now or later, holds the secret. Keep secrets in a secrets manager or environment variables, read when the program starts.
- **Unsafe exception handling**: an **exception** is an error the program meets while running. Handled unsafely, the program shows the raw error to the user, such as a **stack trace** (the functions running when it failed, with file paths and server names): a map for an attacker. Or it catches the error and carries on as if nothing happened, skipping a check: it **fails open**.

Handle errors safely: log the details where only staff can read them, show users a plain message with a reference number, and **fail closed**: when a security check can't run, refuse.

## Example

A bakery's order page crashes on a mistyped date and shows customers:

```
ValueError: bad date '31/02'
  File "/srv/orders/app.py", line 88
  db=db1.bakery.example user=shop
```

That's unsafe exception handling: the page hands out file paths, a server name and an account. The fix is to log the error and show "Sorry, something went wrong (ref 4821)".

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Unsafe exception handling with "refuse sign-in" is the only right pick: when the check can't run, the code signs the customer in anyway, so it fails open; failing closed is the fix. A standby store is the tempting trap (outages get rarer, but the code still fails open when they happen). A hardcoded secret fails: no secret is in the code. A race condition fails: nothing changes between a check and its use; the check never runs at all.
