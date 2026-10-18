+++
key = "what-is-a-type"
work_area = "answer"

[check]
type = "answer"
expected = "[\"']?73[\"']?"
match = "regex"
hint = "these are two pieces of text, not two numbers."
+++
# What a type is

## Concept

Every value has a **type**: the kind of value it is. The common types are:

- **text**, such as `"hello"` or `"42"`. Anything in quotes is text, even digits.
- **whole numbers**, such as `42` or `-7`.
- **decimal numbers**, such as `1.65`.
- **true or false**, for yes/no facts such as "is the shop open?".

The type decides what an instruction does with a value. With numbers, `+` adds them up. With text, `+` joins the two pieces end to end.

## Example

```
10 + 5          gives 15        (two numbers: added)
"10" + "5"      gives "105"     (two pieces of text: joined)
"sun" + "flower"  gives "sunflower"
```

The digits look the same, but the quotes make `"10"` text, so it's joined, not added.

## Try it

Predict the result. What does this give?

```
"7" + "3"
```

Type the result in the answer box, then press **Check**. You can leave the quotes off. Press **Reset** to clear your answer.

## Check

The answer must be `73`, with or without quotes around it.
