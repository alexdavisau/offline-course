outname = "shopping.txt"
items = ["bread", "eggs", "tomatoes"]

# Write one line per item to the file named by outname, then print how many.
with open(outname, "w", encoding="utf-8") as f:
    for item in items:
        f.write(f"- {item}\n")
print(f"Wrote {len(items)} items")
