+++
key = "cloud-architecture"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Ana's team is moving the delivery-label job out of the booking app, at the same cloud provider as before.

Her code now runs for under a second each time a booking is confirmed, and Larkspur is billed for each run. At 3 am, with no bookings, nothing of it is running at all. There's no operating system for Sam to patch.

Which model is this?"""
hint = "ask what is running at 3 am, and whether anything is waiting for calls."

[[check.items.options]]
text = "microservices: the label job is now a small service of its own"
why = "A microservice keeps running and answers calls from other services. This code runs only when a booking arrives, then stops."

[[check.items.options]]
text = "containers: the code is packaged with everything it needs"
why = "A container still has to be kept running somewhere; this code doesn't exist between bookings."

[[check.items.options]]
text = "serverless: code that runs only when an event arrives"
correct = true
why = "It runs per booking, is billed per run and leaves no server for Larkspur to patch: that's serverless."

[[check.items.options]]
text = "multicloud: the job has moved to a provider of its own"

[[check.items]]
label = "Item 2"
question = """The tracking app used to be one program. Ana has split it into 14 small services that call each other over APIs. They still run on the same two servers, behind the same firewall.

Sam finds that the parcel-history service answers any request from inside Larkspur's cloud network, without asking who's calling.

What does the split need most that the single program didn't?"""
hint = "the firewall sees traffic arriving from outside. What sees the calls between the 14 services?"

[[check.items.options]]
text = "a stronger firewall in front of the app, since the edge has grown"
why = "The edge is the same one firewall. What's new is 14 services calling each other inside it."

[[check.items.options]]
text = "every service authenticating each request it gets"
correct = true
why = "Every call between services is now an interface: each service needs its own identity, and each must check the caller's."

[[check.items.options]]
text = "one API key shared by all 14 services, so they can trust each other"
why = "Steal it from any one service and all 14 open up. Each service needs an identity of its own."

[[check.items.options]]
text = "patching more often, since each service needs a server of its own"
why = "They still run on the same two servers. The number of servers didn't grow; the number of interfaces did."
+++
# Cloud architecture

## Concept

Security basics covered where systems run (public, private, hybrid and community clouds) and who patches what. Here: how they're built, and what each shape adds to secure.

- **Serverless**: you upload functions, and the provider runs each one only when an event arrives, billing per run. There's no server for you to patch, but every function has its own permissions, triggers and secrets to get right.
- **Microservices**: one app split into small services that call each other over APIs. A flaw stays in one service, but every call is an interface to authenticate and encrypt, and every service needs an identity.
- **Containers** package code with what it needs to run, often to host microservices: a way to run code, not an architecture in themselves.
- **Multicloud**: more than one provider, for resilience or price. Each has its own accounts, settings and logs, so policies must match across them.

## Example

A community radio station streams from two cloud providers, so that if one fails the other carries on. Its volunteer admin now looks after two sets of accounts, two sets of firewall rules and two logs. When an attacker gets in, it's through an old account left on the second provider, which nobody had checked since the move.

Two providers at once is **multicloud**: better resilience, and twice the settings to keep in line.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Telling serverless from microservices, containers and multicloud by how the code runs |
| 2 | What a microservices split adds to secure |

Item 1: serverless is the only right pick: the code runs per booking, is billed per run, and nothing of it runs between bookings. Microservices is the tempting trap (the job is small and separate, but a microservice keeps running and answers calls); containers are a packaging, not this model; multicloud fails because the job stayed at the same provider. Item 2: every service authenticating each request is the only right pick: the 14 services' calls to each other are new interfaces, inside the firewall. A stronger firewall is the trap (the edge didn't change); one shared key would make one theft open all 14; and the services still run on the same two servers.
