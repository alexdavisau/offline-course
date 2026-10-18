+++
key = "domains"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?(in\s+)?(the\s+)?people(\s+domain)?'''
match = "regex"
hint = "which business area is the table about: selling, the menu, or the staff?"
+++
# Domains

## Concept

A **domain** groups data by business area, such as Finance or Marketing. Each table belongs to one domain, and each domain has one **accountable owner** for the whole area: the owner from **Metadata and the catalogue**, but for every table in the area at once.

That gives every table a home, and someone to ask, even before you know who built it. A new table goes into the domain whose business it describes, not the domain of whoever made it.

(In Alation, these are *domains*, and a large one can be split into *subdomains*.)

## Example

A gym has three domains:

| Domain | What it covers |
|---|---|
| Members | who belongs to the gym, and their visits |
| Classes | the timetable, and who booked which class |
| Staff | the trainers, and when they work |

A `bookings` table records who booked which class, so it belongs to **Classes**, even though members make the bookings.

## Try it

The café has three domains:

| Domain | What it covers |
|---|---|
| Sales | customers and the orders they place |
| Menu | what the café sells, and its prices |
| People | the café's staff, and their shifts |

Which domain does the `staff_rosters` table belong to? Type the domain's name.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be People (also accepted: people, the People domain, it's People, it is People, in People). Sales, Menu and hedged answers such as "People or Sales" fail.
