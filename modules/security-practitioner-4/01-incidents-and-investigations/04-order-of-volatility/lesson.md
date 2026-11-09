+++
key = "order-of-volatility"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """`bkg-02` is still running, cut off by its firewall. Sam has time to collect one thing before the next step, which may well crash it, and its logs also go to the central collector.

What should he collect first?"""
hint = "which of these is gone the moment the server stops, and which survive a crash?"

[[check.items.options]]
text = "the contents of its RAM"
correct = true
why = "Memory is lost the moment the server stops, and holds the running processes, network connections and anything the malware never wrote to disk. Nothing here is more volatile."

[[check.items.options]]
text = "its swap file"
why = "The swap file sits on disk and survives a crash. It can wait until after memory."

[[check.items.options]]
text = "the log files on its own disk"
why = "Files on disk survive a crash. They come after memory and temporary files."

[[check.items.options]]
text = "the copies of its logs held on the central collector"
why = "The collector's copies are on another machine and survive whatever happens to bkg-02, so they're among the last to collect."

[[check.items]]
label = "Item 2"
question = """Sam has the memory dump. `bkg-02` is due to be rebooted in an hour, and he can collect one more thing before then.

Which should it be?"""
hint = "a reboot wipes one of these and leaves the others. Which?"

[[check.items.options]]
text = "an image of its whole disk"
why = "The disk survives a reboot. Its image can come after the files that won't."

[[check.items.options]]
text = "the contents of /tmp"
correct = true
why = "Temporary file systems are cleared at a reboot, and malware often works from them. RFC 3227 puts them straight after memory."

[[check.items.options]]
text = "the logs on the central collector"
why = "The collector's copies don't depend on bkg-02 at all; they can be exported any time."

[[check.items.options]]
text = "last night's backup"
why = "Backups are archival media, the least volatile of all, and they don't change when bkg-02 reboots."

[[check.items]]
label = "Item 3"
question = """A booking customer's lawyer writes that she intends to sue over the leak. The booking team's mailboxes automatically delete mail older than 90 days, and the messages about bkg-02's last change are 80 days old.

What does Rosa need in place this week?"""
hint = "finding and handing over the mail comes later. What makes sure it still exists by then?"

[[check.items.options]]
text = "e-discovery, to find and produce the relevant messages"
why = "E-discovery finds and hands over records for the case, but it comes later, and by then the messages may have been deleted."

[[check.items.options]]
text = "a one-off export of each mailbox to the file server"
why = "An export saves today's mail, but the automatic deletion keeps running on everything after it, and nothing marks the export as held for the case."

[[check.items.options]]
text = "a chain-of-custody log for each message"
why = "A custody log records who handled evidence. It doesn't stop the messages being deleted first."

[[check.items.options]]
text = "a legal hold, suspending the automatic clean-up"
correct = true
why = "A legal hold suspends normal deletion for records that may be needed in legal proceedings, so the mail survives until e-discovery needs it."
+++
# The order of volatility

## Concept

**Preservation** means keeping evidence before it's lost. Collect the most **volatile** (shortest-lived) first. RFC 3227 gives the order:

1. CPU registers and cache;
2. **memory**, which holds the process table, network connections and routing and ARP tables;
3. temporary file systems, such as `/tmp`;
4. disk;
5. remote logging and monitoring data;
6. physical configuration and network topology;
7. archival media, such as backups.

Some lists show network state and processes as a step after memory; they live in memory, so a memory dump captures them.

Two legal terms: a **legal hold** suspends normal deletion for records that may be needed in legal proceedings. **E-discovery** is finding and producing those electronic records for the case.

## Example

A café chain's till server is compromised. Its contractor dumps the RAM, copies the temporary files, then images the disk. The cloud log service's copies come last: they don't vanish if the server goes down.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | The first thing to collect from a running server |
| 2 | The next thing, before a reboot |
| 3 | Keeping mail that's due to be deleted |

Item 1: the RAM is the only right pick. The swap file is the tempting trap, but it's on disk and survives a crash; the local logs and the collector's copies outlast it too.

Item 2: `/tmp` is the only right pick. The disk image is the tempting trap: important, but it survives the reboot. The collector's logs and the backup don't depend on bkg-02 at all.

Item 3: a legal hold is the only right pick. E-discovery is the tempting trap: it comes later, once the mail is safe. A one-off export misses later mail and isn't held; a custody log doesn't stop deletion.
