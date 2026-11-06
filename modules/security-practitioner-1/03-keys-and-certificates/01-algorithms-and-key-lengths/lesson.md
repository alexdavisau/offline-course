+++
key = "algorithms-and-key-lengths"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Sam has listed the keys Larkspur uses, so the weakest can be replaced first:

| System | Key |
|---|---|
| booking backups | AES-128 |
| depot VPN | ECC P-256 |
| dock gateway's certificate | RSA-1024 |
| staff laptops | AES-256 |

Which key is the weakest?"""
hint = "don't compare the numbers across families. Which family's minimum does one key fall short of?"

[[check.items.options]]
text = "AES-128 on the booking backups: 128 is the smallest number on the list"
why = "128 bits of AES means 2 to the power 128 keys to try, far beyond any attacker. It's a strong key; the number only looks small beside RSA's."

[[check.items.options]]
text = "ECC P-256 on the depot VPN: it's a quarter of the length of the RSA key"

[[check.items.options]]
text = "RSA-1024 on the dock gateway's certificate"
correct = true
why = "RSA needs 2048 bits or more, and 1024-bit RSA is retired: it's about as strong as an 80-bit symmetric key, the weakest here by far."

[[check.items.options]]
text = "AES-256 on the staff laptops: longer keys make AES slower and easier to attack"
+++
# Algorithms and key lengths

## Concept

Security basics showed the two families: **symmetric** (one shared key) and **asymmetric** (a key pair). How strong a key is depends on its algorithm and its **key length**, in bits.

- **Symmetric**: **AES** with a 128-bit or 256-bit key is the standard. Each extra bit doubles the keys a brute-force attacker must try, so AES-256 isn't twice as strong as AES-128 but 2 to the power 128 times. **DES**, **3DES** and **RC4** are retired.
- **Asymmetric**: **RSA** needs 2048 bits or more; 1024-bit RSA is retired. **ECC** (elliptic-curve cryptography) reaches the same strength with far shorter keys: a 256-bit ECC key (P-256) is about as strong as 3072-bit RSA, and as AES-128.

Lengths don't compare across the families: the maths an attacker must beat is different, so a bigger number isn't a stronger key.

## Example

A dental practice encrypts its backups with AES-256, and its booking site's certificate has an RSA-2048 key.

2048 is the bigger number, but the AES key is the stronger one: 2048-bit RSA is about as strong as a 112-bit symmetric key. Both are sound today; neither needs replacing.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. RSA-1024 is the only right pick: it's below RSA's 2048-bit minimum and retired. AES-128 is the tempting trap (the smallest number, but a strong symmetric key); ECC P-256 is as strong as 3072-bit RSA; AES-256 is the strongest key here.
