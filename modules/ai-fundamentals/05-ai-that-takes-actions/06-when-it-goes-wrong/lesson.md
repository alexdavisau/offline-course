+++
key = "when-it-goes-wrong"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']d\s+say|my\s+answer\s+is|(the\s+)?(order|answer)(\s+is)?:?|it[’']?s|it\s+is|i\s+would\s+say)\s+)*\(?c\)?(\s*,\s*(and\s+)?(then\s+)?|\s*;\s*|\s+(and\s+)?then\s+|\s+and\s+|\s*([<>]|/|-+>|=>|→|-+)\s*|\s+)\(?d\)?(\s*,\s*(and\s+)?(then\s+)?|\s*;\s*|\s+(and\s+)?then\s+|\s+and\s+|\s*([<>]|/|-+>|=>|→|-+)\s*|\s+)\(?a\)?(\s*,\s*(and\s+)?(then\s+)?|\s*;\s*|\s+(and\s+)?then\s+|\s+and\s+|\s*([<>]|/|-+>|=>|→|-+)\s*|\s+)\(?b\)?(\s*[,;:—-]+\s*(i\s.*|\p{L}{2,}.*)|\.(\s+(i\s|\p{L}{2,}).*)?|\s*\(.*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "an agent that is still running can keep making the problem bigger. What has to happen before anything else?"
+++
# When it goes wrong

## Concept

An agent can get it wrong: a message to the wrong person, a file changed that shouldn't have been. If it does, work through four steps in order:

1. **Stop it.** Pause it or turn it off, before it does more.
2. **Check what it changed.** What was sent, edited or deleted, and who or what it touched.
3. **Fix or undo.** Restore, correct or recall what you can, and tell anyone affected.
4. **Report it** to whoever owns the tool, so its access can be tightened and it doesn't happen to someone else.

Report it even if you have already fixed it. Reporting isn't blame; it's how the tool gets safer.

## Example

A council officer's agent double-books the town hall for Saturday. She switches the agent off, then lists every booking it touched, moves the clashing group to Sunday, and tells the council's IT team what happened.

## Try it

**Lena Brandt**'s agent starts sending the sale email to the wrong list. Here are four steps, out of order:

- **(a)** Fix or undo what it changed.
- **(b)** Report it to whoever owns the tool.
- **(c)** Stop it.
- **(d)** Check what it changed.

Put the steps in the right order. Type the four letters in order, for example: w, x, y, z.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c, d, a, b, in that order. The letters may be separated by commas, spaces, "then", "and", arrows (-> or →), < or >, and may be in brackets. Lead-ins such as "I think", "it's" and "the order is" (also stacked) are accepted, and a reason or short bracketed gloss may follow. Any other order fails: stopping comes first because a running agent keeps causing damage, you can't fix what you haven't found, and the report comes last, once you know what to say.
