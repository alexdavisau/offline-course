from money import dollars

prices = [1850, 420, 2100]

# Import dollars from money at the top, then print each price and the total.
total = 0
for cents in prices:
    print(dollars(cents))
    total = total + cents
print(f"Total: {dollars(total)}")
