+++
key = "bill-discount"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["split-the-bill", "comparisons", "if", "indentation", "else"]

[check]
type = "criteria"

[[check.items]]
name = "items and total unchanged"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" items"]
timeout_secs = 15

[[check.items]]
name = "10% off from $50"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" discount"]
timeout_secs = 15

[[check.items]]
name = "free delivery only over $80"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" delivery"]
timeout_secs = 15

[[check.items]]
name = "the split uses the discounted amount"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" split"]
timeout_secs = 15

[[check.items]]
name = "receipt printed exactly, for every bill"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" receipt"]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Project: the bill with a discount

## Concept

This is the chapter's project. There's no new idea in it. Instead, you'll use decisions to make your split-the-bill program smarter: the restaurant now takes 10% off big bills, and delivers very big ones for free.

`main.py` starts as the finished split-the-bill program, so you're extending a program that already works. Money is still in whole **cents**, so every sum stays exact.

## Example

A different rule, on a different bill: a café adds a 5% service charge to orders of $10 (1000 cents) or more.

```python
cost = 1240
if cost >= 1000:
    charge = cost // 20
else:
    charge = 0
print(f"Service charge: {charge} cents")
```

Output:

```
Service charge: 62 cents
```

5% is one twentieth, so `cost // 20` works it out in whole cents. With `cost = 800`, the `else` path sets `charge` to 0 and it prints `Service charge: 0 cents`. There's no need to copy this into `main.py`: your bill is already there, and **Reset** would undo your changes to it.

## Try it

Keep the three items, the total and the friends exactly as they are. Then:

1. **Work out the discount.** When `total` is **5000 cents ($50) or more**, the discount is 10% of `total`: `total // 10` cents. Otherwise there's no discount, which is 0 cents. Store it in `discount`.
2. **Work out what's left to pay:** `total` take away `discount`. Store it in `to_pay`.
3. **Split `to_pay`** between the friends, instead of `total`: `each` and `left_over` work just as before, on the new amount.
4. **Print the new receipt.** After the `Total` line, add these lines:
   - `Discount: <discount> cents` when there's a discount, or `Discount: none` when there isn't;
   - `To pay: $<dollars> and <cents> cents`, for `to_pay`;
   - `Free delivery`, but only when `total` (before the discount) is **more than 8000 cents ($80)**. Exactly $80 doesn't count.

   Then the `Each of` and `Left over` lines, as before.

For the bill in `main.py`, **Run** must print exactly these eight lines:

```
2 x Pizza: 3700 cents
1 x Garlic bread: 650 cents
4 x Lemonade: 1700 cents
Total: $60 and 50 cents
Discount: 605 cents
To pay: $54 and 45 cents
Each of 4 friends pays $13
Left over: 245 cents
```

The check also tries other bills, under, at and over $50 and $80. To test them yourself, change the quantities and press **Run**. With `qty_1 = 4`, the total is over $80:

```
4 x Pizza: 7400 cents
1 x Garlic bread: 650 cents
4 x Lemonade: 1700 cents
Total: $97 and 50 cents
Discount: 975 cents
To pay: $87 and 75 cents
Free delivery
Each of 4 friends pays $21
Left over: 375 cents
```

With `qty_1 = 1` and `qty_3 = 1`, the total is under $50:

```
1 x Pizza: 1850 cents
1 x Garlic bread: 650 cents
1 x Lemonade: 425 cents
Total: $29 and 25 cents
Discount: none
To pay: $29 and 25 cents
Each of 4 friends pays $7
Left over: 125 cents
```

Put the quantities back to 2, 1 and 4 before you press **Check**. Goals tick off one at a time. Press **Reset** to go back to the starting file, which is the split-the-bill program again.

## Hint

If the check says *name 'discount' is not defined* for a small bill, `discount` is only set inside the `if` block. Give it a value on the other path too, with `else`.

## Check

Five named goals, each checked on its own. Every goal except the first runs `main.py` seven times, with prices and quantities swapped in so the bill adds up to 4000, 4990, 5000, 6050, 8000, 8010 and 9750 cents.

- **items and total unchanged:** the nine item variables are still the split-the-bill values, and `total` is still the int `6050`, calculated.
- **10% off from $50:** there's one `Discount:` line, reading `Discount: <total // 10> cents` from 5000 cents up and `Discount: none` below.
- **free delivery only over $80:** one `Free delivery` line when the total is more than 8000 cents (8010 and 9750), and none otherwise. 8010 cents is under $80 after the discount, so it catches a check made on `to_pay`.
- **the split uses the discounted amount:** the `To pay:`, `Each of` and `Left over:` lines are right for every bill.
- **receipt printed exactly, for every bill:** the whole receipt is exactly right, line for line, for every bill.

Every test total is a multiple of 10 cents, so `total // 10`, `total * 10 // 100` and `total - total * 90 // 100` all give the same discount.

It draws on: Project: split the bill, Comparisons in Python, Making a decision with if, Blocks and indentation, and The other path: else.
