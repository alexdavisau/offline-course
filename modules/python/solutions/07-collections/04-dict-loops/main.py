scores = {"Owls": 4, "Bats": 6, "Foxes": 0}

# Print one line per team, then the total.
total = 0
for team, points in scores.items():
    print(f"{team}: {points}")
    total = total + points
print(f"Total: {total}")
