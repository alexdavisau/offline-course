+++
key = "column-types"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(it('s|’s|\s+is|\s+should\s+be)\s+|should\s+be\s+)?(a\s+)?(text|string|varchar|char|characters|words?|alphanumeric)(\s*\((text|string|varchar)\))?(\s+(column|type|value))?(,?\s+because\s+[^0-9]*)?'''
match = "regex"
hint = "would you ever add two postcodes together? And what would a number do to the 0 at the front?"
+++
# A column has one type

## Concept

Every column has a **type**: the kind of value every row holds in it. The common types are:

- **text** (words and codes);
- **whole number**;
- **decimal number**;
- **date or time**;
- **true/false**.

The type decides what you can do with the column. You can add up and average numbers, and sort dates from earliest to latest.

**Codes and identifiers are text, even when they look like numbers.** You never add them up, and they can start with 0. Stored as a number, a code loses its leading zeros: 0098 becomes 98.

## Example

A vet clinic's `pets` table has two columns that both look like numbers:

- `weight_kg` (such as 4.2) is a **decimal number**: you can average the weights.
- `microchip_id` (such as 0098123) is **text**: you never add microchip ids, and the 0 at the front must survive.

## Try it

The café's `customers` table has a `postcode` column. Newtown is 2042 and Glebe is 2037. Some Australian postcodes start with 0: Darwin's is 0800.

Should `postcode` be a number column or a text column? Answer with one word.

Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be text (also accepted: string, varchar, char, "a text column", "it's text", "should be text", alphanumeric, "text (string)", "text, because of the leading zero"). Number, integer, numeric and decimal fail.
