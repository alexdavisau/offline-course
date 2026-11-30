raw = "  flat white  "

# Make name and slug here.
name = raw.strip().title()
slug = raw.strip().lower().replace(" ", "-")

print(f"[{name}] [{slug}]")
