+++
key = "cloud-characteristics"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(rapid(ly)?\s+elastic(ity)?|elastic(ity)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the point is capacity growing and shrinking with demand, not how it's billed."
+++
# What makes it a cloud

## Concept

**Cloud computing** means using computing (servers, storage, software) over a network, from a provider's pool, instead of owning it all. The US standards body NIST names five characteristics:

| Characteristic | Meaning |
|---|---|
| **On-demand self-service** | you set things up yourself, without asking anyone |
| **Broad network access** | reachable over the network from many kinds of device |
| **Resource pooling** | many customers share the provider's hardware |
| **Rapid elasticity** | capacity grows and shrinks quickly with demand |
| **Measured service** | use is metered, and you pay for what you use |

## Example

A council rents servers by the hour for its online forms. In a quiet month it uses 200 server-hours; at rates time, 900. Its bill follows the meter, month by month.

Paying for exactly what's used, as metered, is **measured service**.

## Try it

Larkspur's booking system adds servers automatically in the Christmas rush and drops them again in January. Which characteristic is that?

Type its name, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be rapid elasticity (also accepted, ignoring capitals: elasticity, elastic, rapidly elastic, It's rapid elasticity, and a short reason after it). Measured service fails: that's the Example's council paying by the meter; the Try it is about capacity growing and shrinking. Resource pooling and self-service fail.
