+++
key = "layers"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((osi\s+)?layer\s+)?(3|three)(\s*[,(—-]?\s*(the\s+)?network(\s+layer)?\)?)?|l3|network(\s+layer)?(\s*\(?(layer\s+)?(3|three)\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "a router works between networks, using addresses that reach across them. Which row's job is that?"
+++
# Networks work in layers

## Concept

This course follows **Security basics, part 1** (**What we are protecting**, **Risk and controls**, **Rules, ethics and measurement**, **Who can do what** and **Protecting data**). Its ideas are used here without being taught again.

A network moves data in **layers**. Each layer has one job and hands the data to the layer above or below. The **OSI model** names seven:

| Layer | Its job |
|---|---|
| 7 application | the program's own messages |
| 6 presentation | formats, encryption |
| 5 session | keeping a conversation open |
| 4 transport | delivery between programs |
| 3 network | addresses and routes between networks |
| 2 data link | delivery within one local network |
| 1 physical | cables and radio signals |

The **TCP/IP model**, which the internet uses, groups the same work into four layers: link, internet, transport and application.

## Example

A library's **switch** connects the computers in one room. It sends each piece of data to the right computer using that computer's hardware address (its **MAC address**, no relation to the MAC access control model), and never looks beyond the local network.

Delivery within one local network is the data link layer's job, so a switch works at layer **2**.

## Try it

Larkspur's **router** connects the office network to the internet and to the depots. It decides where to send each piece of data using **IP addresses**, which identify computers across different networks.

Using the table in the **Concept** above, at which OSI layer does the router work? Type a layer number, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be layer 3 (also accepted, ignoring capitals: 3, three, layer three, L3, OSI layer 3, the network layer, layer 3 (network), and a short reason after it). 2 fails: the switch in the Example works within one local network; a router works between networks, by IP address. 4 and 7 fail.
