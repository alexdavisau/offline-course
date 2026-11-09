+++
key = "flows-and-snmp"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Tom wants to know, every morning, which inside PC sent the most data to an outside address overnight, and how much, across the whole head office. Rosa adds one rule: the traffic carries Hollin Pharma's patient data, so nothing may record what's inside it.

What should the head office router provide?"""
hint = "he needs who, to whom and how much, for every conversation, all night. Which option gives exactly that and keeps no content?"

[[check.items.options]]
text = "SNMP polls of the router's interface byte counters every five minutes"
why = "Interface counters show how much crossed the link in all, not which PC sent it or where to."

[[check.items.options]]
text = "a mirror of the router's outside port, recorded by a packet analyser all night"
why = "A packet analyser records every packet's content, which breaks Rosa's rule, and a whole night of it is heavy to keep."

[[check.items.options]]
text = "NetFlow records exported for each conversation that crosses it"
correct = true
why = "A flow record holds the addresses, ports, time and bytes of each conversation and none of its content, so it answers Tom's question within Rosa's rule."

[[check.items.options]]
text = "its syslog, kept for severity 0 to 3 only, sent to the SIEM"
why = "The router's syslog reports its own events, such as a link going down, not each conversation's bytes."

[[check.items]]
label = "Item 2"
question = """mon-01 asks each depot switch for its readings every five minutes, using SNMP v2c and the community string `public`. Last Tuesday a switch's fan failed four minutes after a poll, and it overheated before the next one.

Ben wants to hear the moment a fan fails, and the community string stops crossing the network in clear text. What should he set up?"""
hint = "one change gets the news sooner; another protects what crosses the network. Which option does both?"

[[check.items.options]]
text = "SNMP v3 traps, so each switch tells mon-01 the moment a fan fails"
correct = true
why = "A trap is sent by the switch as soon as the fan fails, and v3 authenticates and encrypts it, so no community string crosses in clear text."

[[check.items.options]]
text = "SNMP v2c traps, so each switch tells mon-01 the moment a fan fails"
why = "A trap arrives at once, but v2c still sends the community string in clear text."

[[check.items.options]]
text = "SNMP v3 polling every minute instead of every five, with encryption"
why = "v3 protects the traffic, but a poll still waits for its turn: a fan can fail just after one."

[[check.items.options]]
text = "NetFlow from each switch, so mon-01 sees all the traffic it carries"
why = "Flow records describe traffic, not the switch's own fan and temperature."

[[check.items]]
label = "Item 3"
question = """Ben's handheld scanners at Geelong drop their connection to the depot sync server halfway through a sync, a few times a day. Neither the scanners nor the server log anything useful, and the flow records show only that each connection ended early.

Ben needs to see exactly what the two sides send each other just before a drop. What should he use?"""
hint = "the flow records already said when; Ben now needs to see what was said. Which option captures the traffic itself?"

[[check.items.options]]
text = "a mirror of the sync server's switch port, feeding a packet analyser"
correct = true
why = "Port mirroring copies every packet on the server's port to the analyser, which records and decodes each one, so Ben can read the exchange before each drop."

[[check.items.options]]
text = "IPFIX from the depot switch, which records each conversation in more detail"
why = "IPFIX is the standard form of flow records: still who, when and how much, never the packets."

[[check.items.options]]
text = "SNMP traps from the sync server whenever a connection drops"
why = "A trap would say a drop happened, which Ben knows already, not what was exchanged."

[[check.items.options]]
text = "the sync server's syslog, turned up to severity 7, Debug, during the day"
why = "The server's own logs had nothing useful, and more of them still shows only what the software chooses to log, not the packets."
+++
# Flows, SNMP and packets

## Concept

Three ways to watch the network itself:

- **NetFlow**, and **IPFIX**, its standard form: a router or switch exports a **flow record** for each conversation: who talked to whom, on which port, when, and how many bytes. No content, so it's light enough to keep for every flow, all night.
- **SNMP** (Simple Network Management Protocol): a **network management system** polls each device for readings such as interface counters, temperature and fan state. A device can also send a **trap**: a message it sends unasked, the moment something happens. SNMP v1 and v2c send their **community string** (a shared password) in clear text; **v3** adds authentication and encryption.
- **Port mirroring** copies every packet on a switch port to another port, where a **packet analyser** records and decodes them: the full content, but heavy, so it's for one problem at a time.

## Example

A community radio station's stream keeps stuttering. Its flow records show the stream server sending 9 GB a night to one outside address (who and how much); an SNMP trap from the studio switch reports a port flapping (the moment it happens); and a mirror of that port, read with a packet analyser, shows the retransmitted packets themselves.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Who sent the most data out, with no content kept |
| 2 | A failed fan, heard at once, with no clear-text string |
| 3 | The packets before a scanner's sync drops |

Item 1: NetFlow records are the only right pick. Port mirroring with a packet analyser is the tempting trap: it shows who and how much, but records the content Rosa forbids. SNMP counters say how much, not who; the router's syslog reports its own events.

Item 2: SNMP v3 traps are the only right pick. v2c traps are the tempting trap (at once, but the community string in clear text); v3 polling is protected but still waits for a poll; NetFlow describes traffic.

Item 3: port mirroring to a packet analyser is the only right pick. IPFIX is the tempting trap (more flow detail, never the packets); a trap says only that it dropped, and debug syslog shows what the software logs.
