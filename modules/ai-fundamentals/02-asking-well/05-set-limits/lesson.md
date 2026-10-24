+++
key = "set-limits"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|answer:?)\s+)?((it[’']?s|it\s+is)\s+)?((option)\s+)?\(?c\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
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
- **(c)** "Use only the figures in the table. If one isn't there, say so."

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, It's c, C, and c followed by a reason). a fails: an assistant can't be ordered into being accurate, and the line says nothing about where the figures come from. b fails: it invites the assistant to make up figures.
