+++
key = "what-a-catalogue-does"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(to\s+)?(helps?\s+(them|people|her|him|you)\s+)?(understand(ing)?)(\s+(it|the\s+(data|column)))?'''
match = "regex"
hint = "they've already found the column. Are they learning what it means, or deciding whether to rely on it?"
+++
# What a catalogue does

## Concept

A **data catalogue** is a searchable list of an organisation's data, with the metadata attached. It does three jobs:

1. **Find**: search for data by name, topic or owner.
2. **Understand**: read what a table or column means, and what it leaves out.
3. **Trust**: see whether someone vouches for it, or warns against it.

A catalogue is only as useful as its metadata. It's an instrument: the real work is getting people to use it, and to fix it when it's wrong. (In Alation, the page for one table or column is its *catalog page*.)

## Example

A library's catalogue page for its `loans` table:

![A catalogue page for loans: a search box (Find), a description (Understand), an Endorsed badge (Trust), an owner and five columns.](assets/catalogue-page.png)

| Job | On the page |
|---|---|
| Find | the search box: "loans" brings this page up |
| Understand | the description: "One row per book borrowed. Excludes inter-library loans." |
| Trust | the **Endorsed** badge |

The page also names an owner and lists the columns with their types.

## Try it

An analyst opens the catalogue page for the café's `total` column and reads its description: "**Excludes refunds.**"

Which of the three jobs is the catalogue doing for her: find, understand or trust? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be understand (also accepted: understanding, to understand, understand it, help her understand). Find and trust fail.
