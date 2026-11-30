# Define to_cents(text) here.
def to_cents(text):
    try:
        return int(text)
    except ValueError:
        return None


print(to_cents("550"))
print(to_cents("five dollars"))
print(to_cents("5.50"))
