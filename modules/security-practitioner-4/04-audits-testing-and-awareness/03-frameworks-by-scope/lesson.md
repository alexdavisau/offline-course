+++
key = "frameworks-by-scope"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """From March, Larkspur's booking site will take card payments for parcel pick-ups. Larkspur's bank says it must then meet the card schemes' data security standard every year: the same one a shop in Japan or Brazil meets.

Which scope brings that standard in?"""
hint = "a shop anywhere meets it, but what makes Larkspur one of the organisations that must?"

[[check.items.options]]
text = "international, as shops in any country meet it"
why = "It's used worldwide, but it reaches Larkspur only because Larkspur will take cards. An international standard is one you adopt."

[[check.items.options]]
text = "region-specific, as an Australian bank asks"
why = "The bank passes the rule on, but a bank anywhere would. Where Larkspur is doesn't bring it in."

[[check.items.options]]
text = "a framework Larkspur may choose to adopt"
why = "It isn't a choice: without it, Larkspur can't keep taking cards."

[[check.items.options]]
text = "industry-based: its new line of business"
correct = true
why = "It applies because of an activity, taking cards, wherever the organisation is: an industry-based standard."

[[check.items]]
label = "Item 2"
question = """Customers in New Zealand and Singapore now ask Larkspur to prove its security. Margaret wants one certificate that every customer, in any country, will recognise, issued by an accredited body after an audit.

What kind of standard should Larkspur seek it against?"""
hint = "which kind is written to be used, and certified, the same way everywhere?"

[[check.items.options]]
text = "region-specific: one for each country it serves"
why = "That's several standards and several proofs. Margaret wants one that every country's customers accept."

[[check.items.options]]
text = "an international one, not tied to any place"
correct = true
why = "A standard written for any organisation, anywhere, and certified by accredited bodies, such as ISO/IEC 27001: an international standard."

[[check.items.options]]
text = "industry-based: the freight sector's own"
why = "A freight rule would apply because of what Larkspur does, and customers outside freight might not know it."

[[check.items.options]]
text = "a contract clause, agreed customer by customer"
why = "A clause per customer is a separate promise to each, checked by each. Margaret wants one proof that every customer accepts."

[[check.items]]
label = "Item 3"
question = """Victoria's health department wants Larkspur to move its vaccines from the Melbourne depot. It requires every supplier to meet the state government's own data security standard.

Which scope is that standard?"""
hint = "vaccines are the cargo, but who sets the rule, and for whom?"

[[check.items.options]]
text = "industry-based, as the cargo is medicines"
why = "The rule covers every supplier to the state, whatever it carries or sells. The health cargo doesn't bring it in."

[[check.items.options]]
text = "international, as any supplier must meet it"
why = "Only suppliers to that one state's government must. It's tied to a place."

[[check.items.options]]
text = "region-specific: tied to that one state"
correct = true
why = "A state government's standard for those it deals with applies because of where Larkspur works: region-specific."

[[check.items.options]]
text = "a framework, so Larkspur may decide"
why = "The department requires it of every supplier. For this work it isn't optional."
+++
# Standards by scope

## Concept

Security basics' **Frameworks: good practice, organised** and **Laws and regulations** named the documents. Which ones apply to an organisation depends on its scope, and the exam sorts standards three ways:

- **Industry-based**: they apply because of what you do. Taking card payments brings in the card industry's **PCI DSS**, wherever you are; handling health records can bring in that sector's rules.
- **Region-specific**: they apply because of where you work, or where the people you serve are. GDPR reaches organisations outside Europe that offer goods or services to people in the EU; Australia's Essential Eight is a regional control set many Australian organisations adopt.
- **International**: written for anyone, anywhere, and adopted by choice or because customers ask, often to be certified, such as ISO/IEC 27001.

Ask what brings a standard in: an activity, a place, or a choice to show everyone one recognised standard.

## Example

A Melbourne florist's website takes orders, priced in euros, for delivery to people in France.

Europe's GDPR now reaches the florist, because it offers its service to people in the EU: a **region-specific** rule, although the florist is in Australia.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Taking card payments |
| 2 | One certificate for customers abroad |
| 3 | A state government's rule for suppliers |

Item 1: industry-based is the only right pick: taking cards brings the standard in. International is the tempting trap, as shops everywhere meet it, but Larkspur doesn't adopt it by choice. The bank's country doesn't matter, and it isn't optional.

Item 2: an international standard is the only right pick: one certificate recognised everywhere. Region-specific is the tempting trap, but that means a standard per country. A freight rule wouldn't be known outside freight, and a clause per customer is many proofs, not one.

Item 3: region-specific is the only right pick: the state sets it for everyone it deals with. Industry-based is the tempting trap, because the cargo is medicines, but the rule covers every supplier, whatever it does.
