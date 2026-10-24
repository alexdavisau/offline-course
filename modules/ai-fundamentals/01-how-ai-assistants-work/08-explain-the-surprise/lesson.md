+++
key = "explain-the-surprise"
work_area = "answer"
project = true
builds_on = ["predicts-the-next-word", "plausible-not-true", "training-cutoff", "the-context", "context-has-a-limit", "no-memory-between-chats", "answers-vary"]

[check]
type = "answers"

[[check.items]]
label = "Incident a: the idea"
match = "regex"
expected = '''(?i)((it[’']?s|it is|this is|that[’']?s|that is)\s+)?(the\s+|a\s+)?context(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
hint = "was the information ever in this conversation at all?"

[[check.items]]
label = "Incident b: the idea"
match = "regex"
expected = '''(?i)((it[’']?s|it is|this is|that[’']?s|that is)\s+)?(a\s+|the\s+)?hallucination(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
hint = "check the list of terms: what do we call a made-up answer that looks real?"

[[check.items]]
label = "Incident c: the idea"
match = "regex"
expected = '''(?i)((it[’']?s|it is|this is|that[’']?s|that is)\s+)?(a\s+|the\s+)?context[\s-](window[\s-])?limit(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
hint = "the instruction was given earlier in this same chat. What happened to it?"

[[check.items]]
label = "Incident d: the idea"
match = "regex"
expected = '''(?i)((it[’']?s|it is|this is|that[’']?s|that is)\s+)?(a\s+|the\s+)?(training\s+)?cut[\s-]?off(\s+date)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
hint = "think about when the assistant stopped learning."

[[check.items]]
label = "Incident e: the idea"
match = "regex"
expected = '''(?i)((it[’']?s|it is|this is|that[’']?s|that is)\s+)?((no|lack\s+of|a\s+lack\s+of|the\s+lack\s+of|a|the)\s+)?memory(\s+between\s+chats)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
hint = "the earlier chat is over. What does a new chat carry across?"

[[check.items]]
label = "Stretch: the incident a fresh chat would fix (a letter)"
match = "regex"
expected = '''(?i)((it[’']?s|it is|the answer is|answer:?)\s+)?(option\s+)?\(?c\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
optional = true
hint = "which incident built up as the chat went on?"
+++
# Project: explain the surprise

## Concept

This is the chapter's project. There's no new idea in it. Five things go oddly at Bramble. For each one, you'll name the idea from this chapter that explains it.

## Example

A different set of incidents, at a school:

- **(p)** A teacher asks an assistant for the date of this year's sports carnival. It confidently gives a date, but the carnival is on another day.
- **(q)** A teacher asks the same question twice and gets two different dates.

One box filled in:

| Box | Answer |
|---|---|
| Incident q | varies |

## Try it

The terms to choose from:

- **hallucination**: a made-up answer that looks real;
- **cut-off**: the assistant's training stopped at a date;
- **context**: what the assistant can see in this conversation;
- **context limit**: the conversation grew too long for everything in it to be used;
- **memory**: whether anything carries over between chats;
- **varies**: the same request gives different answers.

Five incidents at Bramble. For each one, type the one term that explains it. Each term fits only one incident, and one term isn't used.

- **(a)** **Daniel** types, "Draft a reply to the customer who emailed about the cracked teapot this morning." He has pasted and attached nothing. The assistant answers, "I can't see that email. Could you paste it in?" Daniel is surprised, because he can see the email on his own screen.
- **(b)** **Lena** asks for three published articles about kitchen trends to link in a newsletter. The assistant lists three titles with authors and websites, and a sentence from each. She searches for them and none of the three exist.
- **(c)** **Mia** spent a long chat planning the spring sale. Early in that same chat she said the sale excludes clearance lines. Hours later, the assistant's drafts include clearance lines in the discount, though it followed her rule at first.
- **(d)** **Lena** asks about the newest release of a design tool Bramble uses. Search is off, and the assistant's training ended before that release. It describes an older version and none of the newer features.
- **(e)** On Monday, **Sam Patel** spent twenty minutes telling the assistant how Bramble writes incident reports. On Tuesday he opens a new chat and asks for a report "the way we did it". The assistant asks what he means. No memory feature is on.

Fill in the boxes. Type the term.

**Stretch goal:** which one incident would starting a fresh chat have fixed, because the trouble built up as the chat went on? Type the letter. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For each incident, ask: what did the assistant have in front of it? Was it never given the information, given it and then lost it, or given it in a different chat?

## Check

Five required boxes and one stretch, each matched on its own, ignoring capitals:

- a: context (also the context; context limit, memory, hallucination and cut-off fail);
- b: hallucination (also a hallucination);
- c: context limit (also context window limit, context-limit; plain context fails);
- d: cut-off (also cutoff, cut off, training cut-off, the training cutoff);
- e: memory (also no memory, no memory between chats);
- stretch: the letter c (also (c), c), option c, It's c).

Every answer may be followed by a short reason. It draws on: An assistant predicts the next word; Fluent is not the same as true; The training cut-off; The context: what the assistant can see; The context has a limit; A new chat starts blank; and The same question can give different answers.
