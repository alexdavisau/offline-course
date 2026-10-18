+++
key = "sort-the-statements"
work_area = "answer"
project = true
builds_on = ["what-is-a-data-product", "owner-steward-custodian", "monitor-owner-schedule", "policy-and-standard", "what-is-a-control", "preventive-or-detective", "critical-data-elements", "domains", "exceptions"]

[check]
type = "answers"

[[check.items]]
label = "Statement 1 (loyalty use): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?polic(y|ies)(\s+statements?)?'''
hint = "is it a broad commitment, or exact enough to test each value?"

[[check.items]]
label = "Statement 2 (postcodes): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?standards?'''
hint = "could you check each postcode against it, yes or no?"

[[check.items]]
label = "Statement 3 (Monday query): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?(detective\s+)?controls?'''
hint = "does something run here, and could you show that it's in place and working?"

[[check.items]]
label = "Statement 4 (items.price): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?(cdes?|critical\s+data\s+elements?(\s*\(\s*cdes?\s*\))?)'''
hint = "if this were wrong, what important thing would be wrong too?"

[[check.items]]
label = "Statement 5 (sales pack): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?(data\s+)?products?'''
hint = "does it have an owner, a purpose and a promise?"

[[check.items]]
label = "Statement 6 (emails): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?polic(y|ies)(\s+statements?)?'''
hint = "is it a broad commitment, or exact enough to test each value?"

[[check.items]]
label = "Statement 7 (the till): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?((preventive|preventative)\s+)?controls?'''
hint = "does something run here, and could you show that it's in place and working?"

[[check.items]]
label = "Statement 8 (order lines): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?standards?'''
hint = "could you check each order line against it, yes or no?"

[[check.items]]
label = "Statement 9 (orders.quantity): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?(cdes?|critical\s+data\s+elements?(\s*\(\s*cdes?\s*\))?)'''
hint = "if this were wrong, what important thing would be wrong too?"

[[check.items]]
label = "Statement 10 (weekly report): kind"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|an|the)\s+)?(detective\s+)?controls?'''
hint = "does something run here, and could you show that it's in place and working?"

[[check.items]]
label = "Controls among statements 1 to 10 (a whole number)"
match = "number"
expected = "3"
hint = "go back over your ten answers and count the controls."

[[check.items]]
label = "Domain that owns customers.email"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?(in\s+)?(the\s+)?sales(\s+domain)?'''
hint = "which domain holds the customers table?"

[[check.items]]
label = "Statement 6's exception: proper? (yes or no)"
match = "regex"
expected = '''(?i)(y|yes|yeah|yep)(\s*,?\s*it\s+is|\s*,?\s*it(['’]?s|\s+is)\s+(a\s+)?proper(\s+(one|exception))?)?|(it(['’]?s|\s+is)\s+)?(a\s+)?proper(\s+(one|exception))?'''
hint = "is it written down, approved by the owner, and does it end on a date?"

[[check.items]]
label = "Stretch: statement 7's control, preventive or detective"
match = "regex"
expected = '''(?i)(it(['’]?s|\s+is)\s+)?((a|the)\s+)?(preventive|preventative|prevention)(\s+(one|control|kind))?|(it\s+)?prevents(\s+it)?'''
optional = true
hint = "did the bad quantity ever get in?"
+++
# Project: sort the café's statements

## Concept

This is the chapter's project. There's no new idea in it. You'll sort ten statements from the café's governance notes by kind, count the controls, place one column in its domain, and judge one exception.

## Example

A library's statement: "Every loan has a due date 14 days after it starts."

| Box | Answer |
|---|---|
| Statement: kind | standard (you can test each loan against it) |

## Try it

The five kinds, one word each:

- **policy**: what the café commits to;
- **standard**: exactly what that means, so it can be checked;
- **control**: something that runs and makes a standard happen, and that you could show is in place and working;
- **CDE**: a critical data element;
- **product**: a data product, as in **Metrics and data products**.

Ten statements from the café's notes:

1. "Customer personal details are used only to run the loyalty scheme."
2. "Postcodes are four digits from 2000 to 2999."
3. "Each Monday a query lists addresses whose postcode breaks the rule, and Rosa fixes them."
4. "`items.price`: the monthly sales figure and every receipt depend on it."
5. "The monthly sales pack: Ana owns it, it has a stated purpose, it lists the tables it uses, and it's ready by the 3rd of each month."
6. "We keep customers' emails within the café."
7. "The till refuses a quantity below 1."
8. "Every order line has a customer, or is marked as a walk-in."
9. "`orders.quantity`: the monthly sales figure depends on it too."
10. "A weekly report counts the customers with no email (3 of 20 today) and sends the list to Rosa, who follows them up."

The café's domains:

| Domain | Tables |
|---|---|
| Sales | `orders`, `customers` |
| Menu | `items` |
| People | `staff_rosters` |

The café's contacts:

- **Ana Costa**, café manager: accountable for the café's data, and decides who may use it;
- **Rosa Delgado**, office manager: keeps the menu and customer lists tidy;
- **Wei Zhang**, IT contractor: runs the café's database and its backups;
- **Ben Ito**, barista.

Statement 6 has an exception, written in the café's register: "The café's outside accountants may see customer emails until 31 March 2026, for the tax return. Approved: Ana Costa."

Fill in the boxes:

- **Statements 1 to 10:** one of the five kinds each. Each box's label repeats a word or two from its statement.
- **Controls among statements 1 to 10:** a whole number.
- **Domain that owns `customers.email`:** Sales, Menu or People.
- **Statement 6's exception:** is it a proper exception? Yes or no.

**Stretch goal:** is statement 7's control preventive or detective? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For each statement, ask in turn: is it a column? A package for a purpose? Does something run? Can each value be tested against it? If none of those, it's a commitment.

## Check

Thirteen required boxes and one stretch, each matched on its own, ignoring capitals. Each kind box takes one word from the fixed list, singular or plural, with or without "a", "an", "the", "it's" or "it is" in front (policy, policies; standard; control, also the right subtype: "detective control" for 3 and 10, "preventive control" for 7, while the wrong subtype fails; CDE, CDEs, critical data element, "critical data element (CDE)"; product, also data product). Any other kind, or a hedge such as "policy or standard" or "both", fails:

- statements 1 and 6: policy; 2 and 8: standard; 3, 7 and 10: control; 4 and 9: CDE; 5: product;
- controls: the number 3 (also three, 3 controls); 2 and 4 fail;
- domain: Sales (also the Sales domain, in Sales); Menu and People fail;
- exception: yes (also y, "yes, it is", "it's a proper exception", "it is a proper exception"): written in the register, approved by Ana, the owner, and it ends on 31 March 2026. No fails;
- stretch: preventive (also preventative, prevention): the till stops the bad quantity getting in. Detective fails.

It draws on: What a data product is; Owner, steward and custodian; Monitors: rules, a schedule and an owner; Policy and standard; What a control is; Preventive or detective; Critical data elements; Domains; and Exceptions.
