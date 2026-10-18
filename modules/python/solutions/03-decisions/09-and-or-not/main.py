height = 125
age = 7

# can_ride: True when height is at least 120 and age is at least 8
can_ride = height >= 120 and age >= 8

# half_price: True when age is under 12 or age is 65 or more
half_price = age < 12 or age >= 65

# full_price: True when the rider doesn't get half price (use not)
full_price = not half_price

print(can_ride)
print(half_price)
print(full_price)
