+++
key = "hashing"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what did one changed digit do to the bakery's hash in the Example?"
+++
# Hashing: a fingerprint for data

## Concept

A **hash** is a short, fixed-length fingerprint of some data, worked out by a **hash function** such as SHA-256. It has three properties:

- **One-way**: you can't get the data back from the hash.
- **No key**: anyone who runs the same function on the same data gets the same hash.
- **Any change shows**: change one character and the hash comes out completely different.

So hashing checks **integrity**: if the hash matches, the data is unchanged. It also stores passwords safely: a system keeps a **salted** hash (with random extra data mixed in), made with a deliberately slow password-hashing function, not the password itself.

Hashing isn't encryption: nothing can be decrypted.

## Example

A bakery hashes two versions of its opening hours sign, which differ in one character. The hashes are shown shortened to their first 8 and last 4 characters:

```
Open 7am to 3pm   a555fafd…b2aa
Open 7am to 4pm   b30ced3c…279e
```

One changed digit, and the two hashes share nothing: the change is easy to **detect**.

## Try it

One character changes in a 40-page contract of Larkspur's. Compared with the original's hash, the new hash is:

- **(a)** almost the same
- **(b)** completely different
- **(c)** unchanged

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: hashes don't change a little for a small change. c fails: any change at all gives a new hash.
