+++
key = "account-types"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """At 6 am the identity provider that every Larkspur sign-in goes through is down, and single sign-on with it. Sam has to get into the cloud console to undo the setting that broke it. His own admin account signs in through single sign-on, like everyone else's.

Which account should he use?"""
hint = "which accounts still work when single sign-on doesn't?"

[[check.items.options]]
text = "the emergency access account, whose every use sends the team an alert"
correct = true
why = "Emergency access doesn't depend on single sign-on, so it works during this outage. Its use raises an alert, and afterwards it's reviewed and its password changed."

[[check.items.options]]
text = "his own global admin account, which holds every right the console has"
why = "It has the rights, but it signs in through single sign-on, which is down: the most powerful account is no use if it can't sign in."

[[check.items.options]]
text = "the booking server's local admin account, which he can still reach"
why = "Local admin reaches one machine, not the cloud console where the broken setting is."

[[check.items.options]]
text = "the cloud vendor's third-party support account, with their engineer on the phone"
why = "A third-party account is for outsiders' own work, and handing an outsider's account to Sam mixes up who did what."

[[check.items]]
label = "Item 2"
question = """An engineer from the scanner maker will update Larkspur's handhelds remotely over the next fortnight, then leave. She needs the scanner management console and nothing else.

What should Sam set up?"""
hint = "if a handheld breaks during the update, whose actions will the console's log show?"

[[check.items.options]]
text = "a service account for the scanner console, its password given to the maker"
why = "Service accounts are for programs. Shared with a company, its password outlives the job, and nobody can tell which engineer used it."

[[check.items.options]]
text = "the maker's shared support login, limited to that console, for two weeks"
why = "It's limited and dated, but shared: the console's log can't tell which of the maker's engineers did what, and anyone there who knows the password can use it."

[[check.items.options]]
text = "a third-party account in her name, limited to that console, for two weeks"
correct = true
why = "A third-party account is named to the outsider, limited to what they support, and set to expire, so access ends with the job."

[[check.items.options]]
text = "the emergency access account's password, changed as soon as she has finished"
why = "Emergency access is for when normal sign-in is broken, not for planned work, and it reaches far more than the scanners."

[[check.items]]
label = "Item 3"
question = """This afternoon Ben must install a label-printer driver on the three packing PCs at the Geelong depot. His everyday account can't install software anywhere.

Which access fits the job?"""
hint = "how many machines does the job touch?"

[[check.items.options]]
text = "membership of the global admin group, removed again at the end of the day"
why = "Removing it later is good, but for those hours Ben's account could change every machine Larkspur has, for a job on three."

[[check.items.options]]
text = "local admin rights on those three PCs, and on no other machine at all"
correct = true
why = "Local privileged rights cover one machine each: the three PCs the job needs, and none of the rest."

[[check.items.options]]
text = "the Geelong depot's shared admin login, which the team there already uses"
why = "A shared login hides who did what, and it's still admin on whatever it reaches."

[[check.items.options]]
text = "a service account that pushes the driver to every PC in the company"
why = "A service account is for a program, and this one would reach every PC to change three."
+++
# Account types

## Concept

**Security basics** split accounts into user, privileged and service accounts. The exam adds detail:

- **Global privileged** accounts (a domain or cloud admin) control every system; **local privileged** accounts are admin on one machine only. Give local rights when a job touches a few machines.
- **Service accounts** run programs; nobody signs in with them by hand.
- **Third-party accounts** are for people from outside, such as a vendor's engineer: named to the person, limited to what they support, and set to expire.
- **Emergency access** (break-glass) accounts are for when normal sign-in is broken, say an identity provider outage. They don't depend on single sign-on, their passwords are sealed, every use raises an alert, and each use is reviewed and the password then changed.

A **shared account**, used by several people, hides who did what: avoid them.

## Example

A sports club's IT, run by volunteers:

- the treasurer is local admin on the office PC, to install the accounts program;
- the club's online services have one global admin, the volunteer who manages them;
- the ticketing company's support engineer gets an account in her name that ends when the season does;
- an emergency account's password sits in a sealed envelope in the club safe, and opening it texts the committee.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Getting in while single sign-on is down |
| 2 | A vendor's engineer for two weeks |
| 3 | A driver on three PCs |

Item 1: the emergency access account. Sam's global admin account is the tempting trap: it has the rights but signs in through single sign-on. Local admin reaches one server, and a vendor's account is for the vendor.

Item 2: a third-party account in her name, limited and expiring. The maker's shared support login is the tempting trap: limited and dated, but shared, so the log can't say who did what. A service account is for programs, and emergency access reaches far too much.

Item 3: local admin on the three PCs. Global admin for the day is the tempting trap: time-limited, but it reaches every machine. A shared login hides who did what, and a company-wide service account is far too wide.
