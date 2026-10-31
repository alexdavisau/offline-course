+++
key = "ports-and-protocols"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((tcp\s+)?port\s+|tcp\s*/\s*|tcp\s+)?443(\s*/\s*tcp)?(\s*\(?(https|tcp)\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "look for the encrypted web in the port table, not the unencrypted one."
+++
# Ports and protocols

## Concept

An IP address finds the computer; a **port** number finds the service on it. One server can run a website and email at once, each on its own port.

Data travels by one of two transport protocols:

- **TCP**: checks every piece arrives, in order. Most web pages and email use it.
- **UDP**: faster and unchecked. Calls and video use it.

Ports worth knowing:

| Port | Service |
|---|---|
| 22 | SSH (secure remote command line) |
| 23 | Telnet (the old, unencrypted one) |
| 25 | SMTP (sending email) |
| 53 | DNS (names to addresses) |
| 80 | HTTP (web, unencrypted) |
| 443 | HTTPS (web, encrypted) |
| 3389 | remote desktop |

Prefer the secure one of each pair: SSH over Telnet, HTTPS over HTTP.

## Example

A school's laptops look up `library.example.org` before opening it. That's a **DNS** lookup: it turns the name into an IP address.

DNS uses port **53**, so the school's firewall must let laptops reach its DNS server on port 53.

## Try it

Larkspur's parcel-tracking website is reached over HTTPS, the encrypted web. Which port does it use?

Type a port number, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 443 (also accepted, ignoring capitals: port 443, TCP 443, 443/tcp, 443 (HTTPS), It's 443, and a short reason after it). 80 fails: that's unencrypted HTTP. 53 fails: that's DNS, from the Example.
