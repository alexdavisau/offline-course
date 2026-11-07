+++
key = "injection"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Four requests from last night's tracking-site log. Which one is an injection attempt?"""
hint = "a quote alone is part of many names. What comes straight after each quote?"

[[check.items.options]]
text = "`GET /search?name=O%27Brien`"
why = "%27 is a quote, but a letter follows it: O'Brien is a customer's name, not SQL."

[[check.items.options]]
text = "`GET /book?street=12%20Union%20St`"
why = "Union here is a street's name, and no SELECT follows it."

[[check.items.options]]
text = "`GET /login?next=%2Ftrack%3Fid%3D7`"

[[check.items.options]]
text = "`GET /track?id=LK-2041%27--`"
correct = true
why = "%27 is a quote and -- turns the rest of the query into a comment: the input closes the app's text and silences what follows."
+++
# Injection

## Concept

In an **injection** attack, input is treated as code. **SQL injection** closes the app's text with a quote, then adds SQL of its own: `' OR 1=1--` makes a condition always true, and `--` turns the rest of the query into a comment. `UNION SELECT` adds a second query's rows to the page. **Command injection** adds a shell command after `;` or `|`.

In a web log, input arrives **URL-encoded**: `%27` is a quote, `%20` or `+` a space, `%3D` an `=`, `%3B` a `;`, `%2F` a `/`.

Common tells: a quote followed straight away by a space or `--`, or `UNION` and `SELECT` side by side, in any capitals and spellings. A quote inside a word isn't one on its own: `D%27Arcy` is a surname.

The fix is in the code: **parameterised queries** pass input as data, never as part of the query.

## Example

A bakery's order site logs this request:

```
/cake?id=7+UNION+SELECT+pin+FROM+staff
```

Decoded, the id is `7 UNION SELECT pin FROM staff`: a second query bolted on to read the staff table. That's an **injection** attempt.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. `/track?id=LK-2041%27--` is the only right pick: `%27` is a quote, and `--` straight after it comments out the rest of the query. O'Brien is the tempting trap (it holds `%27`, but a letter follows the quote: it's a name). The Union Street booking fails: `Union` is a street, with no `SELECT` beside it. The login redirect fails: `%2F`, `%3F` and `%3D` are an encoded `/`, `?` and `=`, which make an ordinary address.
