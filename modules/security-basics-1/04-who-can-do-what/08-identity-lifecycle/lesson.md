+++
key = "identity-lifecycle"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what should have happened to her old access when she moved?"
+++
# Joiners, movers and leavers

## Concept

Access has a life cycle that follows the person:

- **Joiner**: someone starts. **Provision** the access for their role, on day one.
- **Mover**: someone changes job. Add the new role's access **and remove the old role's**.
- **Leaver**: someone goes. **Deprovision** their access promptly, ideally on their last day.

On top of that, run regular **access reviews**: managers check who has what and confirm it's still needed.

The step most often missed is removing old access when someone moves. Access then builds up over the years, which is called **privilege creep**.

## Example

A local council moves a worker from the rates team to the parks team. On her first day in parks, IT gives her the parks booking system and removes her access to rates records.

The old access went when the new access came. That's a **mover** handled well.

## Try it

**Nadia Kovac** moved from customer service to operations manager six months ago. She still has her customer service access as well as her new operations access. What is this?

- **(a)** least privilege
- **(b)** privilege creep
- **(c)** separation of duties

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: least privilege is the goal she's drifted from. c fails: no single task has been split between people.
