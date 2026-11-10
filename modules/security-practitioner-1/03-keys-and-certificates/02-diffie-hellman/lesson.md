+++
key = "diffie-hellman"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Agreeing a key: Diffie–Hellman

## Concept

Symmetric encryption needs both sides to hold one key. **Key exchange** lets two sides that have never met agree that key over a network anyone can watch. **Diffie–Hellman** uses two public numbers, a prime `p` and a base `g`:

1. Each side picks a **secret** number and publishes `g` to the power of its secret, mod `p` (the remainder after dividing by `p`).
2. Each side raises the **other** side's public value to its own secret, mod `p`.
3. Both get the same number: the shared key. The secrets never cross the network.

`pow(base, exponent, mod)` works out a power mod a number in one step. 2 × 2 × 2 is 8, and 8 mod 11 is 8:

```python
print(pow(2, 3, 11))  # 8
```

`2 ** 3 % 11` gives the same, but `**` builds the whole power first, which real key sizes make impossible.

## Example

A sports club's server agrees a key with a supplier using `p = 11` and `g = 2`. The club's secret is 3, and the supplier has sent its public value, 5:

```python
p = 11
g = 2
secret = 3
received = 5
print(pow(g, secret, p))
print(pow(received, secret, p))
```

Output:

```
8
4
```

The club sends 8, and its key is 4. The supplier, raising 8 to its own secret, gets 4 too. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Larkspur and Hollin Pharma need a shared key for their order feed. `main.py` holds the public `p` and `g`, and each side's secret.

1. Work out `larkspur_public` and `hollin_public`, each with `pow`.
2. Work out `larkspur_key` from Hollin's public value and Larkspur's secret, and `hollin_key` from Larkspur's public value and Hollin's secret. They should be equal.
3. Print the shared key, once.

Work it all out from the numbers: the check also tries other numbers. Press **Run** to see the key, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Each side's key uses the public value it **received** and the secret it **kept**: never its own public value, and never the other side's secret.

## Check

`main.py` is run with `p`, `g` and the two secrets swapped four times: the starter's (public values 8 and 19, shared key 2) and three hidden sets (keys 3, 58 and 367). Each run must set `larkspur_public`, `hollin_public`, `larkspur_key` and `hollin_key` to the right values, the two keys equal, and print the shared key on one line (words round it, such as `shared key: 2`, are fine). `main.py` must call `pow` with all three arguments and must not use `**`. Mistakes and their messages: `**` and `%`, or two-argument `pow` and `%`, instead of three-argument `pow`; `hollin_key` copied from `larkspur_key` (or the reverse) rather than worked out on its own side; a key typed in; each side using its own public value (the keys differ); a key worked out with the other side's secret; a public value printed instead of the key; the key printed twice; nothing printed.
