+++
id = "mailbox"
question = "What do you do?"
reveals = ["fake-login", "fwd-rule"]

[[choices]]
text = "Remove the rule, reset Kenji's password, sign out every session, and keep the freeze on"
to = "contain"
needs = ["fwd-rule"]

[[choices]]
text = "Reset Kenji's password: that locks the attacker out"
to = "password-only"
+++
The sign-in history shows a sign-in from overseas two weeks ago, the evening of the day Kenji typed his password into a "document sharing" page that came in an email.

And there's a rule on Kenji's mailbox that nobody at Larkspur set up. For two weeks it has sent a copy of every supplier email to an outside address.
