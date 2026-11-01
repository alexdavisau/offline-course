+++
key = "prove-your-setup"
work_area = "answer"
project = true
builds_on = ["where-commands-run", "get-set-up", "first-command"]

[check]
type = "answers"

[[check.items]]
label = "Your system's version"
match = "regex"
expected = '(?i)((linux|darwin)\s+)?\d+\.\d+\S*'
hint = "copy the number after Linux or Darwin in what sh -c 'uname -sr' printed."

[[check.items]]
label = "What uname -m prints"
match = "regex"
expected = '(?i)x86_64|amd64|aarch64|arm64|armv\d+l?|i[3-6]86|riscv64|ppc64le|s390x'
hint = "run uname -m, with a space before the -m, and copy the word it prints."
+++
# Project: prove your setup

## Concept

This project brings no new idea. It collects two things from the computer you practise on, which together show that your shell is set up and working: the version your shell reports for its system, and its answer to one more command.

## Example

Ana runs `sh -c 'uname -sr'` on her Mac, and it prints:

```
Darwin 24.1.0
```

Her system's version is **24.1.0**: the number after the name.

## Try it

In the terminal on the computer you practise on (on Windows, the **Ubuntu** window):

1. Run `sh -c 'uname -sr'` and note the number after the system's name.
2. Run `uname -m` and note the word it prints.

Type the version in the first box and the word in the second. Press **Check** when both boxes are filled in. Press **Reset** to clear the boxes.

## Hint

Copy both from the terminal rather than typing them out: a version like `6.8.0-45-generic` is easy to mistype.

## Check

Box 1 must be a version number with at least one dot (`6.8.0-45-generic`, `24.1.0`), with or without the system's name in front; a bare name such as `Linux` fails. Box 2 must be a processor name `uname -m` prints, such as `x86_64`, `arm64` or `aarch64`; `Linux` or `Darwin` (what plain `uname` prints) fail. Draws on **Where the commands run**, **Set up your shell** and **Your first command**.
