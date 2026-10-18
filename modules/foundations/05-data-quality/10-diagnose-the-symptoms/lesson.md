+++
key = "diagnose-the-symptoms"
work_area = "answer"
project = true
builds_on = ["completeness", "uniqueness", "validity", "accuracy", "consistency", "timeliness", "rule-and-threshold", "monitor-owner-schedule"]

[check]
type = "answers"

[[check.items]]
label = "Symptom 1: dimension"
match = "regex"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(completeness|incompleteness|incomplete|not\s+complete)(\s+(dimension|problem|issue|rule|failure))?'''
hint = "a value that should be there is missing. Choose one of the six dimension words."

[[check.items]]
label = "Symptom 2: dimension"
match = "regex"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(uniqueness|not\s+unique|non[\s-]?unique|duplicates?|duplicated|duplication)(\s+(dimension|problem|issue|rule|failure))?'''
hint = "something meant to appear once appears more than once. Choose one of the six dimension words."

[[check.items]]
label = "Symptom 3: dimension"
match = "regex"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(validity|invalidity|invalid|not\s+valid)(\s+(dimension|problem|issue|rule|failure))?'''
hint = "could a quantity ever be below zero? Ask whether the value is even possible. Choose one of the six dimension words."

[[check.items]]
label = "Symptom 4: dimension"
match = "regex"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(accuracy|inaccuracy|inaccurate|not\s+accurate)(\s+(dimension|problem|issue|rule|failure))?'''
hint = "we know which value is right, and the table doesn't match it. Choose one of the six dimension words."

[[check.items]]
label = "Symptom 5: dimension"
match = "regex"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(consistency|inconsistency|inconsistent|not\s+consistent)(\s+(dimension|problem|issue|rule|failure))?'''
hint = "two values disagree, and nobody knows which is right yet. Choose one of the six dimension words."

[[check.items]]
label = "Symptom 6: dimension"
match = "regex"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(timeliness|untimely|not\s+timely|late)(\s+(dimension|problem|issue|rule|failure))?'''
hint = "compare the data's age with what was promised. Choose one of the six dimension words."

[[check.items]]
label = "Symptom 7: dimension"
match = "regex"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(validity|invalidity|invalid|not\s+valid)(\s+(dimension|problem|issue|rule|failure))?'''
hint = "is 20500 even a possible postcode here? Choose one of the six dimension words."

[[check.items]]
label = "Symptom 8: dimension"
match = "regex"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(consistency|inconsistency|inconsistent|not\s+consistent)(\s+(dimension|problem|issue|rule|failure))?'''
hint = "two places disagree, and nobody knows which is right yet. Choose one of the six dimension words."

[[check.items]]
label = "Email rule, 17 of 20: pass or fail?"
match = "regex"
expected = '''(?i)(it\s+)?fail(s|ed)?(\s+the\s+(check|threshold))?'''
hint = "work out 17 of 20 as a percentage, then compare it with 90%."

[[check.items]]
label = "Monitor part that is broken"
match = "regex"
expected = '''(?i)(the\s+)?(alert\s+)?(owner|routing|route|owner\s*(/|and|or)\s*routing)(\s+part)?'''
hint = "the rule runs on time. Who hears about it?"

[[check.items]]
label = "Stretch: who should get the email rule's alerts"
match = "regex"
expected = '''(?i)(rosa(\s+delgado)?|(ms\.?\s+)?delgado)(\s*(,|\(|-|–)\s*(the\s+)?(office\s+manager|steward)\s*\)?)?'''
optional = true
hint = "who looks after the customer lists, and their quality, day to day?"
+++
# Project: diagnose the café's symptoms

## Concept

This is the chapter's project. There's no new idea in it. You'll read eight things that have gone wrong in the café's data and name the quality dimension each one belongs to, then judge one rule against its threshold and find the weak part of one monitor.

## Example

A bike-hire scheme's symptom: "Station 12 shows 400 bikes docked. It has room for 20."

| Box | Answer |
|---|---|
| Symptom: dimension | validity (400 isn't a possible value) |

## Try it

The six dimensions: **completeness**, **uniqueness**, **validity**, **accuracy**, **consistency** and **timeliness**.

Eight symptoms a café's data might show. Suppose each one turned up in the café's tables:

1. 2 of the 20 customers have no suburb recorded, and the letterbox drop needs one for every customer.
2. Order 7001 appears twice in the `orders` table.
3. An order line has a quantity of −2.
4. The menu table says a Flat white costs $5.00. The price board on the wall says $5.50, and the board is right.
5. The loyalty app counts 19 customers. The sales system counts 20. Nobody knows which is right.
6. `daily_sales` is promised to refresh every day. It was last refreshed 3 days ago.
7. A customer's postcode is `20500`. Postcodes here are four digits.
8. The `customers` table says one customer lives in Camperdown. Their home address in the `addresses` table says Newtown. Nobody knows which is right.

A rule: `email` is not blank, with a threshold of at least 90%. An email is present on 17 of the 20 customers.

A monitor runs nightly on `customers`, with the right rules and thresholds. Its alerts go to data-team@, a shared inbox that nobody reads.

The café's contacts:

- **Ana Costa**, café manager: accountable for the café's data, and decides who may use it;
- **Rosa Delgado**, office manager: keeps the menu and customer lists tidy, and answers questions about them;
- **Wei Zhang**, IT contractor: runs the café's database and its backups;
- **Ben Ito**, barista;
- **data-team@**: a shared inbox;
- **the Finance team**.

Fill in the boxes:

- **Symptoms 1 to 8:** one of the six dimension words each.
- **Email rule:** pass or fail.
- **Monitor part that is broken:** rule, threshold, schedule or owner.

**Stretch goal:** who from the contacts should get the email rule's alerts and act on them day to day? Type a person's name. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For symptoms 4, 5 and 8, ask: do we know which value is right? If we do, it's about accuracy; if we don't, it's about consistency.

## Check

Ten required boxes and one stretch, each matched on its own, ignoring capitals. Each dimension box takes the dimension's word or the failure's word, with or without "the", "a", "it's" or "it is" in front (completeness, incompleteness, incomplete; uniqueness, not unique, duplicates, duplication; validity, invalidity, invalid; accuracy, inaccuracy, inaccurate; consistency, inconsistency, inconsistent; timeliness, not timely, late). The bare positive adjectives (complete, valid and so on) fail, because they say the value is fine:

- symptom 1: completeness; 2: uniqueness; 3: validity; 4: accuracy; 5: consistency; 6: timeliness; 7: validity; 8: consistency. Any other dimension fails;
- email rule: fail (also fails, failed, it fails): 17 of 20 is 85%. Pass fails;
- monitor: owner (also routing, the owner, owner/routing). Rule, threshold and schedule fail;
- stretch: Rosa Delgado (also Rosa, Delgado), the steward who looks after the customer lists day to day. Ana Costa (the accountable owner), Wei Zhang and data-team@ fail.

It draws on: Completeness; Uniqueness; Validity; Accuracy; Consistency; Timeliness; A rule and its threshold; and Monitors: rules, a schedule and an owner.
