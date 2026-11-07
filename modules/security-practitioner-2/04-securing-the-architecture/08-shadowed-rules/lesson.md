+++
key = "shadowed-rules"
work_area = "answer"

[check]
type = "answer"
expected = "6"
match = "number"
hint = "a rule that looks like another isn't enough: every connection it names must already be caught higher up."
+++
# Shadowed rules

## Concept

With first match wins, a rule is **shadowed** when an earlier rule already matches every connection it could match. It's never reached, so it looks like protection on paper and does nothing.

To find one, take each rule and look only at the rules above it. Is there one whose source, destination and port each cover this rule's, "any" covering everything? Then this rule is shadowed, whatever its action.

Two traps:

- A rule that only **overlaps** an earlier one isn't shadowed. If even one connection it names gets past every rule above it, it still matches something.
- A shadowed **deny** is the dangerous kind: the traffic it was meant to stop is allowed by the rule above it.

The fix is to move the narrow rule above the broad one, or delete it if the broad rule is what's wanted.

## Example

A vet clinic's rules, first match wins:

```
 # From   To       Port Action
 1 staff  records  443  allow
 2 any    any      21   deny
 3 staff  records  21   allow
 4 any    any      any  deny
```

Rule 3's staff, records and port 21 are all covered by rule 2's any, any and 21, so rule 2 always decides first. Rule 3 can never match: the answer for this list is **3**. Rule 4 isn't shadowed: a staff PC on port 22 gets past rules 1 to 3.

## Try it

Ten of Larkspur's rules, read top to bottom, first match wins:

```
 # From    To        Port Action
 1 any     web       443  allow
 2 office  any       443  allow
 3 guest   office    any  deny
 4 mgmt    switches  22   allow
 5 office  mail      25   allow
 6 office  payroll   443  deny
 7 guest   internet  443  allow
 8 any     payroll   443  deny
 9 office  switches  22   deny
10 any     any       any  deny
```

**office** is the staff PCs, **guest** the guest Wi-Fi and **mgmt** the admins' management zone. web, mail and payroll are servers, and switches the network switches: none of them is in office or guest. **internet** is everything outside Larkspur, and **any** covers every zone, device and port.

Exactly one rule can never match a connection. Which?

Type the rule's number on its own, a whole number without the word "rule", then press **Check**. Press **Reset** to clear your answer.

## Hint

For each rule, look only above it. A rule that resembles one above it can still match: ask whether every connection it names is caught higher up.

## Check

The answer must be 6, as a number (6, six): rule 2 already allows every office connection on port 443, so an office PC reaching payroll on 443 is allowed by rule 2 and rule 6 is never read. It's a shadowed deny, so office PCs can reach payroll despite it. 2 fails: it's the rule that covers rule 6, and it matches office traffic on 443. 8 fails: it overlaps rule 6, but a guest or mgmt connection to payroll on 443 gets past rules 1 to 7 and matches it. 9 fails: rule 4 is for mgmt, not office, so an office PC on port 22 to the switches matches rule 9. 5 and 7, the rules either side, fail, and so does 10, which catches everything left (a guest device to mail on 25). "rule 6" isn't read as a number, as the Try it says.
