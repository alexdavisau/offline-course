+++
key = "wireless"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "visitors need the internet, not Larkspur's own systems."
+++
# Wi-Fi and Bluetooth

## Concept

Radio passes through walls, so anyone nearby can try to join a wireless network or listen in.

**Wi-Fi**:

- Use current protection: **WPA3**, or WPA2 at least. Older methods are easy to break.
- Use a long, strong network key, and change it when people who knew it leave.
- Give visitors a separate **guest network** that can reach the internet but nothing inside.
- Beware an **evil twin**: a fake access point with a familiar name, set up to capture what people send.

**Bluetooth** connects devices over short distances. Don't leave devices **discoverable** (visible to anyone nearby), and pair only with devices you know.

## Example

A vet clinic's waiting room shows two networks: "VetClinic-Guest" and, one morning, "VetClinic Guest Free".

The clinic only runs the first. The second is an **evil twin**: staff warn clients not to join it.

## Try it

Drivers and visitors want Wi-Fi at Larkspur's depot. What's best?

- **(a)** tell them the staff Wi-Fi key
- **(b)** a guest network that can't reach internal systems
- **(c)** an open network with no key, joined to the staff network

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: visitors would be inside the staff network, and the key spreads. c fails: anyone nearby could join the staff network.
