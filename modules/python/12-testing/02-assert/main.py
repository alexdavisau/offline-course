def initials(name):
    """The first letter of each word in name, in capitals: "Ada Lovelace" gives "AL"."""
    letters = ""
    for word in name.split():
        letters = letters + word[0].upper()
    return letters


# Write your assert lines below, then print "All tests passed".
