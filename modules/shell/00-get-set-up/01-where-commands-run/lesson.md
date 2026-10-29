+++
key = "where-commands-run"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|only)\s+)?lee([’']s)?(\s+(windows\s+)?(laptop|computer|pc))?(\s*[,;(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "Linux and macOS come with a Unix shell. Whose computer runs neither?"
+++
# Where the commands run

## Concept

This course teaches commands for a **Unix shell**: a program that reads the commands you type and carries them out. Linux and macOS each come with one, ready to use.

Windows doesn't. Its own command windows understand different commands. But **WSL** (Windows Subsystem for Linux) runs Linux inside Windows, and Linux brings its Unix shell. Installing WSL also installs **Ubuntu**, a popular kind of Linux, unless you choose another.

So learners on Windows install WSL first; learners on Linux or a Mac have nothing to install.

## Example

Sam's laptop runs Ubuntu. Does Sam need to install WSL? **No**: Ubuntu is a Linux, so its Unix shell is ready to use.

## Try it

Three learners are starting this course. Ana has a Mac, Ben has a laptop running Fedora (a Linux), and Lee has a Windows laptop.

Who needs to install WSL? Type the name in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

A Mac and a Linux computer each have a Unix shell already.

## Check

The answer must be Lee (also accepted: "Lee's laptop", "Lee's Windows laptop", a lead-in such as "only", and a reason after it). Ana (a Mac) and Ben (Fedora, a Linux) already have a Unix shell; "Lee and Ana" or "all of them" fail.
