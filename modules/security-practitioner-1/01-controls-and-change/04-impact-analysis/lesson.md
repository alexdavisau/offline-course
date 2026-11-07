+++
key = "impact-analysis"
work_area = "answer"

[check]
type = "answer"
expected = "6"
match = "number"
hint = "follow each link back to the DNS server: a system can depend on it through another system."
+++
# Impact analysis

## Concept

Before a change is approved, someone works out its **impact**:

- **What depends on it?** These are its **dependencies**: every system that stops or misbehaves if the thing being changed goes away, even for a minute.
- **Who's affected?** The people who use those systems, and when.
- **What could fail?** And how bad that would be.

A **dependency table** helps: one row per system, listing what each one needs. To find a change's reach, look down the table for every row that names the thing being changed. A system whose row doesn't name it can still be hit through one that does: if A needs B, and B needs the thing being changed, A is affected too. Follow those links.

## Example

A local council is replacing its file server. Its table:

| System | Depends on |
|---|---|
| Rates | file server, mail |
| Planning | file server |
| Library | web server |
| Payroll | file server |

Three rows name the file server, so **3** systems depend on it.

## Try it

Sam is replacing Larkspur's internal DNS server, which turns names into addresses. Larkspur's dependency table:

| System | Depends on |
|---|---|
| Booking | DNS server |
| Payroll | DNS server, mail |
| Scanners | DNS server |
| Tracking app | DNS server, booking |
| Printers | DNS server, print server |
| Print server | (nothing) |
| Staff wifi | DHCP server |
| Customer portal | tracking app |

How many systems would the DNS change affect? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Count the rows that name the DNS server, then any row that names one of those systems instead.

## Check

The answer must be 6, as a number (6, six, 6 systems): booking, payroll, scanners, the tracking app and the printers name the DNS server, and the customer portal depends on it through the tracking app. 5 fails (misses the customer portal, which is hit through the tracking app); 7 fails (adds the print server, which depends on nothing); 8 fails (every row).
