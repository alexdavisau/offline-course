prices = [450, 520, 380, 610]

# Make dear and with_gst here, each with a list comprehension.
dear = [p for p in prices if p >= 500]
with_gst = [p + p // 10 for p in prices]

print(dear)
print(with_gst)
