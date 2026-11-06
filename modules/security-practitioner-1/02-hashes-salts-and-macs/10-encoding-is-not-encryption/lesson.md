+++
key = "encoding-is-not-encryption"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Sam Whitlock shares the booking system's database config in the team chat:

```
db_host = 10.20.4.15
db_user = booking
db_password = SGFyYm91ci1DcmFuZS01OA==
```

"It's fine to share," says Sam, "the password's encrypted." What is the password, as stored?"""
hint = "would anyone need a key to turn that value back into the password?"

[[check.items.options]]
text = "encoded: anyone can decode Base64, so the chat now holds the password"
correct = true
why = "Base64 needs no key: any decoder turns it straight back into the password. Sharing the file shared the password."

[[check.items.options]]
text = "encrypted: without Sam's key, nobody can read it"
why = "There's no key in Base64 at all. The = signs at the end are its padding, a sign of encoding."

[[check.items.options]]
text = "hashed: the database can check it, but nobody can read it back"
why = "The booking system has to send the real password to the database, so the config can't hold a one-way hash. A SHA-256 would also be 64 hex characters."

[[check.items.options]]
text = "obfuscated: hidden well enough for a chat inside Larkspur"
+++
# Encoding isn't encryption

## Concept

Two ways of changing how data looks, and neither keeps a secret:

- **Encoding** writes bytes in another form so they travel safely as plain text. **Base64** is the common one: letters, digits, `+` and `/`, often ending in `=` padding. Anyone can reverse it, with no key:

  ```python
  import base64
  print(base64.b64encode(b"hi"))   # b'aGk='
  ```

- **Obfuscation** makes something hard to understand, using a trick rather than a key: scrambled code, renamed variables, a value reversed. Anyone who learns the trick can undo it. The exam counts **steganography** as a kind of obfuscation: data hidden inside something else, such as a message in an image's pixels, protected only by nobody knowing to look.

**Encryption** needs a key to reverse, and **hashing** can't be reversed at all. When you meet a "protected" value, ask what it would take to get the original back.

## Example

A school's quiz app hides each answer by writing it backwards: `ecneics` for `science`. Students who look at the page's code can't read it at a glance.

That's **obfuscation**: no key, only a trick. The first student who spots the pattern can read every answer.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. "Encoded" is the only right pick: Base64 decodes with no key (the value decodes to a made-up password, `Harbour-Crane-58`). "Encrypted" is the tempting trap (Sam's word; there's no key), "hashed" fails (the config must hold the real password, and a hash would be 64 hex characters), and "obfuscated, safe enough" fails (it protects nothing).
