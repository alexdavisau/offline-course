+++
key = "hmac-a-message"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Proving a message with an HMAC

## Concept

A plain hash proves nothing about who sent a message: anyone who changes it can hash the new text. An **HMAC** mixes a secret **key** into the hash. Only someone holding the key can make the right **tag**, so a matching tag proves the message wasn't changed (**integrity**) and came from a key holder (**authenticity**).

It isn't **non-repudiation**: both sides hold the key, so either could have made the tag.

```python
import hashlib, hmac
tag = hmac.new(key, msg, hashlib.sha256).hexdigest()
```

`key` and `msg` must be bytes. To check a message, make its tag yourself and compare with `hmac.compare_digest(a, b)`. `==` stops at the first character that differs, so its timing can leak how much of a forged tag was right; `compare_digest` takes the same time either way.

## Example

```python
import hashlib
import hmac

key = b"station-key"
tag = hmac.new(key, b"play news 1800", hashlib.sha256).hexdigest()
print(tag[0:8])
print(hmac.compare_digest(tag, tag))
print(hmac.compare_digest(tag, "6937"))
```

Output:

```
6937a1c0
True
False
```

`tag[0:8]` is the tag's first 8 characters. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Larkspur's payroll service sends webhook messages, each with an HMAC-SHA256 tag in hex, made with a key both sides share. One of today's three looks wrong. `main.py` holds the key and the three messages with their tags, in order.

For each message, in order, print `valid` if its tag matches and `forged` if it doesn't, comparing with `hmac.compare_digest`. Work each one out: the check also tries other messages, tags and keys.

Press **Run** to see the verdicts, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The key and the messages are text: encode both before `hmac.new`. Loop over the positions, so `messages[i]` stays with `tags[i]`.

## Check

`main.py` is run with `key`, `messages` and `tags` swapped in three times: the starter's (valid, forged, valid), a second set (forged, valid, valid, one message changed by a single character after it was tagged) and a third with another key, where tags made with the starter's key are forged. Each run must print the three verdicts, one per line, in order. `main.py` must call `hmac.compare_digest`, and must not compare the tags with `==` or `!=` (an `==` against a constant, such as a word, is fine). Mistakes and their messages: verdicts typed in; a plain SHA-256 with no key (every message forged); the key and message swapped in `hmac.new`; `==` instead of `compare_digest`; the verdicts in another order. Capitals and spaces round a verdict are allowed.
