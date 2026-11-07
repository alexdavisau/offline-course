+++
key = "indicators-of-compromise"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """The booking server writes a line for every request it answers: about one a second, all night. This morning Sam finds nothing in its log between 02:10 and 02:55. The load balancer in front of it passed it 2,700 requests in those 45 minutes, and the log file is 3 MB smaller than it was at midnight.

Which indicator is this?"""
hint = "compare the file's size now with its size at midnight."

[[check.items.options]]
text = "log manipulation: lines were deleted after they were written"
correct = true
why = "Requests arrived but left no lines, and the file shrank: lines were removed after they were written, the mark of someone covering their tracks."

[[check.items.options]]
text = "no indicator: busy systems have quiet spells overnight"
why = "The load balancer shows the server was busy the whole time, so the quiet is only in the log."

[[check.items.options]]
text = "a timestamp fault: the server's clock skipped ahead by 45 minutes"
why = "A clock that jumped would still leave the requests' lines in the file, with later times, and a jump never makes a file smaller."

[[check.items.options]]
text = "excessive resource use: the server was too busy to write its log"
+++
# Indicators of compromise

## Concept

An **indicator of compromise** (**IoC**) is evidence that an attacker has been, or is, inside a system. Some are known-bad values: a file's **hash**, an **IP address**, a **domain**. Others are behaviour:

- **malicious processes**, and **file system artefacts** such as new files in odd places (the objectives spell it "artifacts");
- **timestamps** that don't fit: work at 3 am, a file dated before its folder existed;
- **log manipulation**: lines deleted or logs cleared, so a busy system goes quiet;
- **excessive resource consumption**: disk, processor or network far above normal;
- **plaintext strings**: readable commands or addresses inside a file;
- **account lockouts**: someone guessing passwords;
- **impossible travel**: sign-ins from two places too far apart for the time between;
- **concurrent sessions**: one account signed in twice at once.

Most signs have innocent explanations too, so look for the evidence that rules them out.

## Example

A vet clinic's reception account signs in from Hobart at 10:02, then from Perth at 10:20.

Nobody crosses 3,000 km in 18 minutes: that's **impossible travel**, and a sign the account's password is in someone else's hands.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Log manipulation is the only right pick: the load balancer proves 2,700 requests reached the server, none left a line, and the file shrank, so lines were removed after they were written. The clock fault is the tempting trap (it would explain a gap, but the lines would still be there with later times, and the file wouldn't shrink). "No indicator" fails: the server was busy all along. Excessive resource use fails: a busy server writes more, and nothing explains the smaller file.
