+++
key = "tokenisation-and-deidentification"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The tracking app keeps card numbers for repeat customers, and a refund must go back to the original card. Ana wants a breach of the app's database to give an attacker nothing usable. At another firm last year, attackers who stole a table of hashed card numbers recovered most of them within a day.

What should the app keep in place of each card number?"""
hint = "refunds need the real number back, and the other firm's hashes didn't hold. Which keeps the way back out of the app?"

[[check.items.options]]
text = "its SHA-256 hash, so nobody can work the card number back out"
why = "Card numbers follow a known pattern, so attackers can hash every likely one and match them, as at the other firm."

[[check.items.options]]
text = "the number encrypted, with its key kept in the app's settings file"
why = "A breach that reaches the app's database is likely to reach its settings file too, and then one key opens every number."

[[check.items.options]]
text = "a random token that only the payment provider's vault maps back"
correct = true
why = "A token is random, so a stolen one reveals nothing. Refunds go through the vault, which a breach of the app doesn't reach."

[[check.items.options]]
text = "the last four digits, with the rest replaced by stars"

[[check.items]]
label = "Item 2"
question = """A university researcher is studying why medicine deliveries run late, and Hollin agrees to share a year of Larkspur's delivery records with her. She needs suburbs, the month and how late each delivery ran, in 15-minute bands. Hollin's condition: nobody who handles the shared copy, Larkspur included, may be able to tie a row to a patient again.

Which method fits Hollin's condition?"""
hint = "which options leave someone able to undo it?"

[[check.items.options]]
text = "tokenisation: each patient becomes a token in Larkspur's vault"
why = "Larkspur's vault could turn every token back into a patient, which Hollin ruled out."

[[check.items.options]]
text = "de-identification: names and addresses gone, and times blurred"
correct = true
why = "Names and addresses go, and dates and lateness are coarsened, so no row is unique enough for someone with the full records to match it to one delivery, and no key or vault is kept."

[[check.items.options]]
text = "encryption: the researcher gets the key along with the data"

[[check.items.options]]
text = "hashing each name, so the same patient always gives the same value"
why = "A name always gives the same hash, so anyone with a list of patients can hash it and match the rows."

[[check.items]]
label = "Item 3"
question = """Ana's testers get a copy of the customer table in which the phone column has been shuffled between rows. Every number in it belongs to some real customer, but rarely to the one on its row. Rosa says the copy needs the same care as the live table.

Which method was used, and why is Rosa right?"""
hint = "could a tester still ring someone from that column?"

[[check.items.options]]
text = "masking: the numbers are partly hidden, but not enough of them"

[[check.items.options]]
text = "tokenisation: a tester could ask the vault for the real ones"

[[check.items.options]]
text = "de-identification, but the names stay, so rows can be traced"
why = "Nothing was removed or blurred: every name and number is still real, only paired up wrongly."

[[check.items.options]]
text = "data transpose: real numbers, moved round but not replaced"
correct = true
why = "Transposing rearranges real values; it doesn't replace them. Every number in the column still reaches a real customer."
+++
# Tokenisation and de-identification

## Concept

**Masking** (Security basics) shows part of a value, with no way back. **Hashing** is one way too, but the same input always gives the same hash, so patterned values can be guessed by hashing every possibility. **Encryption** is undone by anyone holding the key. Beyond those:

- **Tokenisation** swaps a value for a random **token**. A separate, guarded **vault** maps tokens back; systems holding only tokens hold nothing worth stealing.
- **De-identification** removes or blurs what ties records to a person (names, addresses, exact dates), keeping no way to put it back.
- **Data transpose** rearranges values, within a value or between rows, so rows look real but are wrong. Each value is still real.
- **Filtering** leaves out the fields or rows a recipient doesn't need.

**Obfuscation**, from **Encoding isn't encryption**, hides meaning with a trick rather than a key; it's also used loosely for all of these methods.

## Example

A library's front desk gets a nightly list of overdue books. The export holds the book, the due date and the borrower's card number; each borrower's address, phone and email are left out, because the desk only needs to flag the card.

That's **filtering**: the recipient gets only the fields it needs.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Protecting stored card numbers that refunds still need |
| 2 | Sharing records so nobody can tie them to a person |
| 3 | Naming a shuffled column, and why it still needs care |

Item 1: tokenisation is the only right pick: the app keeps random tokens, and only the payment provider's vault can turn them back for refunds. Hashing is the tempting trap (card numbers are patterned, so their hashes can be matched, as at the other firm); a key in the app's settings goes with the database in a breach; the last four digits can't make a refund. Item 2: de-identification is the only right pick: Hollin ruled out any way back, so names and addresses go and dates and lateness are blurred to the month and a 15-minute band, coarse enough that no row matches one delivery. An exact lateness ("41 minutes") would let someone with Larkspur's full records match a row back. Tokenisation keeps one in Larkspur's vault, encryption hands the researcher the key, and hashed names can be matched by hashing a list of patients. Item 3: data transpose is the only right pick: every number is real, only on the wrong row. De-identification is the tempting trap (nothing was removed); nothing was hidden (masking) or swapped for a token.
