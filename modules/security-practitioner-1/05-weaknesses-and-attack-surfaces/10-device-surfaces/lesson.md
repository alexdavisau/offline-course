+++
key = "device-surfaces"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Four reports reach Tom this week. Which one describes a zero-day?"
hint = "a fix that exists but isn't installed is a different problem. Who knew about each flaw, and when?"

[[check.items.options]]
text = "The handhelds' operating system has a published flaw, and the fix released last week isn't installed yet."
why = "The maker knows and a fix exists: that's an unpatched system, not a zero-day."

[[check.items.options]]
text = "Attackers are using a cold-room controller flaw that its maker first heard of from Larkspur's report."
correct = true
why = "Attackers used the flaw before its maker knew of it, so no fix could exist: that's a zero-day."

[[check.items.options]]
text = "A dock supervisor sideloaded a scanning app from a website onto his work phone, and it sends data abroad."
why = "Sideloading installs an app from outside the official store. It's a mobile risk, but the app's behaviour isn't a flaw unknown to a maker."

[[check.items.options]]
text = "A flaw in the booking server's virtualisation software, patched by its maker last year, lets a virtual machine reach its host."
+++
# Device surfaces

## Concept

More surfaces the exam objectives name:

- **operating system (OS)-based**: flaws in the operating system itself, fixed by its updates;
- **virtualisation**: **VM escape** (code in a virtual machine reaches its host or the other VMs) and **VM sprawl** (forgotten VMs that nobody patches);
- **mobile devices**: **jailbreaking** or **rooting** removes the phone's own protections, and **sideloading** installs apps from outside the official store;
- **wireless and low-powered** links, such as Bluetooth and the radios in sensors, often with weak security or none;
- **cryptographic** weaknesses: retired algorithms, short keys, keys stored badly;
- **large language models**, covered in part 2's **AI threats**;
- **zero-day**: a flaw attackers use before its maker knows about it or has a fix.

Patching can't help with a zero-day yet. Limit the damage instead: isolate the system, watch it, and turn off the affected feature until a fix arrives.

## Example

A council's server runs 40 virtual machines. Twelve were made for a project that ended last year, and nobody has patched them since.

That's **VM sprawl**: each forgotten VM is one more unpatched system on the network. The fix is an owner for each VM, and deleting the ones nobody needs.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The cold-room controller flaw is the only right pick: attackers used it before its maker knew, so no fix existed. The handhelds' published flaw is the tempting trap (a fix exists, so it's unpatched, not zero-day). The sideloaded app is a mobile-device risk, not an unknown flaw. The virtualisation flaw is a VM escape the maker patched last year: known, and fixed.
