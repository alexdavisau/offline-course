import re

# Parcel references look like LK-204190: capital LK, a hyphen, then
# exactly six digits from 0 to 9. Nothing else counts.


def valid_ref(text):
    # Your code: return True for a whole valid reference, False for
    # anything else.
    return re.fullmatch(r"LK-[0-9]{6}", text) is not None


print(valid_ref("LK-204190"))
print(valid_ref("LK-204190' OR 1=1--"))
