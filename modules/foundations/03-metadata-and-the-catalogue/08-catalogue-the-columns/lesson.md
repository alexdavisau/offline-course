+++
key = "catalogue-the-columns"
work_area = "answer"
project = true
builds_on = ["metadata-is-data-about-data", "what-a-catalogue-does", "owner-steward-custodian", "term-vs-column", "classification", "trust-flags"]

[check]
type = "answers"

[[check.items]]
label = "Personal columns (letters)"
match = "regex"
expected = '''(?i)\s*(\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?i\)?|\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?i\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?|\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?i\)?|\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?i\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?|\(?i\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?|\(?i\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?)'''
hint = "a column is personal if it names or contacts one person directly. Look at every table, not only customers."

[[check.items]]
label = "Steward of the customer columns"
match = "regex"
expected = '''(?i)(rosa(\s+delgado)?|(ms\.?\s+)?delgado)(\s*(,|\(|-|–)\s*(the\s+)?(office\s+manager|steward)\s*\)?)?'''
hint = "who looks after the customer lists day to day and answers questions about them?"

[[check.items]]
label = "Owner of the customer data"
match = "regex"
expected = '''(?i)(ana(\s+costa)?|(ms\.?\s+)?costa)(\s*(,|\(|-|–)\s*(the\s+)?caf[eé]\s+manager\s*\)?)?'''
hint = "who is accountable for the data and decides who may use it?"

[[check.items]]
label = "Custodian of the database"
match = "regex"
expected = '''(?i)(wei(\s+zhang)?|((mr|ms)\.?\s+)?zhang)(\s*(,|\(|-|–)\s*(the\s+)?(it\s+contractor|custodian)\s*\)?)?'''
hint = "who runs the technology that stores the data?"

[[check.items]]
label = "Flag for orders_2019_backup"
match = "regex"
expected = '''(?i)((the|a)\s+)?(deprecated|deprecation|deprecate)(\s+flag)?'''
hint = "it has been replaced by a newer table."

[[check.items]]
label = "Flag for orders"
match = "regex"
expected = '''(?i)((the|an)\s+)?(endorsed|endorsement|endorse)(\s+flag)?'''
hint = "Rosa has checked it and recommends it."

[[check.items]]
label = "Business terms for the net sales columns"
match = "number"
expected = "1"
hint = "count the meanings, not the places."

[[check.items]]
label = "Stretch: the job a Deprecated flag does"
match = "regex"
expected = '''(?i)(to\s+|helps?\s+(you\s+|people\s+)?)?trust(ing)?(\s+(it|the\s+data))?'''
optional = true
hint = "find, understand or trust: which one is about whether to rely on it?"
+++
# Project: catalogue the café's columns

## Concept

This is the chapter's project. There's no new idea in it. You'll catalogue ten of the café's columns the way a steward would: label the personal ones, name who looks after the data, flag two tables, and decide how many business terms three columns need.

## Example

A gym's columns:

- **(a)** `members.member_name`
- **(b)** `classes.class_name`
- **(c)** `visits.visit_date`

One box filled in:

| Box | Answer |
|---|---|
| Personal columns (letters) | a |

## Try it

Ten of the café's columns:

| | Column | Holds |
|---|---|---|
| a | `customers.name` | full name |
| b | `customers.email` | email address |
| c | `customers.suburb` | home suburb |
| d | `customers.joined` | date joined |
| e | `orders.order_id` | order number |
| f | `orders.total` | total, in dollars |
| g | `items.price` | menu price |
| h | `items.category` | coffee, tea and so on |
| i | `staff_rosters.mobile` | staff mobile |
| j | `staff_rosters.shift_date` | shift day |

The café's contacts:

- **Ana Costa**, café manager: accountable for the café's data, and decides who may use it;
- **Rosa Delgado**, office manager: keeps the menu and customer lists tidy, and answers questions about them;
- **Wei Zhang**, IT contractor: runs the café's database and its backups;
- **Ben Ito**, barista;
- **data-team@**: a shared inbox;
- **the Finance team**.

Two tables need a flag:

- `orders_2019_backup`: an old copy of `orders`, replaced by it, though one old job still reads it;
- `orders`: the current table. Rosa has checked it and recommends it.

And "net sales" shows up as `net_amt` in the sales mart, `net_sales` in the finance table and `nsales` in an old extract. They all mean the same thing.

Fill in the boxes:

- **Personal columns:** the letters, in any order.
- **Steward**, **owner** and **custodian:** a person's name from the contacts.
- **Flags:** endorsed, warning or deprecated.
- **Business terms for the net sales columns:** a whole number.

**Stretch goal:** which of the catalogue's three jobs, find, understand or trust, does a Deprecated flag do? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the personal columns, ask of each one: could I use this to name or reach one person?

## Check

Seven required boxes and one stretch, each matched on its own, ignoring capitals:

- the letters a, b and i in any order, with or without commas, brackets or "and"; c (suburb), or any extra or missing letter, fails;
- Rosa Delgado (also Rosa, Delgado, "Rosa Delgado, office manager"); Ana, Wei, data-team@ and the Finance team fail;
- Ana Costa (also Ana, Costa, "Ana Costa, café manager"); Rosa, Wei and the Finance team fail;
- Wei Zhang (also Wei, Zhang, "Wei Zhang, IT contractor"); Rosa and Ana fail;
- deprecated (also deprecation); warning and endorsed fail;
- endorsed (also endorsement); warning and deprecated fail;
- the number 1 (also one, 1 term); 3 fails;
- stretch: trust (also trusting, to trust).

It draws on: Metadata: data about data; What a catalogue does; Owner, steward and custodian; A term is a meaning, a column is a place; Classification: labelling what's sensitive; and Trust flags.
