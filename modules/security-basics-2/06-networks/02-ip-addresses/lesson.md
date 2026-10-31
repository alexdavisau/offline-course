+++
key = "ip-addresses"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "IPv6 uses colons and hexadecimal groups, not four numbers with dots."
+++
# IP addresses: IPv4 and IPv6

## Concept

Every device on a network has an **IP address**, so data can find it.

- **IPv4** addresses are four numbers from 0 to 255, separated by dots: `198.51.100.23`. There are only about four billion, and they've run out.
- **IPv6** addresses are much longer: up to eight groups of hexadecimal digits (0 to 9 and a to f), separated by colons. A run of zero groups can be shortened to `::`, as in `2001:db8::5`.

Some IPv4 ranges are **private**: used inside an organisation and not reachable from the internet directly. They start with `10.`, `172.16.` to `172.31.`, or `192.168.`.

A private address isn't a security control on its own, but it does mean outsiders can't connect straight to that device.

## Example

A sports club's network shows three addresses:

```
198.51.100.23    the club website
192.168.1.40     the clubhouse printer
fe80::1c2b:9aff  a member's phone
```

The printer's address starts with `192.168.`, so it's **private**: nobody on the internet can reach it directly.

## Try it

Which of these is an IPv6 address?

- **(a)** `192.168.40.7`
- **(b)** `2001:db8:4a::7`
- **(c)** `10.40.0.7`

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a and c fail: four numbers separated by dots are IPv4 (and both are private ranges).
