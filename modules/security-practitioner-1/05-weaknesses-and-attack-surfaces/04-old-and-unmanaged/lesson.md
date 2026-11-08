+++
key = "old-and-unmanaged"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Larkspur's cold-room controllers run firmware 2.4, released in 2023. Last month their maker published firmware 2.6, which fixes a flaw it has made public, and it now sells a newer controller model too.

Sam is the controllers' owner in the inventory and manages them from his console, but he hasn't installed 2.6 yet. Which label fits the controllers, and so which fix?"""
hint = "the maker shipped a fix only last month. What does that say about whether it still supports these controllers?"

[[check.items.options]]
text = "unsupported: replace them, as the firmware dates from 2023"
why = "Unsupported means the maker no longer releases fixes. It released one last month, so the controllers are still supported, however old their firmware is."

[[check.items.options]]
text = "obsolete: retire them, as a newer model is now on sale"
why = "A newer model on sale doesn't make these unsafe while their maker still fixes them. Retiring them wouldn't be the fix for this flaw: installing 2.6 is."

[[check.items.options]]
text = "unmanaged: give them an owner, as nobody updated them"

[[check.items.options]]
text = "unpatched: update them, as their maker still ships fixes"
correct = true
why = "A fix exists and isn't installed yet: that's unpatched. The maker still supports the controllers, so the fix is to install 2.6."
+++
# Old, unmanaged and unapproved

## Concept

Old and forgotten systems are easy ways in. Each label has its own fix:

- **unpatched**: a fix exists but hasn't been installed. Install it;
- **unsupported** (end of support, from Security basics): the maker no longer releases fixes, so new flaws stay open for good. Replace it, or isolate and watch it;
- **obsolete** (or legacy): outdated, often no longer sold, though maybe still supported. Plan its replacement;
- **unmanaged**: nobody owns it or keeps it up to date, often missing from the inventory. Give it an owner;
- **rogue device**: hardware connected without approval, such as a personal Wi-Fi router on the office network (a **rogue access point**). Remove it;
- **shadow IT**: systems or services used without IT's approval, often cloud apps bought on a card. Bring them under review.

Check the facts first: who owns it, does the maker still ship fixes, did IT approve it?

## Example

A school's office staff pay for an online survey app on a credit card and upload every parent's email address to it. IT never approved it and doesn't know it exists.

That's **shadow IT**. The fix isn't a patch: IT reviews the app and either approves it or moves the survey to a tool it already runs.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. "Unpatched: update them" is the only right pick: the maker released 2.6 last month, so the controllers are still supported, and the fix is to install it. Unsupported is the tempting trap (the firmware is from 2023, but its maker still ships fixes). Obsolete tempts because a newer model is on sale, but retiring them isn't the fix for a flaw 2.6 already fixes. Unmanaged fails: Sam owns and manages them; he just hasn't installed the fix yet.
