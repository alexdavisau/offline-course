+++
key = "availability"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "nothing was read and nothing was changed. What could customers not do?"
+++
# Availability: there when it's needed

## Concept

**Availability** means systems and information are there when the right people need them.

It fails when people who should be able to use something can't: a website down, a file locked, a phone line jammed, a server that's died with no spare.

One deliberate attack on availability has its own name. A **denial of service** floods a service with so much fake traffic that real users can't get through. Nothing is stolen and nothing is changed; the service is simply out of reach. **Ransomware** is another attack on availability: malicious software that scrambles an organisation's files and demands payment to unscramble them.

Availability matters as much as the other two. Information that's secret and accurate is still useless if nobody can reach it when the work needs doing.

## Example

A vet clinic's phone booking line stops working one morning because of a fault at the phone company. Pet owners can't book appointments until the afternoon.

No records were seen or changed. The service wasn't there when people needed it: an **availability** failure, and an accidental one, not a denial of service.

## Try it

At the busiest time of the week, Larkspur's online booking system is flooded with fake traffic, and real customers can't make bookings. Which property has failed?

- **(a)** confidentiality
- **(b)** integrity
- **(c)** availability

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c, and c followed by a reason). a fails: nobody saw anything they shouldn't. b fails: no booking was changed.
