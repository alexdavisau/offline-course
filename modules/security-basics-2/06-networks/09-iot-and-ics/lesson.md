+++
key = "iot-and-ics"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "if a device can't be fixed, limit who can reach it and remove the easy way in."
+++
# IoT, embedded and industrial systems

## Concept

Many devices on a network aren't ordinary computers:

- **Embedded systems**: a small computer built into a device, such as a camera, a printer or a door controller.
- **IoT** (Internet of Things): everyday devices connected to a network, such as sensors and smart meters.
- **ICS** (industrial control systems): controllers that run physical processes, such as pumps, conveyors or refrigeration.

They share weaknesses: they often ship with **default passwords**, are hard or impossible to update, and run for years.

So protect them around the outside: change the defaults, give them their **own segment**, allow only the connections they need, and watch what they do.

## Example

A school's security cameras still use their factory passwords, and the maker no longer releases updates.

The school changes every password, moves the cameras to their own VLAN, and allows only the recording server to reach them. The cameras stay weak, but now **few things can reach them**.

## Try it

Larkspur's cold-room temperature controllers have default passwords and can't be updated. What's the best first step?

- **(a)** change the default passwords and put the controllers on their own segment
- **(b)** move them to the guest Wi-Fi so they're easy to reach
- **(c)** leave them alone: they aren't computers

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: anyone on the guest network could reach them. c fails: a controller is a small computer, and a default password is an open door.
