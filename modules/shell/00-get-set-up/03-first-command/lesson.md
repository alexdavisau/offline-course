+++
key = "first-command"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it\s+(says|printed|prints)|mine\s+says)\s+)?(linux|darwin)(\s*[,;(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "type the single word uname printed on the line under your command."
+++
# Your first command

## Concept

`uname` is a command that names the system the shell runs on. Type it on its own and press Enter, and it prints one word:

- `Linux` on Linux, and in WSL's Ubuntu on Windows;
- `Darwin` on a Mac, as Darwin is the core of macOS.

Add a space and `-m` after it, `uname -m`, and it names the kind of processor instead, such as `x86_64` (most Windows and Linux computers) or `arm64` (a newer Mac).

## Example

Kai types `uname -m` on a Raspberry Pi, a small Linux computer, and presses Enter. It prints:

```
aarch64
```

`aarch64` is another name for an ARM processor, the kind a Raspberry Pi has.

## Try it

Open the terminal you set up in **Set up your shell** (on Windows, the **Ubuntu** window). Type `uname` and press Enter.

What does it print? Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Type only `uname`, with nothing after it. `uname -m` prints the processor instead.

## Check

The answer must be `Linux` or `Darwin` (any capitals, with a short lead-in such as "it's" or a reason after it). On Windows the answer is Linux, as the course's shell runs in WSL. Processor names such as `x86_64`, and `Windows`, fail.
