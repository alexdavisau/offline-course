+++
key = "apt"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Sam finds that an intruder has been inside Larkspur's network for eight months, quietly copying Hollin Pharma's delivery schedules. Every step used Windows' own admin tools: PowerShell, remote management and scheduled tasks. Nothing new was installed.

The antivirus, with up-to-date signatures, never raised an alert. Tom calls it an APT. Why did the antivirus stay quiet?"""
hint = "what does signature-based antivirus look for, and was there any of it here?"

[[check.items.options]]
text = "the malware was encrypted, so the antivirus couldn't read it"
why = "There was no malware to encrypt: nothing new was installed. Every step ran a tool that's part of Windows."

[[check.items.options]]
text = "it only used tools that are a trusted part of Windows"
correct = true
why = "That's living off the land. Signature-based antivirus looks for known bad files, and PowerShell and remote management are trusted parts of the system, so there was nothing to match."

[[check.items.options]]
text = "APTs target governments, so no signatures exist for them"

[[check.items.options]]
text = "the intruder used a staff account, which antivirus trusts"
+++
# Advanced persistent threats

## Concept

An **advanced persistent threat** (**APT**) is an attacker, usually state-sponsored or a large crime syndicate, with the resources to:

- choose a target and stay with it (**persistent**);
- write or buy its own tools (**advanced**);
- stay hidden for months, a long **dwell time**, taking data a little at a time.

APTs often **live off the land**: they use tools already built into the system, such as PowerShell, remote management and scheduled tasks. **Fileless** techniques run in memory and write nothing to disk. Signature-based antivirus looks for known bad files, so both leave it little to catch. Spotting them takes unusual behaviour, such as an admin tool running at 3 am on a reception PC.

The exam objectives also list APT as a **threat vector**, a route an attack takes in, and living-off-the-land tools under endpoints: **Supply chain and endpoint vectors** comes back to them.

## Example

A dental practice's new monitoring tool flags its reception PC running PowerShell at 3 am every night. The commands copy a few patient records at a time, and the logs show it began seven months ago.

A seven-month **dwell time**, a slow drip of data and the system's own tools: an APT's pattern, caught by its behaviour.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Trusted built-in tools is the only right pick: living off the land leaves no bad file for signatures to match. Encrypted malware is the tempting trap (nothing was installed, so there was no malware to hide). APTs attack businesses too, and their supply chains; antivirus doesn't trust an account, it scans files.
