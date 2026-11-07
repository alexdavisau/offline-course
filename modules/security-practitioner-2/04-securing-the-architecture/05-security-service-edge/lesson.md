+++
key = "security-service-edge"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Larkspur keeps its own files in a cloud storage service. Rosa finds that some staff also sign in to the same service with personal accounts, upload Hollin delivery lists there, and share public links. They do it from home and from the office alike.

Blocking the service would stop Larkspur's own work. Which part of an SSE service fits the problem?"""
hint = "the site itself is allowed. What has to tell Larkspur's account from a personal one, and see what's shared?"

[[check.items.options]]
text = "ZTNA, so staff reach only the apps they're allowed to use"
why = "ZTNA connects people to Larkspur's own apps. The storage service is someone else's, and it's allowed."

[[check.items.options]]
text = "a secure web gateway, filtering the sites staff can browse to"
why = "A gateway can allow or block the site, but the site has to stay allowed. The problem is which account is used and what's shared."

[[check.items.options]]
text = "a full-tunnel VPN, so all staff traffic passes head office"
why = "It would bring the traffic home, but nothing at head office tells a personal account from Larkspur's either."

[[check.items.options]]
text = "a CASB, controlling accounts and sharing inside cloud apps"
correct = true
why = "A cloud access security broker sees how cloud apps are used: it can allow Larkspur's account, block personal ones and stop public links."

[[check.items]]
label = "Item 2"
question = """Hollin's auditor needs Larkspur's temperature-report app for two weeks, from her own firm's laptop, which Larkspur doesn't manage. Tom won't put that laptop on Larkspur's network. Each of her requests must be checked, and she must see nothing but that one app.

Which should Larkspur use?"""
hint = "one app, checked per request, and never on the network. Which option gives each of those?"

[[check.items.options]]
text = "a secure web gateway, filtering every site she browses to"
why = "A gateway filters where she goes on the web; it doesn't give her Larkspur's app."

[[check.items.options]]
text = "a remote-access VPN account, limited to two weeks"
why = "A VPN puts her laptop on Larkspur's network, which Tom ruled out."

[[check.items.options]]
text = "ZTNA, from Larkspur's SSE provider, for her account"
correct = true
why = "Zero trust network access connects a person to one app, never to the network, and checks each request."

[[check.items.options]]
text = "SASE's network links, joining her firm's office to Larkspur"
why = "That joins two networks: her whole firm would be one link away from Larkspur's."
+++
# Security service edge

## Concept

Staff now work from anywhere, and much of what they use is in the cloud. **SSE** (security service edge) moves security there too: a provider runs it from its cloud, close to each user, instead of boxes at head office. The objectives name SSE; its usual parts are:

- a **secure web gateway** (SWG): filters users' web traffic, such as blocked sites and malicious downloads, wherever they browse;
- a **CASB** (cloud access security broker): sees and controls how cloud apps are used: which accounts, what's uploaded, what's shared;
- **ZTNA** (zero trust network access): connects a person to one application, checking each request, never to the network.

A remote-access VPN puts the device on the network; ZTNA puts it in front of one app. **SASE** (secure access service edge) is SSE plus the networking that links sites, from one provider.

## Example

A local council's staff browse from home and from libraries. Its SSE provider's **secure web gateway** blocks a known malicious download on a planner's laptop at a library, with nothing at the council's office in the path. The gateway goes where the users are.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Controlling use of a cloud app that must stay allowed |
| 2 | Giving one outsider one app without the network |

Item 1: a CASB is the only right pick: it tells Larkspur's account from personal ones and controls sharing. The secure web gateway is the tempting trap (it can only allow or block the site, which must stay allowed); ZTNA is for Larkspur's own apps; a full tunnel brings traffic home without telling the accounts apart. Item 2: ZTNA is the only right pick: one app, each request checked, never the network. The VPN is the tempting trap (it puts her laptop on the network); a gateway filters browsing; SASE's links join networks.
