+++
key = "find-hardcoded-secrets"
work_area = "terminal"
editable = ["repo/CHANGES.md", "repo/Makefile", "repo/README.md", "repo/app/__init__.py", "repo/app/booking.py", "repo/app/db.py", "repo/app/errors.py", "repo/app/main.py", "repo/app/notify.py", "repo/app/routes.py", "repo/app/tracking.py", "repo/config/logging.ini", "repo/config/settings.py", "repo/docs/api.md", "repo/docs/setup.md", "repo/requirements.txt", "repo/scripts/backup.sh", "repo/scripts/deploy.sh", "repo/scripts/seed_data.py", "repo/tests/test_booking.py", "repo/tests/test_keys.py", "repo/tests/test_tracking.py", "repo/web/static/style.css", "repo/web/static/track.js", "repo/web/templates/track.html"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10
+++
# Find hardcoded secrets

## Concept

A secret typed into code has a **shape**, so you can search for the shape with the grep you know. `-r` searches a folder and every folder below it, `-l` prints each matching file's path once, and `-E` reads extended patterns: `|`, `( )` and counts such as `{4}`.

```
$ grep -rlE 'tok_[0-9a-f]{8}' src
```

lists the files under `src` holding `tok_` and 8 hex digits.

Use classes every grep reads the same way, on Linux and on a Mac: `[A-Za-z0-9]` for a letter or digit, `[[:space:]]` for a space or a tab. `\d`, `\w` and `\s` aren't portable: GNU grep and macOS's grep treat them differently.

Mind the edges. `{8}` won't match 7 characters, but `+` and `{7,}` will. A class without `A-Z` misses capitals. And a word alone isn't a secret: `password` can be followed by a lookup instead of a value.

## Example

A dental practice's scripts, searched for `apikey=` and 16 letters or digits:

```
$ grep -rlE 'apikey=[A-Za-z0-9]{16}' scripts
scripts/sms/send.py
scripts/backup.sh
```

Your prompt and paths will look different.

## Try it

Your work folder holds `repo/`, the tracking app's code: 25 files in folders. Find every file with a secret written into it:

- a Larkspur key: `lsk_live_` or `lsk_test_`, then exactly 24 letters or digits;
- a written-in password: `password`, then `=`, then a double quote, with or without spaces or tabs round the `=` (`password = "…"` and `password="…"` both count).

Some files mention keys or passwords without leaking one: leave them out.

1. Save your pattern, on one line, in `pattern.txt`, for example with `echo '…' > pattern.txt`. Teams keep scan patterns in a file so every scan uses the same ones, and the check tries yours on code you haven't seen too.
2. Save the paths of the matching files, one per line, in `leaks.txt`:

```
grep -rlE "$(cat pattern.txt)" repo > leaks.txt
```

Press **Check** when both files are saved. Press **Reset** to start again.

## Hint

If a file you think is safe is listed, look at what follows the match in it: a key has exactly 24 letters or digits, and a written-in password has a quote straight after the `=` and its spaces.

## Check

Two things are checked. `pattern.txt` must hold one line, a pattern for grep -E, which the check tries on lines and on a folder of code the learner never sees (`check-data/repo`: other keys, a password with tabs round the `=`, a password name with a prefix, a key with no quote after it, and its own decoys), so a pattern that only fits this repo fails: one that matches a 23-character near miss (`+`, `{23,}`), the prefix with no key (`*`), `password = os.environ[...]` (no quote), or that misses a key with capitals (`[a-z0-9]`), an `lsk_test_` key, a password with no spaces or one with tabs round the `=`. `\d`, `\w` or `\s` in it fail as not portable, and so do quotes saved round it. `leaks.txt` must list the five files that leak (`app/notify.py`, `config/settings.py`, `scripts/deploy.sh`, `scripts/seed_data.py` and `web/static/track.js`), in any order, each once, with `repo/`, `./repo/` or `./` in front allowed, and none of the three decoys (`scripts/backup.sh`, a comment naming `lsk_live_` with no key; `tests/test_keys.py`, a key one character short; `app/db.py`, `password = os.environ["DB_PASSWORD"]`). Lines of matching text instead of paths (no `-l`) fail with their own message.
