+++
key = "ports-and-services"
work_area = "answer"

[check]
type = "answer"
# The port number, 23, with "port" or "port number" before it, its listing
# form (0.0.0.0:23), /tcp after it, or Telnet named beside it ("23 (telnet)",
# "telnet on port 23"); lead-ins and a reason allowed, as in every word
# answer in this course ("23, because Telnet sends passwords in clear
# text"). Telnet alone fails (the question asks for the port), and so do the
# other ports and a second port after it ("23 and 5432").
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(((the\s+)?port\s+(number\s+)?|tcp\s+)?((0\.0\.0\.0|\*):)?23(/tcp)?(\s*\(\s*telnet\s*\)|\s+telnet|\s*[,:;]\s*telnet|\s*[—–]+\s*telnet|\s+-+\s*telnet)?|(the\s+)?telnet(\s+port)?(\s*[,:;(]\s*|\s+(on|at)\s+|\s+)(port\s+)?23\)?(/tcp)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|the|telnet|clear|plain|passwords?|unencrypted|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|is|sends|carries)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "SSH is remote login too, but it's encrypted. Which listening port carries a remote login in clear text?"
+++
# Ports and services

## Concept

Every program **listening** on a network port is **attack surface**, one more door to try. Turn off what isn't needed, and limit who can reach the rest.

A listening list shows each port's address:

- `0.0.0.0:80` listens on every network the machine is on;
- `127.0.0.1:6379` listens only to the machine itself (**localhost**), unreachable from other machines.

Well-known ports to recognise:

| Port | Service |
|---|---|
| 21 | FTP, file transfer |
| 22 | SSH, remote login |
| 23 | Telnet, remote login |
| 25 | SMTP, email |
| 53 | DNS |
| 80 / 443 | HTTP / HTTPS |
| 445 | SMB, file sharing |
| 3389 | RDP, remote desktop |

**Telnet**, **FTP** and **HTTP** send everything, passwords included, as **clear text** that anyone on the path can read. SSH, SFTP and HTTPS encrypt the same jobs.

## Example

A community radio station's server lists what it listens on (trimmed):

```
State   Local address:port
LISTEN  0.0.0.0:21
LISTEN  0.0.0.0:443
LISTEN  127.0.0.1:6379
```

Presenters upload shows over FTP on port **21**, so their passwords cross the network in clear text: switch it off and use SFTP. 443 is the website over HTTPS, and 6379 answers only the server itself.

## Try it

Sam lists what `dock-srv-02` listens on:

```
State   Local address:port
LISTEN  0.0.0.0:22
LISTEN  0.0.0.0:23
LISTEN  0.0.0.0:443
LISTEN  127.0.0.1:5432
```

5432 is the tracking app's database. Larkspur's server standard bans clear-text remote login. Which port breaks it? Type the port number, then press **Check**. Press **Reset** to clear your answer.

## Hint

SSH (22) is a remote login too, but it's encrypted. And a port that listens only on 127.0.0.1 can't be reached from another machine at all.

## Check

The answer must be 23 (also accepted, ignoring capitals: port 23, port number 23, 0.0.0.0:23, 23/tcp, 23 (telnet), telnet on port 23, lead-ins such as It's 23, and 23 followed by a reason, such as 23, because Telnet sends passwords in clear text). 22 fails: SSH is a remote login, but encrypted. 443 fails: HTTPS is encrypted and isn't a remote login. 5432 fails: it listens only on localhost, and it's a database, not a remote login. Telnet alone fails, since the question asks for the port number, and so does a second port after it.
