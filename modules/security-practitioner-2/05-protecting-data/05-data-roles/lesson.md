+++
key = "data-roles"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Larkspur's staff pay data sits with its online payroll provider. Larkspur signed the contract with the provider and tells it what to do with the data. The provider runs its service on servers it rents from a cloud company it chose itself, and Larkspur has no contract with that company.

What is the cloud company's role, for Rosa's register?"""
hint = "who chose the cloud company, and who signed with whom?"

[[check.items.options]]
text = "a subprocessor, brought in by the payroll provider itself"
correct = true
why = "The payroll provider is Larkspur's processor. A company the processor brings in to help is a subprocessor, and the processor's duties pass down to it."

[[check.items.options]]
text = "a processor: it stores and handles Larkspur's pay data"
why = "It does handle the data, but for the provider, which chose it, not on Larkspur's instructions: that makes it a subprocessor."

[[check.items.options]]
text = "the data custodian: it looks after the storage and backups"

[[check.items.options]]
text = "a controller: it decides which servers hold the data"

[[check.items]]
label = "Item 2"
question = """For the customer list in the booking system: Nadia approved its classification and decides who may use it. Sam runs its database and backups and sets up the access groups Nadia approves. Each night an import job loads the day's new bookings into it. Lucia's team merges duplicate customers, fixes stale addresses and wrote the definition of a delivery address that every system now follows.

What is Lucia's role?"""
hint = "for each person or job, ask: decides, keeps it running, does routine work, or keeps it right?"

[[check.items.options]]
text = "data owner: her team decides what an address is"
why = "Nadia decides the classification and who may use the list. Defining an address keeps the data right, which is a steward's work."

[[check.items.options]]
text = "data custodian: her team keeps the list in working order"

[[check.items.options]]
text = "data operator: her team updates the records every week"
why = "An operator does routine work under others' rules, like the nightly import. Lucia's team sets the rules for what a good address is."

[[check.items.options]]
text = "data steward: her team keeps it accurate and consistent"
correct = true
why = "Quality and shared definitions are a steward's work. Nadia is the owner, Sam the custodian, and the import job the operator."
+++
# Data roles

## Concept

**Classify and label data** named the **data owner**: the person accountable for a set of data, who decides its classification and who may use it. Around the owner:

- **Data custodian**: looks after it day to day as the owner directs: storage, backups, approved access. Often IT.
- **Data steward**: keeps the data fit to use: its quality, its definitions, its correct use. Often someone in the business.
- **Data operator**: does routine work on the data, entering, updating or running jobs, under rules others set.

Privacy law adds roles between organisations:

- **Data controller**: the organisation that decides why and how personal data is processed, and answers for it.
- **Data processor**: one that processes it on the controller's instructions.
- **Data subprocessor**: one the processor brings in, such as its hosting company. The controller has no contract with it, but the processor's duties pass down to it.

## Example

A dental practice books patients through an online booking service. The practice decides which patient details are collected and why; the booking service stores and uses them only as the practice instructs.

The practice is the **controller**, and the booking service its **processor**.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | The role of a company the processor brings in |
| 2 | Telling owner, custodian, steward and operator apart |

Item 1: a subprocessor is the only right pick: the payroll provider, which acts on Larkspur's instructions, is the processor, and it chose the cloud company. Processor is the tempting trap (the cloud company handles the data, but for the provider, not for Larkspur); custodian is a role inside an organisation; choosing servers doesn't make it a controller, which decides why the data is processed. Item 2: steward is the only right pick: Lucia's team keeps the data accurate and defines what an address is. Operator is the tempting trap (the nightly import is the operator); Nadia is the owner and Sam the custodian.
