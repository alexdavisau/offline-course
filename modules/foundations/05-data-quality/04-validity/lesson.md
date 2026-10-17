+++
key = "validity"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "zero isn't greater than 0 either."
+++
# Validity

## Concept

**Validity** asks: does each value follow the allowed form? The form can be:

- a **format**, such as "four digits";
- a **range**, such as "between 1 and 100";
- a **list**, such as "card or cash".

Valid doesn't mean right. A valid value is only a *possible* one: it can still be the wrong possible value.

## Example

At a gym, `age` must be between 0 and 110.

- 240 is **invalid**: no member can be that old.
- 41 is **valid**, even if the member is really 42. Valid only means possible.

## Try it

A café rule: `total` must be **greater than 0**. Suppose a load brought in these five totals:

```
12.50, 8.00, -3.00, 0, 15.25
```

How many are invalid? Type a whole number.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (also accepted: two, 2 totals): -3.00 and 0. 1 (0 counted as valid), 0 and 3 fail.
