+++
key = "read-the-indicators"
work_area = "answer"

[check]
type = "answer"
# The process's name, svch0st.exe or svch0st, with a zero, in any capitals,
# with its folder in front if wanted (C:\Users\kenji\AppData\Local\Temp\ or
# %TEMP%\); lead-ins ("it's", "the process") and a reason allowed, as in the
# course's other name answers. A reason must start with a word from a short
# list (because, since, as, it, a, fake, ...), after punctuation, a dash
# or a bracket, or straight after the name with because, since, with, from,
# in, is, imitating, pretending or posing. So a second name after it
# ("svch0st.exe and powershell.exe", "svch0st, calcsheet.exe") fails, as do
# svchost.exe (the real one, with an o) and every other process.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(process|program|file|malware|name|one)\s+|the\s+)?((c:)?\\users\\kenji\\appdata\\local\\temp\\|%temp%\\)?svch0st(\.exe)?(\s+(process|program|file|one))?(((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)(because|since|as|it|its|it[’']s|this|that|which|a|an|fake|faked|misspelt|misspelled|spelt|spelled|with|zero|a\s+zero|0|looks|pretending|posing|imitating|copying|from|in|running|started|launched|written|dropped|not)\b[^\n]*)|(\s+(because|since|with|from|in|is|imitating|pretending|posing|running|started|launched)\b[^\n]*))?'''
match = "regex"
hint = "look closely at each letter."
+++
# Read the indicators

## Concept

An **endpoint tool** records what runs on each PC: every process, the process that started it (its **parent**), its folder, the files it writes and the connections it makes. Read it for what doesn't fit:

- A parent that shouldn't start a child: a spreadsheet starting a shell.
- **Living off the land**: tools the system already has, such as PowerShell, used for the attack. `-enc` hides a command in encoded text.
- A name copying a system process's, one letter off, or the right name in the wrong folder: Windows' own processes run from `System32`, never `Temp`.
- **Persistence**: a run key or scheduled task that restarts the program at every sign-in.
- A connection out to an address nobody uses.

The malware is the program that shouldn't exist at all; the tools it borrowed are still the system's.

## Example

A dental practice's PC shows `lsass.exe` running from `C:\ProgramData\`, started by a word processor. The real `lsass.exe` runs from `System32`, started by `wininit.exe`. The name is spelt right, but the folder and parent give it away: the ProgramData copy is the **malware**.

## Try it

At 09:12, Tom asks you to look at `dock-pc-03`, where Kenji opened `rates-nov.xlsm` from an email. The endpoint tool shows its processes (PID is a process's number, PPID its parent's):

```
PID   PPID  NAME            FOLDER
1904  1880  explorer.exe    Windows
2210  1904  calcsheet.exe   Programs
3376  2210  powershell.exe  System32
3410  3376  svch0st.exe     Temp
612   488   services.exe    System32
804   612   svchost.exe     System32
```

And what happened next:

```
09:12:41 write   Temp\svch0st.exe
09:12:43 runkey  updater = svch0st.exe
09:12:45 connect 203.0.113.250:443
```

`Temp` is `C:\Users\kenji\AppData\Local\Temp`. `calcsheet.exe` is the spreadsheet app, and PowerShell was started with `-enc`.

Which process is the malware? Type its name, then press **Check**. Press **Reset** to clear your answer.

## Hint

Two names on the list look alike. Compare them letter by letter, then check which folder each runs from.

## Check

The answer must be `svch0st.exe`, with a zero, or `svch0st`, in any capitals; its folder in front, a lead-in such as "it's" and a reason after it are allowed. `svchost.exe` fails: it's Windows' own, with an o, running from `System32` under `services.exe`. `powershell.exe` fails (the system's own tool, borrowed), and so do `calcsheet.exe` (the app that opened the file), any other process, and a second name after the first.
