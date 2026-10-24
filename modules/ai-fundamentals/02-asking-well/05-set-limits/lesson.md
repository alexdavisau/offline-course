+++
key = "set-limits"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "when a figure isn't in the table, what will the assistant do unless it is told otherwise?"
+++
# Set limits

## Concept

An assistant fills gaps with plausible text. You can narrow what it does by setting **limits**:

- what to avoid ("no jargon", "don't name any students");
- what to do when it's unsure ("say so", "leave a gap marked [to confirm]", "ask me").

Without a limit like that, the assistant may fill a gap rather than admit it. You can also limit where it draws from: tell it to work only from what you've pasted, and you have something you can check.

Limits lower the risk; they don't remove it. You still read the result.

## Example

A school secretary asks an assistant to turn her notes into a newsletter item.

She adds two lines:

- "Don't name any students."
- "If the notes leave out a detail, write [to confirm] instead of filling it in."

The draft comes back with [to confirm] where the notes were silent, so she can see exactly what to chase.

## Try it

**Grace Liu**, Bramble's finance analyst, pastes a table of last quarter's store sales and asks for a summary paragraph. She wants every figure in the summary to come from her table and nowhere else.

Which line should she add?

- **(a)** "Be accurate, double-check every figure, and don't make any mistakes in the summary."
- **(b)** "If a figure is missing, give your best estimate so the summary is complete."
- **(c)** "Use only the figures in the table. If one isn't there, say so instead of guessing."

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c or I think c, and c followed by a reason). a fails: an assistant can't be ordered into being accurate, and the line says nothing about where the figures come from. b fails: it invites the assistant to make up figures.
