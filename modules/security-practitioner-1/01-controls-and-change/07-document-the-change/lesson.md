+++
key = "document-the-change"
work_area = "answer"

[check]
type = "answer"
# The setting's name: tls_min, tls min, tls-min, tls_min_version, tls
# minimum, minimum tls, with "setting", "version", "value" or "line" after
# it, then optionally its value or change, numbers only ("= 1.2", "1.2",
# ": 1.0 to 1.2", "to 1.2", ", from 1.0 to 1.2", "changed from 1.0 to 1.2",
# "1.0 -> 1.2"); lead-ins and a reason allowed, as in every word answer in
# this course. A second setting after it ("and port", ", port = 443") fails.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((tls[\s_-]?min(imum)?(_version)?|min(imum)?[\s_-]tls)(\s+(version|setting|value|line))?(\s*[:=,]?\s*((changed|went|was\s+(raised|changed)|raised|moved)\b\s*)?((from\s+)?\d(\.\d)?(\s*(->|→|to)\s*\d(\.\d)?)?|(to|->|→)\s*\d(\.\d)?)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "one setting only moved: its value is the same on both sides. Give the name, before the equals sign, of the one whose value differs."
+++
# Document the change

## Concept

A change isn't finished when it works. Afterwards, update:

- **diagrams**: network and system diagrams, so the next person sees what's really there;
- **policies and procedures**: the SOPs and rules that mention what changed.

**Version control** keeps every version of a file, such as a config. Each change is saved as a **commit** recording who, what, when and why, so any two versions can be compared and a bad change rolled back.

Comparing two versions looks like the Shell course's `diff`, in the form version control prints: a line starting `-` was removed and a line starting `+` was added, where `diff` showed `<` for the first file and `>` for the second. A changed line appears twice: `-` with its old value, `+` with its new. A line that only moved appears twice too, with the same value on both sides.

## Example

A bakery keeps its oven controller's config in version control. One commit shows:

```
 oven_name = main
-backup_hour = 2
+backup_hour = 4
 alarm = on
```

Lines starting with a space are unchanged. The setting that changed is **backup_hour**, from 2 to 4.

## Try it

Sam keeps the booking website's server config in version control. The latest commit:

```
-port = 443
 site = booking.larkspur-freight.example
-tls_min = 1.0
 retry = 3
+port = 443
+tls_min = 1.2
```

Which setting's value changed? Type its name, then press **Check**. Press **Reset** to clear your answer.

## Hint

Two settings appear with both `-` and `+`. One has the same value on both sides: it only moved. Which one's value is different?

## Check

The answer must be the setting's name: tls_min (also accepted, ignoring capitals: tls min, tls-min, tls minimum, minimum TLS, the tls_min setting, the minimum TLS version, tls_min_version, tls_min = 1.2, tls_min 1.2, tls_min to 1.2, tls_min: 1.0 to 1.2, tls_min changed from 1.0 to 1.2, lead-ins such as It's tls_min, and a short reason after it). 1.2 and 1.0 fail (values, not the setting); tls fails; port fails (it moved, with the same value, 443, on both sides); site and retry fail (unchanged lines); backup_hour fails (the Example's setting); a second setting after it (tls_min and port, tls_min = 1.2, port = 443) fails.
