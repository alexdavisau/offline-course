# Project: the bill with a discount. The lesson has the brief.
# This is your split-the-bill program. Add the discount and the delivery line to it.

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

# 3. Store how many friends there are, then split the total.
friends = 4
each = total // (friends * 100)
left_over = total % (friends * 100)

# 4. Print the receipt, one f-string per line.
print(f"{qty_1} x {item_1}: {cost_1} cents")
print(f"{qty_2} x {item_2}: {cost_2} cents")
print(f"{qty_3} x {item_3}: {cost_3} cents")
print(f"Total: ${dollars} and {cents} cents")
print(f"Each of {friends} friends pays ${each}")
print(f"Left over: {left_over} cents")
