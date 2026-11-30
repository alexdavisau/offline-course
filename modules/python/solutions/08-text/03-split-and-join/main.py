line = "Mocha,550,2"
extras = ["oat milk", "extra shot"]

# Make name, cost and summary here.
parts = line.split(",")
name = parts[0]
cost = int(parts[1]) * int(parts[2])
summary = name + " with " + " and ".join(extras)

print(summary)
print(cost)
