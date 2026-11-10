+++
key = "decode-a-token"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Decode a token

## Concept

A **JSON Web Token** (**JWT**) carries claims about a user, such as who they are and when the token expires, from a sign-in service to an app. It's three parts joined by dots: `header.payload.signature`. Each part is **Base64url**: Base64 with `-` and `_` in place of `+` and `/`, and its `=` padding left off.

A signed token (a **JWS**) isn't secret: anyone can decode it. The signature proves who made it and that nobody changed it, so an app checks the signature before trusting a word. Only an encrypted token (a **JWE**) hides what it says.

`base64.urlsafe_b64decode` reads Base64url. Older Pythons refuse a part without its padding, so add `=` until the length is a multiple of 4; `-len(s) % 4` is how many:

```python
pad = "=" * (-len(s) % 4)
raw = base64.urlsafe_b64decode(s + pad)
text = raw.decode("utf-8")
```

## Example

A swimming club's app gets a token. Its header, the first part:

```python
import base64

t = ("eyJhbGciOiJIUzI1NiJ9."
     "eyJzdWIiOiJhbXkiLCJj"
     "bHViIjoic3dpbSJ9."
     "c2lnbmF0dXJl")
h = t.split(".")[0]
h = h + "=" * (-len(h) % 4)
raw = base64.urlsafe_b64decode(h)
print(raw.decode("utf-8"))
```

Output:

```
{"alg":"HS256"}
```

`split(".")` gives the three parts as a list. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Joy has a sign-in token from the tracking app's test log, and wants to see what it claims about the user. `main.py` holds it in `token`; its signature is a placeholder, and decoding doesn't check it.

Print the token's **payload**, the middle part, decoded, exactly: the decoded bytes as UTF-8 text, just as they come, with no reformatting (you don't need `json`). The check runs `main.py` again with another person's token in `token`, so work it out from the token rather than typing the text in.

Press **Run** to see what you print, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If Python complains about padding, or the characters it can read, look at which decode function you called: tokens use the URL-safe alphabet, with its own function.

## Check

`main.py` runs twice, with `token` swapped in: the starter's token (Kenji Mori's, whose payload needs one `=`) and a second token the lesson never shows (Ana Lima's, whose payload needs two). Each time it must print exactly the payload's text: `token.split(".")[1]`, padded and decoded with `base64.urlsafe_b64decode`, then `.decode("utf-8")`. Spaces and blank lines at either end are ignored. Each payload's Base64url holds a `_`, so the standard `base64.b64decode` fails on it.

Mistakes and what the check says: decoding the header or the signature (each named); printing the bytes (`b'...'`) without `.decode`; printing `json.dumps` of the data (reformatted) or the dict from `json.loads`; printing the starter's payload for the second token (typed in); and a decode that crashes on the alphabet or on missing padding, which adds what to do to Python's error. Leaving the padding off fails too. Pythons before 3.15 raise `Incorrect padding` when it's missing; Python 3.15 made `urlsafe_b64decode` lenient and accepts it. Portable code adds the padding, and the check decodes strictly, as the older Pythons do, so the same code passes or fails everywhere.
