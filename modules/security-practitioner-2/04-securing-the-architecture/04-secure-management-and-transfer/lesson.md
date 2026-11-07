+++
key = "secure-management-and-transfer"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Last month a cabling loop at the Sydney depot flooded the network, and every switch stopped answering. Sam couldn't sign in to any of them to find the loop, because his SSH sessions crossed the same flooded network. The switches' management ports sit on VLAN 99, on the same switches as everyone else.

Which change would let Sam reach the switches next time?"""
hint = "Sam's sessions already were encrypted, and VLAN 99 was already separate in the switches' settings. What did they still share with the flood?"

[[check.items.options]]
text = "VLAN 99 kept, with a stricter rule on who may reach it"
why = "Still the same switches and cables as the flood: in-band, however strict the rule."

[[check.items.options]]
text = "a separate management network, reaching each switch's console"
correct = true
why = "Out-of-band management uses a path the users' traffic never touches, so it still works when that network is down."

[[check.items.options]]
text = "a jump server on the office network, used for every switch sign-in"
why = "The jump server's sessions would cross the same flooded network."

[[check.items.options]]
text = "SSH keys in place of passwords for every switch sign-in"
why = "Stronger sign-in, same path: the sessions still can't get through a flooded network."

[[check.items]]
label = "Item 2"
question = """A new supplier will send its manifests to Larkspur every night, from its own system. Its system can't do SSH. It can do FTP, and it can check a server's certificate.

Hollin's auditor wants the login and the manifests encrypted from the supplier's system all the way to Larkspur's server. Which should Larkspur ask for?"""
hint = "SFTP and FTPS sound alike. Which one rides on SSH, and which on TLS?"

[[check.items.options]]
text = "FTPS, with TLS from the supplier's system to Larkspur"
correct = true
why = "FTPS is FTP with TLS added, which this system can do, and it encrypts the login and the files the whole way."

[[check.items.options]]
text = "SFTP, the usual secure choice for file transfer"
why = "SFTP runs over SSH, which the supplier's system can't do."

[[check.items.options]]
text = "plain FTP, sent through a VPN from the supplier's network"
why = "Only the tunnel's leg is encrypted: on each side's own network the login and the files travel in clear text."

[[check.items.options]]
text = "an end-to-end encrypted chat app, with the manifests attached"
why = "Built for people messaging each other, not for one system sending files to another every night."

[[check.items]]
label = "Item 3"
question = """Rosa sets up a group chat for Hollin incidents. The chat app encrypts every message with TLS between each phone and the provider's servers, where the history is kept so new phones can load it.

Hollin's contract says the chat provider must be unable to read the messages. What does the chat need?"""
hint = "TLS protects each hop to the server. Who can read a message while it sits at the provider?"

[[check.items.options]]
text = "nothing more: TLS already encrypts every message"
why = "TLS ends at the provider's servers. There the messages are readable, and the history is kept."

[[check.items.options]]
text = "end-to-end encryption, its keys only on members' phones"
correct = true
why = "Only the members' devices can decrypt, so the provider carries and stores messages it can't read."

[[check.items.options]]
text = "a VPN on each member's phone, all the way to the provider"
why = "A VPN ends at the provider too: the messages are still readable there."

[[check.items.options]]
text = "the history kept encrypted, with the provider's own key"
why = "If the provider holds the key, the provider can read the messages."
+++
# Secure management and transfer

## Concept

Three ways to keep sensitive traffic safe:

- **Out-of-band management**: admins reach switches, routers and firewalls over a path of their own, such as a separate management network or a console port, not the network that carries users' traffic. Admin access still works when that network is down or under attack. **In-band** management, even on its own VLAN, shares the users' switches and cables.
- **Secure file transfer**: **SFTP** runs over SSH, on one port, with keys or passwords. **FTPS** is FTP with TLS added, checked with certificates. Both encrypt the login and the files. Plain FTP through a VPN is protected only inside the tunnel.
- **End-to-end encrypted messaging**: only the sender's and recipients' devices hold the keys, so the provider carrying the messages can't read them. TLS to a server protects each hop, but the server can read everything.

## Example

A community radio station's presenters upload their shows by SFTP. Their old app also offered "FTP with TLS". The station's server only runs SSH, so **SFTP** is the one that works; the other is FTPS, a different protocol that just sounds alike.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Management that still works when the users' network doesn't |
| 2 | Choosing between SFTP and FTPS |
| 3 | What end-to-end encryption adds to TLS |

Item 1: a separate management network with console access is the only right pick: out-of-band, so the flood can't reach it. A stricter rule on VLAN 99 is the tempting trap (still in-band, on the same switches); a jump server and SSH keys still cross the flooded network. Item 2: FTPS is the only right pick: FTP with TLS, which the supplier can do. SFTP is the tempting trap (it needs SSH); FTP through a VPN is clear text on each side's network; a chat app isn't a system-to-system transfer. Item 3: end-to-end encryption is the only right pick: the keys stay on the members' phones. "TLS already" is the tempting trap (TLS ends at the provider); a VPN also ends there, and a key the provider holds lets it read.
