+++
key = "find-the-injection"
work_area = "terminal"
editable = ["access.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10
+++
# Find the injection

## Concept

An attack can be spelt several ways, so list every spelling in a group with `|`: `(<|%3c)` matches `<` or its encoded form. Add **`-i`**, since an encoding can be written `%3C` or `%3c`, and SQL words come in any capitals.

`+` means "one or more" in a pattern, so a real plus sign is written `\+`.

```
$ grep -iE '(<|%3c)script' web.log
```

finds `<script`, `<SCRIPT` and `%3Cscript` alike. Pipe it to `cut -d ' ' -f 1 | sort -u` for each sender's address, once.

A long pattern is easier kept in a file, the way teams keep scan patterns, and used with `"$(cat pattern.txt)"`, which puts the file's text into the command. A pattern holding `'` is saved with `echo` in double quotes, or the quote would end it.

## Example

A library's site log, searched for `<script` in either form:

```
$ echo '(<|%3c)script' > pattern.txt
$ grep -iE "$(cat pattern.txt)" web.log | cut -d ' ' -f 1 | sort -u
198.51.100.9
203.0.113.200
```

Your prompt and paths will look different.

## Try it

`access.log` is last night's tracking-site log, about 600 requests. Each line starts with the address that sent it. For this log, count a request as an injection attempt, using **Injection**'s tells, when it holds:

- a quote (`'` or `%27`) followed straight away by a space (a space, `+` or `%20`) or by `--`; or
- `union` and `select` joined by one space (a space, `+` or `%20`), in any capitals.

Some requests hold a quote, `union`, `select` or `--` without being an attack: leave them out.

1. Save your pattern, for `grep -iE`, on one line in `pattern.txt`. The check tries it on requests you haven't seen too.
2. Save each address that sent an injection attempt, once each, one per line, in `sqli.txt`.

Press **Check** when both files are saved. Press **Reset** to start again.

## Hint

If an address is missing, look for the spellings your pattern or your grep doesn't accept: `%27`, `+`, `%20` and capitals all appear in the log. If a customer is listed, look at what comes straight after their quote.

## Check

Two things are checked. `pattern.txt` must hold one line, a pattern for `grep -iE`, which the check tries on probe requests and on another night's log the learner never sees (`check-data/access.log`), so a pattern that only fits this log fails. It must match a quote, plain or `%27`, followed by a space (plain, `+` or `%20`) or by `--`, and `union select` joined by any of the three spaces; and it must not match the decoys: `O%27Brien` and `O'Brien` (a name), `Ben%27s%20Bakery`, `12%20Union%20St` (union alone), `4+Union+Rd&action=select` (union and select far apart, which `.*` catches), `topic=select+a+slot` (select alone) and `LK--204118` (`--` with no quote). An unescaped `+`, `\d`, `\w` or `\s`, and quotes saved round the pattern, fail with their own messages.

`sqli.txt` must list the four addresses that sent an injection attempt (`203.0.113.41`, encoded quotes; `198.51.100.17`, `union+select` in small letters only; `203.0.113.88`, a real quote and spaces; `198.51.100.62`, `UNION%20SELECT` and `UnIoN%20SeLeCt` only), in any order, each once. A missing small-letter or capitals address (grep without `-i`), the plain-form address, a decoy's address, the traversal address `203.0.113.150`, a repeated address (no `sort -u`) and whole lines (no `cut`) each fail with their own message.
