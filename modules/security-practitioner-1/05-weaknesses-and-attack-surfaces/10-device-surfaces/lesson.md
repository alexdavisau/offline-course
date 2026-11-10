+++
key = "device-surfaces"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Hollin's auditors forward a report: attackers are using a flaw in the web panel of the controllers that open Larkspur's dock doors. The maker has confirmed it and has no fix yet. The dock door controllers run firmware 4.2, the maker's latest release.

What should Sam do today?"""
hint = "installing an update needs a fix to exist. What limits the damage until one does?"

[[check.items.options]]
text = "reinstall firmware 4.2, the latest release, on every controller tonight"
why = "4.2 is what the controllers already run, and it has the flaw. A zero-day has no fix to install yet."

[[check.items.options]]
text = "put them on their own segment, disable the panel and monitor them"
correct = true
why = "With no fix, limit the damage: a segment of their own and a disabled panel take away the way in, and monitoring shows any attempt."

[[check.items.options]]
text = "wait for its CVE and CVSS score, then plan the fix by its band"
why = "A score helps rank flaws, but attackers are using this one now, and there's still no fix to plan. Waiting leaves the controllers open."

[[check.items.options]]
text = "order the maker's newer controller model to replace them all"
why = "Nothing says the newer model's firmware is free of the flaw, and the controllers stay exposed until it arrives."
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

Patching can't help a zero-day yet, so limit the damage until a fix arrives: cut the system off from whatever needn't reach it, switch off the flawed part, and keep watch.

## Example

A council's server runs 40 virtual machines. Twelve were made for a project that ended last year, and nobody has patched them since.

That's **VM sprawl**: each forgotten VM is one more unpatched system on the network. The fix is an owner for each VM, and deleting the ones nobody needs.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Putting the dock door controllers on their own segment, disabling the panel and monitoring them is the only right pick: it's a zero-day, so there's no fix yet, and limiting the damage is all Sam can do today. Reinstalling 4.2 is the tempting trap (it's the firmware with the flaw). Waiting for a CVE and a score fails: attackers are using the flaw now. Ordering a newer model fails: nothing says its firmware is free of the flaw, and the controllers stay exposed meanwhile.
