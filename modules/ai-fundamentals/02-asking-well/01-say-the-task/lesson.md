+++
key = "say-the-task"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|answer:?)\s+)?((it[’']?s|it\s+is)\s+)?((option)\s+)?\(?b\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "a request can describe a problem without asking for anything. Which one says what to produce, and for whom?"
+++
# Start with the task

## Concept

An assistant does what the words in your request tell it to. If they don't say what you want made, it guesses, and the guess could be a list, a letter or an essay.

So start with the **task**: what you want produced, and who it's for. A clear task usually has a verb (draft, summarise, compare, list) and a thing (a roster, an email, a table).

People call what you type a *prompt*. In this course it's your **request**.

A vague request isn't wrong, but it invites a guess. A request that states the task gets a draft you can start from.

## Example

A school librarian types, "Help with the reading list." The assistant can't tell whether she wants a new list, a review of the old one, or advice.

She tries again: "Draft a one-page list of ten picture books for Year 2 families to read over the holidays."

Now it knows what to make (a list), its scope (ten picture books) and who it's for (families).

## Try it

**Mia Russo**, Bramble's store operations manager, wants help with next week's staff roster. She is choosing between three requests.

- **(a)** "Can you help me work out the roster for next week at the Harbour Street store?"
- **(b)** "Draft a five-day roster for Harbour Street's six sales staff, for the noticeboard."
- **(c)** "Two people at Harbour Street are on leave next week, so the roster is a headache."

Which request states the task?

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, It's b, B, and b followed by a reason such as "b, because it says what to make and for whom"). a fails: it asks for help but not for anything in particular. c fails: it describes a problem, but nothing is asked for.
