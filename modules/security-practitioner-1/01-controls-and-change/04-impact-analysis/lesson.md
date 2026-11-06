+++
key = "impact-analysis"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "count the users of the DNS server, not of the print server."
+++
# Impact analysis

## Concept

Before a change is approved, someone works out its **impact**:

- **What depends on it?** These are its **dependencies**: every system that stops or misbehaves if the thing being changed goes away, even for a minute.
- **Who's affected?** The people who use those systems, and when.
- **What could fail?** And how bad that would be.

A **dependency table** helps: one row per system, listing what each one needs. To find a change's reach, look down the table for every row that names the thing being changed. A system whose row doesn't name it can still be hit through one that does, so follow those links too when you plan the change.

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

How many systems in the table depend on the DNS server? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Go down the "Depends on" column and count only the rows that name the DNS server.

## Check

The answer must be 5, as a number (5, five, 5 systems): booking, payroll, scanners, the tracking app and the printers. 6 fails (adds the print server, which depends on nothing); 7 fails (every row); 4 fails (misses one).
