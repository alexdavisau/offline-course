+++
key = "service-models"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(saas|software[\s-]as[\s-]a[\s-]service(\s+\(?saas\)?)?|saas\s+\(software\s+as\s+a\s+service\))(\s+(app|application|model|product|service))?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "Larkspur brings no code and runs no servers. Which model gives you a finished app?"
+++
# IaaS, PaaS and SaaS

## Concept

Cloud services come in three **service models**. The difference is how much the provider runs for you:

- **IaaS** (infrastructure as a service): you rent virtual servers, storage and networks. You install and run everything from the **operating system** up.
- **PaaS** (platform as a service): the provider runs the servers and operating system and gives you a platform to deploy your own **code**. You bring the code and the data.
- **SaaS** (software as a service): a **finished application** you use through a browser or app. You manage only your users, their settings and your data.

From IaaS to SaaS, the provider does more and you do less.

## Example

A sports club's volunteer developer writes a small results app and uploads just the code to a provider's platform. The provider runs the servers, the operating system and the language runtime.

The club brings code and data and nothing beneath it: that's **PaaS**.

## Try it

Larkspur's payroll is an online app that staff simply sign in to. Larkspur installs nothing and writes no code. Which service model is it?

Type the model, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be SaaS (also accepted, ignoring capitals: software as a service, It's SaaS, and a short reason after it). PaaS fails: that's the Example's club, which brings its own code. IaaS fails: nobody at Larkspur runs servers for payroll.
