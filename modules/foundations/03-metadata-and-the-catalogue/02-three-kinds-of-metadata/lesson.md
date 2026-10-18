+++
key = "three-kinds-of-metadata"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?operational(\s+metadata)?'''
match = "regex"
hint = "it describes what happened when the table last ran, not its structure or its meaning."
+++
# Three kinds of metadata

## Concept

Metadata comes in three kinds:

| Kind | Describes | For example |
|---|---|---|
| **Technical** | structure | column names, types, keys |
| **Business** | meaning and responsibility | a description, a business term, an owner |
| **Operational** | activity | when it last loaded, how many rows it had, who queried it |

Each kind answers a different question, so a useful description of a table has some of all three.

## Example

A library's catalogue entry for a book:

- shelf code `741.5 SAT`: **technical** (where and how it's stored);
- "a graphic novel for teenagers": **business** (what it is for);
- "borrowed 14 times last month": **operational** (what has happened to it).

## Try it

The café's `orders` table has this note: "**Last loaded at 02:10 today, 124 rows.**"

Which kind of metadata is that: technical, business or operational? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be operational (also accepted: Operational, operational metadata, it's operational, with a straight or curly apostrophe, and it is operational). Technical (the row count tempts) and business fail.
