# Define split(total, people) here.
def split(total, people):
    if people < 1:
        raise ValueError("people must be 1 or more")
    return total // people


print(split(1000, 4))

# This catches the error split raises, and prints its message.
try:
    print(split(1000, 0))
except ValueError as problem:
    print("Refused:", problem)
