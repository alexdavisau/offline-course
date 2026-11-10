+++
key = "control-types"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "The cold-room controllers' firmware has no multi-factor option. So Sam Whitlock, Larkspur's platform engineer, puts them on a separate part of the network that can be reached only through one monitored jump host. Which **type** of control is that?"
hint = "multi-factor sign-in was the normal control. What is this, in relation to it?"

[[check.items.options]]
text = "directive"
why = "A directive control tells people what to do. This one is built into the network, and nobody has to follow an instruction."

[[check.items.options]]
text = "compensating"
correct = true
why = "The normal control can't be used on these controllers, so a different one stands in for it: that's compensating."

[[check.items.options]]
text = "deterrent (deterring)"

[[check.items.options]]
text = "detective"
why = "The jump host's monitoring is detective, but what the segment is for is to stand in for the multi-factor sign-in the controllers can't have."
+++
# Six types of control

## Concept

Security basics sorted controls by purpose into preventive, detective and corrective. Security+ calls these **types**, and adds three, six in all:

- **Preventive**: stops a problem before it happens.
- **Detective**: notices it while or after it happens.
- **Corrective**: puts things right afterwards.
- **Deterrent**: discourages someone from trying (a warning sign, a visible camera). The exam objectives list it as **deterring**; it's the same type.
- **Compensating**: stands in when the normal control can't be used, giving similar protection another way.
- **Directive**: tells people what to do (a policy, a "staff only" sign, a procedure).

A control has one category and at least one type: a camera is physical, and both deterrent and detective.

## Example

A library hangs a sign at the rare-books shelves: "These shelves are watched. Theft will be reported to police."

The sign stops nobody by force; it makes people think twice. It's a **deterrent** control.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Compensating is the only right pick: the separate segment stands in for multi-factor sign-in, which the controllers can't use. Detective is the tempting wrong one: the jump host is monitored, but the question asks what the control is in relation to the missing multi-factor sign-in. Directive (nobody is told to do anything) and deterrent fail.
