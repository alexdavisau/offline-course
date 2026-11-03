+++
key = "fingerprint-a-file"
revision = 1
work_area = "terminal"
editable = ["downloads/scanner-fw-2.3.txt", "downloads/scanner-fw-2.4.txt", "downloads/published.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# A file's fingerprint: SHA-256

## Concept

A **hash** is a short fingerprint worked out from every byte of a file. **SHA-256** is the common one: 64 characters, each a digit or a letter from a to f (a **hexadecimal** number).

- The same bytes always give the same hash, on any computer.
- Change one byte, and the hash changes completely.

So when a maker publishes a file's hash, you can hash your download and compare: if the two match, you have exactly the file they published, not one damaged or swapped on the way.

The tool prints the hash, two spaces, then the file's name:

```
$ sha256sum notes.txt
9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08  notes.txt
```

The tool's name depends on your system, below.

## Example

<!-- os: windows -->
In Ubuntu the tool is `sha256sum`. Give it several files, and it prints one line for each:

```
$ sha256sum a.txt b.txt > sums.txt
```
<!-- /os -->

<!-- os: macos -->
On a Mac the tool is `shasum` with the option `-a 256` (without it, `shasum` makes an older, shorter hash, SHA-1). Give it several files, and it prints one line for each:

```
$ shasum -a 256 a.txt b.txt > sums.txt
```
<!-- /os -->

<!-- os: linux-other -->
On Linux the tool is `sha256sum`. Give it several files, and it prints one line for each:

```
$ sha256sum a.txt b.txt > sums.txt
```
<!-- /os -->

Your prompt and paths will look different.

## Try it

Larkspur's handheld scanners need a firmware update. Your work folder holds `downloads/`, with two firmware files, `scanner-fw-2.3.txt` and `scanner-fw-2.4.txt`, and `published.txt`, the hashes the scanner's maker publishes.

1. Save the SHA-256 hashes of **both firmware files** in a new file, `hashes.txt`, in the work folder.
2. Compare them by eye with the ones in `published.txt`. One download was damaged on the way, so its hash doesn't match. Save that file's name, such as `scanner-fw-9.9.txt`, in a new file, `damaged.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Name both files after the tool, each with `downloads/` in front. A hash of 40 characters means the tool made SHA-1: on a Mac, add `-a 256`. For step 2, `echo` with `>` saves a name in a file.

## Check

`hashes.txt` must hold, for each firmware file, a line with its SHA-256 and its name. The hashes are worked out at check time from the working copy's own files, so any of `sha256sum`, `shasum -a 256` or `openssl dgst -sha256` passes, with any path in front of the name. `published.txt` holds the real 2.4's hash, which differs from the damaged download's, so copying it into `hashes.txt` fails. `damaged.txt` must name `scanner-fw-2.4.txt` and not 2.3 (written into the check). The check can't tell a typed name from a found one.

Mistakes and their messages: `shasum` without `-a 256` (40 characters: "that's SHA-1, not SHA-256"); one file missing; hashes of the wrong files (`published.txt`); `published.txt` copied ("copied from published.txt"); no `damaged.txt`, or the intact file named.
