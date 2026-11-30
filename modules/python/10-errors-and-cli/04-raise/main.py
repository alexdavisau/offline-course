# Define split(total, people) here.

print(split(1000, 4))

# This catches the error split raises, and prints its message.
try:
    print(split(1000, 0))
except ValueError as problem:
    print("Refused:", problem)
