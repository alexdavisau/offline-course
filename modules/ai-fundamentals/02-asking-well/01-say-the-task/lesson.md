+++
key = "say-the-task"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the answer is|answer:?)\s+)?((option)\s+)?\(?b\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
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

A gym manager types, "Help with the timetable." The assistant can't tell whether she wants a new timetable, a notice about changes, or advice.

She tries again: "Draft a one-week class timetable for the gym's new beginners' programme, to hand out to members."

Now it knows what to make (a timetable), its scope (one week, beginners' classes) and who it's for (members).

## Try it

**Mia Russo**, Bramble's store operations manager, wants help with next week's staff roster. She is choosing between three requests.

- **(a)** "Can you help me with the roster?"
- **(b)** "Draft a five-day roster for the Harbour Street store's six sales staff, for the staff-room noticeboard."
- **(c)** "Two people at Harbour Street are on leave next week, so the roster is a headache."

Which request states the task?

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, It's b, B, and b followed by a reason such as "b, because it says what to make and for whom"). a fails: it asks for help but not for anything in particular. c fails: it describes a problem, but nothing is asked for.
