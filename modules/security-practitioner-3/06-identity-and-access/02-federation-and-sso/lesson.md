+++
key = "federation-and-sso"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The tracking app will offer each customer delivery slots that fit their calendar, which they keep with another company's online service. Customers already sign in to the tracking app with their Larkspur login. The app needs to read their busy times and nothing else, and a customer must be able to switch that off later.

What should the tracking app use?"""
hint = "the app already knows who the customer is. What it lacks is the customer's permission to do one thing at the calendar service."

[[check.items.options]]
text = "OpenID Connect, so the calendar service tells the app who the customer is"
why = "OpenID Connect adds sign-in to OAuth. The app already knows who the customer is; what it needs is permission to read, which is OAuth's part."

[[check.items.options]]
text = "OAuth, so the customer grants the app a token that can read their calendar"
correct = true
why = "That's delegated authorisation: the customer grants a narrow token, the app never sees their password, and the customer can revoke the token at the calendar service."

[[check.items.options]]
text = "SAML, so the calendar service sends the app a signed statement about them"
why = "A SAML assertion says who someone is, for signing in to a web app. It doesn't let the app read anything."

[[check.items.options]]
text = "LDAP, so the app can look the customer up in the calendar service's records"
why = "LDAP queries an organisation's own directory; a company doesn't open its directory to other companies' apps."

[[check.items]]
label = "Item 2"
question = """Hollin Pharma's quality staff will use Larkspur's audit portal, a web app. Rosa wants them to sign in with the Hollin accounts they already have, so that a Hollin leaver loses access as soon as Hollin disables them, and so that Larkspur never handles their passwords.

Which approach fits?"""
hint = "two needs: Hollin keeps control of its own people, and their passwords never reach Larkspur. Which option meets both, and actually says who the user is?"

[[check.items.options]]
text = "LDAP: the portal checks each password against Hollin's directory"
why = "The portal would receive every password to check it, and Hollin would have to expose its directory to another company."

[[check.items.options]]
text = "OAuth alone: Hollin grants the portal a token to read users' files"
why = "OAuth on its own grants access to things; it doesn't tell the portal who has signed in."

[[check.items.options]]
text = "a Larkspur account for each of them, disabled when Hollin says so"
why = "Larkspur would hold their passwords, and a leaver keeps access until someone remembers to tell Rosa."

[[check.items.options]]
text = "SAML: Hollin's sign-in vouches for each one in a signed assertion"
correct = true
why = "Federation: Hollin signs its staff in and sends the portal a signed assertion. Disable someone at Hollin and they can't get a new assertion, and Larkspur never sees a password."

[[check.items]]
label = "Item 3"
question = """Each depot's handheld scanners run an app on Larkspur's own network, and the app has no web browser. When a picker signs in, the app must find which depot group they belong to, from the same accounts and groups that Larkspur's PCs and file shares already use.

What does the app need?"""
hint = "nothing here crosses to another organisation, and there's no browser to send anyone to a sign-in page."

[[check.items.options]]
text = "SAML, so each scanner receives a signed assertion from a sign-in page"
why = "SAML passes its assertion through a browser, which the scanner app doesn't have."

[[check.items.options]]
text = "OAuth, so each picker approves the scanner reading their group once"
why = "OAuth delegates access to an app on someone's behalf. Reading a group from Larkspur's own records needs no delegation."

[[check.items.options]]
text = "LDAP, to query Larkspur's directory for the picker's memberships"
correct = true
why = "LDAP is the protocol for looking up accounts and group membership in an organisation's directory, the one the PCs and file shares already use."

[[check.items.options]]
text = "OpenID Connect, so a picker signs in once and gets an ID token"
why = "OpenID Connect sends the user to a sign-in page in a browser, and is aimed at apps and sites, not a lookup on the inside network."
+++
# Federation and single sign-on

## Concept

**Federation** is trust between organisations: one accepts the other's word about who a user is, so people sign in with the account they already have. **Single sign-on** (**SSO**) is what the user sees: one sign-in, many systems.

- **SAML**: an identity provider sends the app a signed XML **assertion** naming the user, passed through the browser. The usual choice for organisations' web apps.
- **OAuth**: **delegated authorisation**. The user approves, and an app gets an **access token** to do one limited thing on their behalf, such as reading a calendar, without their password. On its own it doesn't say who the user is.
- **OpenID Connect** (**OIDC**): sign-in built on OAuth, adding an **ID token** that names the user. Common in newer and mobile apps.
- **LDAP**: a protocol for looking up accounts and groups in an organisation's own directory.

## Example

A local council runs its libraries:

- Residents sign in to the library app with their council login: **OIDC**.
- The app adds due dates to a resident's calendar, with their approval: **OAuth**.
- Branch PCs find which branch group a librarian is in: **LDAP**.
- Staff of the neighbouring council use the shared catalogue with their own council's login: **SAML**.

Each choice is decided by what the system needs: to know who someone is, to act for them, or to look them up.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | The tracking app reading a customer's calendar |
| 2 | Hollin's staff signing in to the audit portal |
| 3 | Scanners finding a picker's depot group |

Item 1: OAuth, a narrow token the customer can revoke. OpenID Connect is the tempting trap: it adds sign-in, which the app doesn't need. SAML says who someone is, and LDAP queries an organisation's own directory.

Item 2: SAML, so Hollin vouches for its own staff and Larkspur sees no passwords. LDAP is the tempting trap: the portal would handle every password. OAuth alone doesn't identify anyone, and separate Larkspur accounts leave leavers in place.

Item 3: LDAP, a lookup in Larkspur's own directory. SAML and OpenID Connect need a browser sign-in page, and OAuth delegates access rather than looking something up.
