+++
key = "exam-format"
work_area = "answer"

[check]
type = "answer"
expected = "0.9"
match = "number"
hint = "take the PBQs' minutes off the 90 first, then share what's left among the questions still to answer."
+++
# The exam's format

## Concept

This course prepares you for **CompTIA Security+ (SY0-801)**. As published when this lesson was written:

- **At most 90 questions** in **90 minutes**.
- **Multiple choice**, and **performance-based questions** (**PBQs**): short tasks such as filling in firewall rules or reading logs.
- A pass is **750** on a scale of **100 to 900**.

Exam details change, so check [comptia.org](https://www.comptia.org) before you book.

PBQs often come first and take longest. Pace the rest from what's left:

```
minutes each = (90 − PBQ minutes)
               ÷ questions left
```

Don't stall on one question. **Flag it and move on**: an answer you're unsure of, or a PBQ that's eating your time, can be marked and revisited at the end, once every quick mark is banked.

## Example

Suppose four PBQs take 30 minutes, and 86 questions are left:

```
(90 − 30) ÷ 86 = 60 ÷ 86
               = 0.698
```

That's about **0.7** minutes, a little over 40 seconds, for each.

## Try it

Your exam has 90 questions. The three PBQs at the start take you 15 minutes in all. How many minutes can you give each of the 87 questions left, if you use the whole 90 minutes?

Type the minutes to one decimal place, then press **Check**. Press **Reset** to clear your answer.

## Hint

The time left is what the PBQs didn't use. Round only at the end.

## Check

The answer must be 0.9, as a number (0.9, 0.9 minutes and about 0.9 pass): (90 − 15) ÷ 87 = 75 ÷ 87 = 0.862, which is 0.9 to one decimal place.

- 1.0 and 1.03 fail: 90 ÷ 87, the PBQs' 15 minutes never taken off.
- 0.8 and 0.83 fail: 75 ÷ 90, the time left shared among all 90 questions, though the three PBQs are done.
- 52 and 51.7 fail: that's seconds (0.862 × 60). The question asks for minutes.
- 0.86 and 0.862 fail: not to one decimal place.
- 0.8 also comes from rounding too early, 87 to 90 first (75 ÷ 90); and 1 fails if you round 0.862 to a whole minute.
- 5 fails: 15 ÷ 3, the PBQs' minutes each, not the other questions'.
- 75 and 87 fail: the minutes left and the questions left, not yet divided.
