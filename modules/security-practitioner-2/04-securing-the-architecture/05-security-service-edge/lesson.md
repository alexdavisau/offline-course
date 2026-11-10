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
why = "A gateway filters browsing by site and content. Telling Larkspur's account from a personal one inside an allowed service, and stopping its public links, is a CASB's job."

[[check.items.options]]
text = "a full-tunnel VPN, so all staff traffic passes head office"
why = "It would bring the traffic home, but nothing at head office tells a personal account from Larkspur's either."

[[check.items.options]]
text = "a CASB, controlling accounts and sharing inside cloud apps"
correct = true
why = "A cloud access security broker sees how cloud apps are used: it can allow Larkspur's account, block personal ones and stop public links."

[[check.items]]
label = "Item 2"
question = """Hollin's auditor needs Larkspur's temperature-report app for two weeks, from her own firm's laptop, which Larkspur doesn't manage.

Last year a visiting consultant was given a VPN account, and his laptop scanned the whole office network from the inside.

Which option gives her the app with the least reach?"""
hint = "what can a laptop reach once it's on the network, and does she need that?"

[[check.items.options]]
text = "a secure web gateway, filtering every site she browses to"
why = "A gateway filters where she goes on the web; it doesn't give her Larkspur's app."

[[check.items.options]]
text = "a remote-access VPN account, limited to two weeks"
why = "Even for two weeks, it puts her laptop on the network, as the consultant's was: everything the network allows is in reach. It's also one more account that user management has to remember to end."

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

Staff work from anywhere, using cloud apps. **SSE** (security service edge) moves security there too: a provider runs it close to each user, not in boxes at head office. Its usual parts:

- a **secure web gateway** (SWG): filters web traffic by site and content, downloads included, wherever users browse;
- a **CASB** (cloud access security broker): controls how cloud apps are used: which accounts, what's uploaded, what's shared;
- **ZTNA** (zero trust network access): connects a person to one application, checking each request, never to the network.

A remote-access VPN puts the device on the network; ZTNA puts it in front of one app. **SASE** (secure access service edge) adds the networking that links sites.

Behind it all sits **user management**: each person's access is created, changed and removed in one directory as they join, move and leave, so an ended account loses every remote path.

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

Item 1: a CASB is the only right pick: it tells Larkspur's account from personal ones and controls sharing. The secure web gateway is the tempting trap (it filters browsing by site and content, and the site must stay allowed; telling the accounts apart and stopping public links is a CASB's job); ZTNA is for Larkspur's own apps; a full tunnel brings traffic home without telling the accounts apart. Item 2: ZTNA is the only right pick: one app, each request checked, never the network, so her laptop can't reach what the consultant's did. The time-limited VPN is the tempting trap (it still puts her laptop on the network); a gateway filters browsing; SASE's links join networks.
