+++
key = "application-testing"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(threat[\s-]?model(l?ing|s)?(\s+(exercise|session|review|workshop))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "no code exists yet, so it can't be reading or running code."
+++
# Testing applications

## Concept

Software is tested for security at different stages:

- **Threat modelling**, at design time, before code exists: the team looks at the design and lists what could go wrong and what an attacker could try, then designs defences in.
- **Static analysis** reads the code without running it, looking for known kinds of mistake.
- **Dynamic analysis** tests the application while it runs, sending it unexpected input and watching how it behaves.
- **Vulnerability scanning** of the running application checks it against known weaknesses, as for any system.

Fixing a problem found at design time costs far less than fixing it after release.

## Example

A vet clinic's developer runs a tool over the booking app's source code before every release. Without running the app, it flags a place where a customer's typed input goes straight into a database query.

Reading the code without running it: that's **static analysis**.

## Try it

Before any code is written, Larkspur's developers review the design of a new tracking app and list what an attacker could try against it. What's this called?

Type its name, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be threat modelling (also accepted, ignoring capitals: threat modeling, threat model, threat-modelling, It's threat modelling, and a short reason after it). Static analysis fails: that's the Example's tool, and here no code exists yet. Dynamic analysis and penetration testing fail: there's nothing running to test.
