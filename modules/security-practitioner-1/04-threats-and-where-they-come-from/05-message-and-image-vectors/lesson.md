+++
key = "message-and-image-vectors"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Joy searches for a courier's tracking page and lands on a page with a CAPTCHA: "Verify you are human: press Win+R, then Ctrl+V, then Enter." She does. The page had already copied a command to her clipboard, and the command downloads and runs malware on her PC.

Which control would most likely have stopped it?"""
hint = "Joy ran the attacker's command herself. What would have refused to run it?"

[[check.items.options]]
text = "multi-factor sign-in on Joy's email account"
why = "Multi-factor protects a sign-in. Nobody signed in to anything: Joy ran a command on her own PC."

[[check.items.options]]
text = "stricter scanning of every email attachment"
why = "There was no email and no attachment. The trap came from a web page, through Joy's own clipboard."

[[check.items.options]]
text = "keeping Joy's browser fully patched"
why = "No browser flaw was used. Joy ran the command herself, which a fully patched browser still lets her do."

[[check.items.options]]
text = "blocking scripts and the Run box for staff"
correct = true
why = "The attack only works if Joy's account can run the pasted command. With scripts and the Run box blocked for ordinary staff, the paste does nothing."
+++
# Message and image vectors

## Concept

Security+ sorts threat vectors, the routes in, into families. **Message-based** vectors deliver the attack in a message:

- **email**, Security basics' phishing;
- **SMS** texts and **RCS** (Rich Communication Services), SMS's richer successor in phones' built-in messaging apps; smishing works over both;
- **instant messaging** apps and **collaboration tools** (workplace chat), where a message from outside can look internal.

**Image-based** vectors hide it in something you look at:

- **QR codes**, which hide the address until scanned;
- **embedded content**, such as an image in a message that loads from the attacker's server;
- **fake CAPTCHA** pages: "to prove you're human", the page copies a command to your clipboard and tells you to paste it into the Run box or a terminal. You run it yourself, so no attachment is involved: the defence is on the PC, where an ordinary account shouldn't be able to run commands at all.

## Example

A library's catalogue asks visitors to tick "I'm not a robot" and pick the pictures with buses.

That's a real CAPTCHA: everything happens on the page. A real one **never** asks you to press keys outside the page, or to paste or run anything.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Blocking scripts and the Run box for ordinary staff is the only right pick: the fake CAPTCHA needs Joy's account to run the pasted command. Stricter attachment scanning is the tempting trap (no email or attachment was involved), and so is a fully patched browser (no flaw was used: Joy ran the command herself). Multi-factor sign-in fails: nobody signed in.
