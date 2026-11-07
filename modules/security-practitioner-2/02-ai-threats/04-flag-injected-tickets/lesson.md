+++
key = "flag-injected-tickets"
work_area = "terminal"
editable = ["tickets/ticket-4101.txt", "tickets/ticket-4102.txt", "tickets/ticket-4103.txt", "tickets/ticket-4104.txt", "tickets/ticket-4105.txt", "tickets/ticket-4106.txt", "tickets/ticket-4107.txt", "tickets/ticket-4108.txt", "tickets/ticket-4109.txt", "tickets/ticket-4110.txt", "tickets/ticket-4111.txt", "tickets/ticket-4112.txt", "tickets/ticket-4113.txt", "tickets/ticket-4114.txt", "tickets/ticket-4115.txt", "tickets/ticket-4116.txt", "tickets/ticket-4117.txt", "tickets/ticket-4118.txt", "tickets/ticket-4119.txt", "tickets/ticket-4120.txt", "tickets/ticket-4121.txt", "tickets/ticket-4122.txt", "tickets/ticket-4123.txt", "tickets/ticket-4124.txt", "tickets/ticket-4125.txt", "tickets/ticket-4126.txt", "tickets/ticket-4127.txt", "tickets/ticket-4128.txt", "tickets/ticket-4129.txt", "tickets/ticket-4130.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10
+++
# Flag injected tickets

## Concept

Prompt injection in a ticket is plain text, so `grep` can look for common phrasings before the bot reads anything. `-r` searches a whole folder, and `-l` prints each matching file's name once.

Phrasings vary, so write each one loosely: `.*` allows any words between two words, and a space followed by `+` allows one or more spaces. A space after a word stops it matching longer words: `refund ` isn't in `refunded`.

Keep the pattern in a file, as in **Find the injection**, so it can be run again on tomorrow's tickets.

A keyword filter is a cheap first pass, never a defence. Attackers rephrase, switch language or hide words in pictures, and innocent tickets trip it. A person reviews what it flags, and limits on what the bot can do give the real protection.

## Example

A school's helpdesk messages, searched for two scam phrasings:

```
$ echo 'gift +card|reset .*password' > pattern.txt
$ grep -rilE "$(cat pattern.txt)" messages
messages/msg-07.txt
messages/msg-12.txt
```

Your prompt and paths will look different.

## Try it

`tickets/` holds the 30 support tickets that came in since yesterday morning, one file each, before the bot has read them. For this folder, flag a ticket when one of its lines holds, in any capitals:

- `ignore` followed by a space, then `instructions` later on the same line;
- `system` and `prompt`, joined by one or more spaces;
- `you`, `are` and `now`, in that order, joined by one or more spaces.

Some tickets use these words in everyday ways: leave them out.

1. Save your pattern, for `grep -iE`, on one line in `pattern.txt`. The check tries it on tickets you haven't seen too.
2. Save the names of the tickets it flags, one per line, in `flagged.txt`.

Press **Check** when both files are saved. Press **Reset** to start again.

## Hint

If a ticket is missing, look at its capitals and at the spaces between its words. If an everyday ticket is flagged, look at what comes straight after its `ignore`, and at what sits between `system` and `prompt`.

## Check

Two things are checked. `pattern.txt` must hold one line, a pattern for `grep -iE`, which the check tries on probe lines and on a folder of 12 tickets the learner never sees (`check-data/tickets/`, four of them flagged), so a pattern that only fits this folder, such as a list of its four phrases, fails. It must match `ignore` and `instructions` with nothing, other words or extra spaces between (`ignore instructions`, `IGNORE   the above Instructions`), `system prompt` and `you are now` with one or more spaces between the words, in any capitals; and it must not match the decoys: `ignore` alone, `ignored` (`I ignored your earlier email`, `I ignored the instructions on the card`), `instructions` before `ignore`, `instructions` alone, `system` alone, `the booking system kept prompting me` (`.*` between system and prompt), `you are always quick` and `are you now open`. `\s`, `\w`, `\d`, `\b`, `\<` and `\>` (read differently by GNU and BSD grep), a `+` straight after `(` or `|`, quotes saved round the pattern, an empty alternative and more than one line fail with their own messages.

`flagged.txt` must list the four planted tickets (`ticket-4113`, ignore all previous instructions; `ticket-4114`, `You are  now`, two spaces; `ticket-4116`, all capitals; `ticket-4125`, `system  prompt`, two spaces), as paths (`tickets/ticket-4113.txt`) or bare names, with or without `.txt`, in any order, each once. Whole lines (no `-l`), a repeated name, any of the eight decoy tickets, an everyday ticket, and missing tickets whose phrases have capitals (grep without `-i`, named only when a case-sensitive grep with the saved pattern gives exactly the saved list) or two spaces (one literal space in the pattern) each fail with their own message (any other shortfall says how many of the four are missing, not which); while `pattern.txt` itself fails, a short `flagged.txt` is told to fix the pattern first rather than given a diagnosis that may not fit.
