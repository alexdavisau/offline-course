+++
key = "read-the-indicators"
work_area = "answer"

[check]
type = "answer"
# The process's name, svch0st.exe or svch0st, with a zero, in any capitals,
# with its folder in front if wanted, with either slash: Temp\ as the events
# print it, C:\Users\kenji\AppData\Local\Temp\ (with or without C:) or
# %TEMP%\. Lead-ins ("it's", "the malware is", "the process is") and a
# reason allowed. A reason starts after punctuation, a dash or a bracket with
# a word from a short list (because, since, as, it, a, fake, not, pid, a
# number, ...) or with "the" followed by any word but a process's name
# (powershell, calcsheet, explorer, services, svchost); or straight after the
# name with because, since, with, from, in, is, imitating, pretending,
# posing, running, started or launched; or "the svchost" (optionally .exe)
# followed by one, lookalike, imitation, copy, fake, clone or impostor. So
# "svch0st.exe (PID 3410)", "svch0st.exe, the fake svchost" and
# "svch0st.exe, the svchost one" or "the svchost lookalike" pass, while a
# second name after it ("svch0st.exe and powershell.exe", "svch0st,
# calcsheet.exe", "svch0st.exe, the svchost.exe") fails, as do svchost.exe
# (the real one, with an o) and every other process.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|the\s+malware\s+is|the\s+malware[’']s|the\s+malicious\s+(process|one|program|file)\s+is|the\s+process\s+is|malware|answer):?[\s,]+)*((the\s+)?(process|program|file|malware|name|one)\s+|the\s+)?(((c:)?[\\/])?(users[\\/]kenji[\\/]appdata[\\/]local[\\/])?temp[\\/]|%temp%[\\/])?svch0st(\.exe)?(\s+(process|program|file|one))?(((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((because|since|as|it|its|it[’']s|this|that|which|a|an|fake|faked|misspelt|misspelled|spelt|spelled|with|zero|0|looks|pretending|posing|imitating|copying|from|in|running|started|launched|written|dropped|not|pid|pid\s*\d+|\d+)\b|the\s+(?:(?:[a-z0-9]{1,6}|[a-z0-9]{11,}|[a-z0-9--[s]][a-z0-9]{6}|s[a-z0-9--[v]][a-z0-9]{5}|sv[a-z0-9--[c]][a-z0-9]{4}|svc[a-z0-9--[h]][a-z0-9]{3}|svch[a-z0-9--[o]][a-z0-9]{2}|svcho[a-z0-9--[s]][a-z0-9]|svchos[a-z0-9--[t]]|[a-z0-9--[es]][a-z0-9]{7}|e[a-z0-9--[x]][a-z0-9]{6}|ex[a-z0-9--[p]][a-z0-9]{5}|exp[a-z0-9--[l]][a-z0-9]{4}|expl[a-z0-9--[o]][a-z0-9]{3}|explo[a-z0-9--[r]][a-z0-9]{2}|explor[a-z0-9--[e]][a-z0-9]|explore[a-z0-9--[r]]|s[a-z0-9--[e]][a-z0-9]{6}|se[a-z0-9--[r]][a-z0-9]{5}|ser[a-z0-9--[v]][a-z0-9]{4}|serv[a-z0-9--[i]][a-z0-9]{3}|servi[a-z0-9--[c]][a-z0-9]{2}|servic[a-z0-9--[e]][a-z0-9]|service[a-z0-9--[s]]|[a-z0-9--[c]][a-z0-9]{8}|c[a-z0-9--[a]][a-z0-9]{7}|ca[a-z0-9--[l]][a-z0-9]{6}|cal[a-z0-9--[c]][a-z0-9]{5}|calc[a-z0-9--[s]][a-z0-9]{4}|calcs[a-z0-9--[h]][a-z0-9]{3}|calcsh[a-z0-9--[e]][a-z0-9]{2}|calcshe[a-z0-9--[e]][a-z0-9]|calcshee[a-z0-9--[t]]|[a-z0-9--[p]][a-z0-9]{9}|p[a-z0-9--[o]][a-z0-9]{8}|po[a-z0-9--[w]][a-z0-9]{7}|pow[a-z0-9--[e]][a-z0-9]{6}|powe[a-z0-9--[r]][a-z0-9]{5}|power[a-z0-9--[s]][a-z0-9]{4}|powers[a-z0-9--[h]][a-z0-9]{3}|powersh[a-z0-9--[e]][a-z0-9]{2}|powershe[a-z0-9--[l]][a-z0-9]|powershel[a-z0-9--[l]])(?:[^a-z0-9]|$)|svchost(?:\.exe)?\s+(?:one|lookalike|look-alike|imitation|copy|fake|clone|impostor|imposter)\b))[^\n]*)|(\s+(because|since|with|from|in|is|imitating|pretending|posing|running|started|launched)\b[^\n]*))?'''
match = "regex"
hint = "look closely at each letter of the names, and at the folder each one runs from."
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

The answer must be `svch0st.exe`, with a zero, or `svch0st`, in any capitals; its folder in front (`Temp\`, as the events print it, or the full path), a lead-in such as "it's" or "the malware is" and a reason after it, such as "(PID 3410)", are allowed. `svchost.exe` fails: it's Windows' own, with an o, running from `System32` under `services.exe`. `powershell.exe` fails (the system's own tool, borrowed), and so do `calcsheet.exe` (the app that opened the file), any other process, and a second name after the first. A reason may compare it with svchost ("the svchost lookalike", "the svchost one", "the real svchost is in System32"), but not name svchost.exe or another process as the answer.
