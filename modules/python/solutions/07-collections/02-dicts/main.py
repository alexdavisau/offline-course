stock = {"apples": 4, "pears": 7}

# Below this line: add plums, add 5 to pears, and make has_figs.
stock["plums"] = 12
stock["pears"] = stock["pears"] + 5
has_figs = "figs" in stock

print(stock)
print(has_figs)
