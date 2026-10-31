+++
key = "residual-risk"
work_area = "answer"

[check]
type = "answer"
expected = "10"
match = "number"
hint = "change only the part the phone rule affects, keep the other as it was, then multiply."
+++
# Residual risk: what's left

## Concept

Controls reduce a risk; they rarely remove it. The risk that's left after the controls are in place is the **residual risk**.

Most controls work on one part of the score:

- some cut **likelihood** (a lock makes a break-in less likely);
- some cut **impact** (a backup makes data loss less harmful).

To find the residual score, re-rate the part the control changes, keep the other part as it was, and multiply again.

The residual risk is what the risk owner then decides about: is it within the risk appetite, or does it need another control?

## Example

A library rates the risk of a laptop being stolen from its front desk: likelihood 3, impact 3, a score of 9.

It locks the laptop to the desk with a cable. That cuts the likelihood to 1, and a stolen laptop would cost the same, so impact stays 3.

Residual score: 1 × 3 = **3**.

## Try it

Larkspur faces the risk of paying a fake invoice: likelihood 4, impact 5. It brings in a rule that any change of a supplier's bank details must be confirmed by phone, using a number already on file. That lowers the likelihood to 2; the impact stays the same.

What is the residual score? Type it as a whole number, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 10 (2 × 5). Also accepted: 10.0, ten. 20 (the score before the control), 8 (2 × 4) and 7 (adding) fail.
