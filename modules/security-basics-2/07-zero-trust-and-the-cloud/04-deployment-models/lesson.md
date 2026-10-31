+++
key = "deployment-models"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(hybrid(\s+cloud)?(\s+model)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "two different kinds of cloud are joined together. What's the name for that mix?"
+++
# Public, private, community and hybrid

## Concept

A **deployment model** says who the cloud is for and where it lives:

- **Public cloud**: a provider's cloud, shared by many unrelated customers.
- **Private cloud**: used by one organisation only, in its own data centre or run for it by a provider.
- **Community cloud**: shared by several organisations with common needs, such as a group of hospitals.
- **Hybrid cloud**: two or more of these, connected, so data and work can move between them.

**Multi-cloud** is different: using services from more than one public provider, not necessarily connected.

## Example

Six local councils in one region set up a shared cloud for their rates and planning systems. Only those councils use it, and they agree its rules together.

Several organisations with common needs, sharing one cloud: that's a **community** cloud.

## Try it

Larkspur runs its booking system in a public cloud and keeps its payroll records in its own data centre, and the two are connected. Which deployment model is that?

Type the model, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be hybrid (also accepted, ignoring capitals: hybrid cloud, It's hybrid, and a short reason after it). Community fails: that's the Example's councils. Public and private each describe only half of it. Multi-cloud fails: that's several public providers.
