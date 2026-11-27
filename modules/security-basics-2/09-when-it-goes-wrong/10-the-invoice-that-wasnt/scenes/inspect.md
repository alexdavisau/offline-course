+++
id = "inspect"
question = "How do you check?"
reveals = ["lookalike", "master-number"]

[[choices]]
text = "Call Coastline on the number in Larkspur's supplier file"
to = "call-known"
needs = ["master-number"]

[[choices]]
text = "Call the number in the email's signature, since it's right there"
to = "called-attacker"
+++
You look at the sender's address. It's `coastline-pakaging.example`. Coastline's address in the supplier file is `coastline-packaging.example`. One letter is missing.

Maybe Coastline has a new address with a typo in it. Maybe it isn't Coastline at all. The supplier file also has a phone number for Coastline's accounts team, and it isn't the one in the email.
