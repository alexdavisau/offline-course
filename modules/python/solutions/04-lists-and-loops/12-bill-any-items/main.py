# Project: a bill with any number of items. The lesson has the brief.
# This is your bill-with-a-discount program. Change it to use lists and a loop.

# 1. Store the items in three lists that line up: names, prices in cents, quantities.
names = ["Pizza", "Garlic bread", "Lemonade"]
prices = [1850, 650, 425]
quantities = [2, 1, 4]

# 2. One line per item, and the total, in cents.
costs = []
total = 0
for i in range(len(names)):
    cost = prices[i] * quantities[i]
    costs.append(cost)
    total = total + cost
    if quantities[i] >= 10:
        tag = " (bulk)"
    elif quantities[i] >= 5:
        tag = " (many)"
    else:
        tag = ""
    print(f"{quantities[i]} x {names[i]}: {cost} cents{tag}")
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

# 4. Print the rest of the receipt, one f-string per line.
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
