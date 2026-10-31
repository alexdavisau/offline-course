+++
key = "access-control-models"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(rbac|role[\s-]+based(\s+access(\s+control)?)?|role[\s-]+based\s+access[\s-]+control|roles)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what single thing decides whether someone gets the app?"
+++
# Access control models

## Concept

An **access control model** is the overall method a system uses to decide who gets in. Four to know:

- **DAC** (discretionary access control): the owner of a file or folder decides who else may use it.
- **MAC** (mandatory access control): the system enforces labels, such as "secret", and users can't change who sees what.
- **RBAC** (role-based access control): access comes with a job **role**; people get a role, and the role carries the permissions.
- **ABAC** (attribute-based access control): rules look at attributes, such as role, location, device and time of day.

Most organisations use RBAC for everyday access, with some ABAC rules on top.

## Example

A school's netball club secretary keeps the team sheets in a shared folder she created. She decides which coaches can open it, and adds or removes them herself.

The owner of the folder decides who gets access. That's **DAC**.

## Try it

At Larkspur, depot supervisors get the dock-scheduling app because of their role. When someone is made a supervisor, they get the app automatically.

Which access control model is this? Type its name or its letters, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be RBAC (also accepted, ignoring capitals: role-based, role based, role-based access control, roles; lead-ins such as It's RBAC, and a short reason after it). DAC, MAC and ABAC fail: nobody chooses by hand, there are no labels, and the rule depends only on the role.
