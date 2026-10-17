scores = [7, -1, 9, -1, 4]
played = 0

# Skip each -1 with continue. Print the other scores and count them in played.
for score in scores:
    if score == -1:
        continue
    print(f"Score: {score}")
    played = played + 1

print(f"Rounds played: {played}")
