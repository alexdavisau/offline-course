# Project: a bill with any number of items. The lesson has the brief.
# This is your bill-with-a-discount program. Change it to use lists and a loop.

# 1. Store the three items: a name, a price in cents and a quantity for each.
item_1 = "Pizza"
price_1 = 1850
qty_1 = 2
item_2 = "Garlic bread"
price_2 = 650
qty_2 = 1
item_3 = "Lemonade"
price_3 = 425
qty_3 = 4

# 2. Work out the total, in cents.
cost_1 = price_1 * qty_1
cost_2 = price_2 * qty_2
cost_3 = price_3 * qty_3
total = cost_1 + cost_2 + cost_3
dollars = total // 100
cents = total % 100

# 2b. The discount: 10% off when the total is $50 (5000 cents) or more.
if total >= 5000:
    discount = total // 10
else:
    discount = 0
to_pay = total - discount
pay_dollars = to_pay // 100
pay_cents = to_pay % 100

# 3. Store how many friends there are, then split what is left to pay.
friends = 4
each = to_pay // (friends * 100)
left_over = to_pay % (friends * 100)

# 4. Print the receipt, one f-string per line.
print(f"{qty_1} x {item_1}: {cost_1} cents")
print(f"{qty_2} x {item_2}: {cost_2} cents")
print(f"{qty_3} x {item_3}: {cost_3} cents")
print(f"Total: ${dollars} and {cents} cents")
if total >= 5000:
    print(f"Discount: {discount} cents")
else:
    print("Discount: none")
print(f"To pay: ${pay_dollars} and {pay_cents} cents")
if total > 8000:
    print("Free delivery")
print(f"Each of {friends} friends pays ${each}")
print(f"Left over: {left_over} cents")
