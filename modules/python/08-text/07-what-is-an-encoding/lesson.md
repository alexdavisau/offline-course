+++
key = "what-is-an-encoding"
work_area = "answer"

[check]
type = "answer"
expected = "6"
match = "number"
hint = "plain letters take one byte each in UTF-8, but a letter with an accent takes more than one."
+++
# Characters and bytes: encodings

## Concept

A computer stores everything as **bytes**: small numbers from 0 to 255. Text has to be turned into bytes to be saved or sent, and back again to be read. The rule for doing that is an **encoding**.

The encoding almost everything uses now is **UTF-8**. In UTF-8:

- the plain English letters, digits and punctuation take **1 byte** each;
- letters with accents, such as `é` or `ü`, take **2**;
- most other scripts take 2 or 3, and emoji take **4**.

So the number of characters and the number of bytes can differ. `len(text)` counts characters. `text.encode("utf-8")` gives the bytes, and `len()` of those counts bytes.

Reading bytes with the wrong encoding garbles the accents: `café` comes out as `cafÃ©`. That's why the next chapter always says `encoding="utf-8"`.

## Example

```python
word = "naïve"
print(len(word))
print(len(word.encode("utf-8")))
```

Output:

```
5
6
```

Five characters, but the `ï` takes 2 bytes, so 6 bytes.

## Try it

Predict the result.

```python
word = "crème"
print(len(word.encode("utf-8")))
```

What does it print? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 6: `crème` has 5 characters, and the `è` takes 2 bytes in UTF-8, so 6 bytes. `5` counts characters, not bytes. Number words (`six`) pass.
