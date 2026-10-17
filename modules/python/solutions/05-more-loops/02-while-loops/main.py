goal = 50
weekly = 15
saved = 0
weeks = 0

# While saved is less than goal, add weekly to saved and 1 to weeks.
while saved < goal:
    saved = saved + weekly
    weeks = weeks + 1

print(f"Weeks: {weeks}")
