readings = [3, 8, 12, 5, 20]
limit = 10

# Print each reading. At the first one above limit, print "Too high: ..." and break.
# After the loop, print Done.
for reading in readings:
    if reading > limit:
        print(f"Too high: {reading}")
        break
    print(f"Reading: {reading}")
print("Done")
