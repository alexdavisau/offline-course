+++
key = "reconnaissance"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A tester opens a connection to Larkspur's mail server, 192.0.2.25, on port 25, and writes down the greeting it sends back, which names its software and version. She sends nothing else, and closes the connection.

Which kind of reconnaissance is it?"""
hint = "the greeting is public, but how did she get it?"

[[check.items.options]]
text = "passive, as the greeting is shown to anyone"
why = "Anyone can see it, but only by connecting, and her connection is now in the server's log."

[[check.items.options]]
text = "a vulnerability scan of the mail server"
why = "A vulnerability scan runs many checks for known weaknesses. She read one greeting, though that reached the server too."

[[check.items.options]]
text = "active: Larkspur's server itself answered"
correct = true
why = "She reached Larkspur's own server and read its reply. Reading a banner this way is active reconnaissance."

[[check.items.options]]
text = "exploitation, as she now knows the version"
why = "Knowing a version is still learning about the target. Exploitation uses a flaw."

[[check.items]]
label = "Item 2"
question = """Searching a public log of every certificate issued, a tester finds one for vpn-bne.larkspur-freight.example, a name that appears nowhere on Larkspur's website.

Which kind of reconnaissance is it?"""
hint = "the name belongs to a live Larkspur host. Did the search reach that host, or anything of Larkspur's?"

[[check.items.options]]
text = "passive: she read another party's records"
correct = true
why = "The log is kept by others, so nothing reached Larkspur. Reading it is passive, however much it reveals."

[[check.items.options]]
text = "active, as it found a live Larkspur host"
why = "It found a name, from a third party's log. Nothing was sent to the host or to Larkspur."

[[check.items.options]]
text = "exploitation, as it exposed a host kept hidden"
why = "Exploitation uses a flaw to get in. She learned a name, without touching Larkspur's systems."

[[check.items.options]]
text = "scanning, as it turned up a host's name"
why = "Scanning sends probes to the target's addresses. A log search sends nothing to Larkspur."

[[check.items]]
label = "Item 3"
question = """Week one's rules of engagement allow passive steps only.

Which of these may the tester do in week one?"""
hint = "for each step, ask whether anything reaches a Larkspur system or a Larkspur person."

[[check.items.options]]
text = "ask ns1.larkspur-freight.example for all its records"
why = "That's Larkspur's own name server answering her, so it's active, however public DNS is."

[[check.items.options]]
text = "ping each address in 192.0.2.0/24 to see what's up"
why = "Each ping reaches Larkspur's network and can be logged: active."

[[check.items.options]]
text = "ring the help desk, posing as a new driver"
why = "The call reaches Larkspur's staff. That's active, and social engineering too."

[[check.items.options]]
text = "look up who holds 192.0.2.0/24 in the registry"
correct = true
why = "The address registry is a third party's public record, so nothing reaches Larkspur: passive."
+++
# Reconnaissance

## Concept

Before attacking, testers (and attackers) learn about the target. That's **reconnaissance**, and the exam names two kinds, split by one question: does anything reach the target's own systems or people?

- **Passive**: no. Everything comes from public or third-party sources: OSINT (part 1's **Sources of threat intelligence**) such as job ads and social media, business and address registers, public certificate logs, web archives, and DNS records held by others, such as a lookup site's history.
- **Active**: yes. The tester sends something to the target and reads what comes back: scanning its ports, connecting to a server to read its **banner** (the greeting naming its software), asking its own name server for records, or ringing its staff.

Passive leaves nothing in the target's logs. Active can be seen, so rules of engagement often allow it only from an agreed date.

## Example

A council's testers read a local newspaper's story about its new library kiosks, and a job ad asking for experience with the kiosks' software.

Neither reaches the council's systems or staff: that's **passive** reconnaissance.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Reading a mail server's greeting |
| 2 | A public certificate log |
| 3 | The one step allowed in a passive week |

Item 1: active is the only right pick: her connection reached Larkspur's server. Passive, because the greeting is public, is the tempting trap, but she had to connect to get it. One greeting read isn't a vulnerability scan, and knowing a version isn't exploitation.

Item 2: passive is the only right pick: the log is a third party's. Active, because it found a live host, is the tempting trap, but nothing reached Larkspur. Learning a name isn't exploitation, and a log search isn't scanning.

Item 3: the registry look-up is the only right pick: a third party's public record. Asking Larkspur's own name server is the tempting trap, as DNS is public, but Larkspur's server answers. A ping sweep and a call to the help desk reach Larkspur too.
