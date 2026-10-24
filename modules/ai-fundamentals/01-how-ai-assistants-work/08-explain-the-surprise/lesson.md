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
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|no\s+|missing\s+)?context((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|daniel|lena|mia|sam)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "was the information ever in this conversation at all?"

[[check.items]]
label = "Incident b: the idea"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(a\s+|the\s+)?hallucination((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|daniel|lena|mia|sam)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "check the list of terms: what do we call a made-up answer that looks real?"

[[check.items]]
label = "Incident c: the idea"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(a\s+|the\s+)?context[\s-](window([\s-]limit)?|limit)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|daniel|lena|mia|sam)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "the instruction was given earlier in this same chat. What happened to it?"

[[check.items]]
label = "Incident d: the idea"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(a\s+|the\s+)?(training\s+)?cut[\s-]?off(\s+date)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|daniel|lena|mia|sam)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "think about when the assistant stopped learning."

[[check.items]]
label = "Incident e: the idea"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((no|lack\s+of|a\s+lack\s+of|the\s+lack\s+of|a|the)\s+)?memory(\s+between\s+chats)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|daniel|lena|mia|sam)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "the earlier chat is over. What does a new chat carry across?"

[[check.items]]
label = "Stretch: the incident where the assistant had what it needed and was still wrong (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
optional = true
hint = "in which incident was nothing missing that you could have supplied, so the answer still needs checking elsewhere?"
+++
# Project: explain the surprise

## Concept

This is the chapter's project. There's no new idea in it. Five things go oddly at Bramble. For each one, you'll name the idea from this chapter that explains it.

## Example

One incident at a gym:

A gym manager asks an assistant for a name for the new spin class and gets "Pedal Power". She asks the identical question again and gets "Cycle Storm".

Nothing is wrong with either answer. The same request can simply give a different answer each time, and the term for that is in the list below.

| Box | Answer |
|---|---|
| Incident p | varies |

Ask what the assistant had in front of it, and whether anything changed between the two tries.

## Try it

The terms to choose from:

- **hallucination**: a made-up answer that looks real;
- **cut-off**: the assistant's training stopped at a date;
- **context**: what the assistant can see in this conversation;
- **context limit**: the conversation grew too long for everything in it to be used;
- **memory**: whether anything carries over between chats;
- **varies**: the same request gives different answers.

Five incidents at Bramble. For each one, type the one term that explains it. A term can fit more than one incident, and some terms fit none. Each incident has one term that fits it.

- **(a)** **Daniel** types, "Draft a reply to the customer who emailed about the cracked teapot this morning." He has pasted and attached nothing. The assistant answers, "I can't see that email. Could you paste it in?" Daniel is surprised, because he can see the email on his own screen.
- **(b)** **Lena** asks for three published articles about kitchen trends to link in a newsletter. The assistant lists three titles with authors and websites, and a sentence from each. She searches for them and none of the three exist.
- **(c)** **Mia** spent a long chat planning the spring sale. Early in that same chat she said the sale excludes clearance lines. Hours later, the assistant's drafts include clearance lines in the discount, though it followed her rule at first.
- **(d)** **Lena** asks about the newest release of a design tool Bramble uses. Search is off, and the assistant's training ended before that release. It describes an older version and none of the newer features.
- **(e)** On Monday, **Sam Patel**, Bramble's IT and security lead, spent twenty minutes telling the assistant how Bramble writes incident reports. On Tuesday he opens a new chat and asks for a report "the way we did it". The assistant asks what he means. No memory feature is on.

Fill in the boxes. Type the term.

**Stretch goal:** in which one incident did the assistant have everything it needed and still produce something false? Type the letter. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For each incident, ask: what did the assistant have in front of it? Was it never given the information, given it and then lost it, or given it in a different chat?

## Check

Five required boxes and one stretch, each matched on its own, ignoring capitals:

- a: context (also the context, no context, missing context; context limit, memory, hallucination and cut-off fail);
- b: hallucination (also a hallucination);
- c: context limit (also context window, context window limit, context-limit; plain context fails);
- d: cut-off (also cutoff, cut off, training cut-off, the training cutoff);
- e: memory (also no memory, no memory between chats);
- stretch: the letter b (also (b), b), option b, incident b, It's b). The other incidents would each have been put right by supplying the missing information.

Every answer may be followed by a short reason. It draws on: An assistant predicts the next word; Fluent is not the same as true; The training cut-off; The context: what the assistant can see; The context has a limit; A new chat starts blank; and The same question can give different answers.
