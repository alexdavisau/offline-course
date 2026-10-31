+++
key = "check-a-hash"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(account|file|user|username|login)\s+|the\s+)?(scanner-fw-2\.4(\.bin)?)(\s*[,;(—-].*|\s+(because|since|as|as\s+it|runs)\b.*)?'''
match = "regex"
hint = "compare every character shown, in the middle of each hash too, not only the start and end."
+++
# Check a hash

## Concept

Suppliers often publish the hash of each file they release. After you download a file, you compute its hash yourself and compare the two:

- **They match**: the file is exactly what the supplier released, as long as the published hash came from the supplier's own site, not from the same place as the download.
- **They differ**: the file was changed, damaged or swapped, so don't use it.

Full hashes are long, so they're often shown shortened to their first and last few characters. Compare every character shown, not just the start: one different character is a mismatch.

## Example

A library downloads two files from its catalogue supplier. Published hashes, then the ones the library computed:

```
Published
catalogue.csv   41d0aa93…e8c2
covers.zip      0b7f6e15…3d90

Computed
catalogue.csv   41d0aa93…e8c2
covers.zip      0b7f6e15…3d09
```

`covers.zip` ends `3d90` in one list and `3d09` in the other, so **covers.zip** fails the check.

## Try it

A supplier publishes SHA-256 hashes for four files for Larkspur's warehouse scanners. Tom downloads them and computes their hashes. Both lists show each hash shortened to its first 8 and last 4 characters.

```
Published by the supplier
scanner-boot-1.2.bin  3f8a21c0…19be
scanner-fw-2.4.bin    7c1e04b9…a6d2
scanner-config.json   e05d7b42…c3f1
scanner-tool.zip      9b62fe1d…07a4

Computed by Tom
scanner-boot-1.2.bin  3f8a21c0…19be
scanner-fw-2.4.bin    7c1e04d9…a6d2
scanner-config.json   e05d7b42…c3f1
scanner-tool.zip      9b62fe1d…07a4
```

Which file fails the check? Type its name, then press **Check**. Press **Reset** to clear your answer.

## Go further

Your computer has a hash tool built in. In a terminal, try whichever of these your computer has: `sha256sum <file>`, `shasum -a 256 <file>` or `certutil -hashfile <file> SHA256`. Then compare the result with a hash a download page publishes.

## Check

The answer must be scanner-fw-2.4.bin (also accepted, ignoring capitals: scanner-fw-2.4 without the extension, the file scanner-fw-2.4.bin, It's scanner-fw-2.4.bin, and the name followed by a reason). The other three files fail: their hashes match character for character. scanner-fw alone fails: it doesn't name one file.
