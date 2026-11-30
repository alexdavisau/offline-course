from math import ceil
import statistics

guests = 23
per_table = 6
ages = [34, 61, 8, 45, 29, 72, 16]

# Import what you need at the top, then make tables and middle_age.
tables = ceil(guests / per_table)
middle_age = statistics.median(ages)

print(tables, middle_age)
