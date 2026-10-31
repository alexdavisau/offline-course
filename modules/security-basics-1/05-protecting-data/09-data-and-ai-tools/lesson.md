+++
key = "data-and-ai-tools"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "ask where the names end up once they're sent, whatever happens to the chat afterwards."
+++
# Data and AI tools

## Concept

Pasting data into a public AI chat service sends it outside the organisation. Depending on the service, it may be stored, read by the provider's staff, or used to train future models. Once sent, it can't be called back.

Before using an AI tool on work data:

1. **Classify first**: what level is this data?
2. **Use only the approved tool**: an organisation's approved AI service has an agreement about how data is handled.
3. **Remove or mask personal information** the task doesn't need.

The course **AI usage fundamentals** covers using AI assistants safely in more depth.

## Example

A vet clinic wants a summary of last month's online reviews. The practice manager removes reviewers' names and pets' names, then pastes the reviews into the AI tool the clinic has approved.

The summary is just as useful without the names, and nothing personal left the clinic: she **removed** what the task didn't need.

## Try it

Lucia wants a free public chatbot to summarise 200 customer complaints, which include customers' names. What comes first?

- **(a)** It's fine if she deletes the chat afterwards.
- **(b)** Remove the personal details, and use Larkspur's approved AI tool.
- **(c)** It's fine: the connection to the chatbot is encrypted.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: deleting the chat doesn't recall what was already sent. c fails: encryption protects the data on its way, not once the service has it.
