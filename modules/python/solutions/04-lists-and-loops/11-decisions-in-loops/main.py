temps = [24, 31, 29, 35, 30, 18]
hot_days = 0

# Count the days at 30 or above, with a for loop and an if.
for temp in temps:
    if temp >= 30:
        hot_days = hot_days + 1

print(hot_days)
