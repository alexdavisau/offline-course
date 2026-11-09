+++
key = "syslog"
work_area = "answer"

[check]
type = "answer"
match = "number"
expected = "2"
hint = "divide the PRI by 8. The whole number is the facility; the severity is what's left over."
+++
# Reading syslog

## Concept

**syslog** is the standard way devices and servers send log lines to a collector. Each line starts with a **PRI** (priority) in angle brackets, worked out as:

PRI = facility × 8 + severity

The **facility** says which part of the system sent it: 0 the kernel, 1 user programs, 4 security and sign-ins, 16 to 23 kept for local use. The **severity** says how bad it is, and a **lower** number is more urgent:

| Severity | Name |
|---|---|
| 0 | Emergency |
| 1 | Alert |
| 2 | Critical |
| 3 | Error |
| 4 | Warning |
| 5 | Notice |
| 6 | Informational |
| 7 | Debug |

To split a PRI, divide it by 8: the whole number is the facility, and the **remainder** is the severity. A PRI runs from 0 to 191 (facility 23, severity 7).

## Example

A library kiosk's line starts `<13>`. 13 ÷ 8 is 1, remainder 5: facility 1 (a user program), severity 5, Notice.

## Try it

Tom has flagged one line in the head office's syslog from last night, from the jump host. It starts:

```
<34>2026-11-03T00:55:18+11:00 jump-01
```

What is its severity number? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Work out how many whole 8s fit into 34, then what's left over.

## Check

The answer must be 2 (number match: 2, two, 2 critical). 34 = 4 × 8 + 2: facility 4 (security and sign-ins), severity 2, Critical. 4 fails (that's the facility), 34 fails (the whole PRI) and 5 fails (the Example's severity), as do 6, 3 and 0.
