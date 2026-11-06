+++
key = "digital-signatures"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Signing with a private key

## Concept

Security basics showed that the owner signs with the private key and anyone checks with the public key. Here's how, with toy **RSA**: the public key is two numbers, `n` and `e`; the private key is `d`.

1. Hash the message and turn the hash into a number `h` below `n`.
2. **Sign**: `pow(h, d, n)`. Only the holder of `d` can make it.
3. **Verify**: `pow(signature, e, n)` gives `h` back. If it matches the received message's hash number, the message is unchanged and came from the key holder.

That's **integrity**, **authenticity** and **non-repudiation**: unlike an HMAC's shared key, only the signer holds `d`. **Code signing** applies it to software releases.

With `n = 33`, `e = 3` and `d = 7`, hash number 4 signs to 16, which checks back to 4:

```python
print(pow(4, 7, 33))   # 16
print(pow(16, 3, 33))  # 4
```

## Example

A library checks a notice it received, with the council's public key `n = 55`, `e = 3`:

```python
n = 55
e = 3
notice = 9
signature = 4
print(pow(signature, e, n))
print(pow(signature, e, n) == notice)
```

Output:

```
9
True
```

The signature gives back 9, the notice's own hash number, so the notice is genuine. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Larkspur's release server signs each release note, and the depots' scanners check them before installing. `main.py` holds the key (`n`, `e`, `d`), a function `digest_number(text)` that gives a note's hash number, the new release note, and two notes a depot received with their signatures.

1. Sign `release` with the private key, and print the signature.
2. For each received note, in order, print `valid` if its signature checks out with the public key, and `tampered` if it doesn't.

Work it all out: the check also tries other notes and another key. Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Signing uses `d`; checking uses only `e` and `n`, as a scanner would. Compare each signature with the hash number of its **own** note.

## Check

`main.py` is run with `n`, `e`, `d`, `release`, `messages` and `signatures` swapped four times: the starter's (signature 664, then valid, tampered: the second note had ", skip checks" added after it was signed), another set (tampered, valid), another key pair whose second signature was made with the old key (valid, tampered), and the starter's notes with `d` replaced by a wrong number, where the verdicts must not change (a scanner holds only `n` and `e`). Each run must print the signature on the first line (words round it are fine) and then one verdict per note, in order; capitals are allowed. `main.py` must call `pow` with all three arguments and must not use `**`. Mistakes and their messages: signing with `e` instead of `d`; the hash number printed unsigned; a signature or verdicts typed in; checking by re-signing with `d`; each note compared with `release`'s hash; `**` and `%`, or two-argument `pow` and `%`, instead of three-argument `pow`.
