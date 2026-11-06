+++
key = "python-for-crypto"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "count bytes, not letters: one of them takes more than one byte."
+++
# Bytes, not text

## Concept

This chapter does its cryptography in Python. Hashes, keys and messages on the network are all **bytes**: whole numbers from 0 to 255, one after another. Python keeps bytes and text apart:

- `"hi"` is text (a `str`); `b"hi"`, with a `b` in front, is bytes.
- `.encode()` turns text into bytes, using **UTF-8**: a plain letter, digit or space takes one byte; an accented letter takes two, and some characters take more.
- `len()` counts the characters of text, and the bytes of bytes.

```python
word = "naïve"
print(len(word))           # 5 characters
print(len(word.encode()))  # 6 bytes
```

The tools come in **modules**, files of ready-made code. `import hashlib` at the top of a file brings one in; after that, `hashlib.` and a name uses it, the way a method follows a dot.

## Example

```python
price = "€20"
data = price.encode()
print(len(price))
print(len(data))
print(data)
```

Output:

```
3
5
b'\xe2\x82\xac20'
```

The euro sign is one character but three bytes, shown as `\xe2\x82\xac`; the digits are one byte each. Accented letters take two bytes; symbols like `€` take three, and emoji four.

## Try it

You're Larkspur Freight's security analyst. Ana Lima, who leads the tracking app's developers, is hashing the name of the depot café for a test, and a hash function takes bytes. What does this give?

```python
len("Café".encode())
```

Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Count the bytes, not the letters. Look at the Concept's `naïve` to see what an accented letter does.

## Check

The answer must be 5, as a number (5, five, 5 bytes): `C`, `a` and `f` are a byte each and `é` is two. 4 fails (letters, not bytes), and so do 6 and 8.
