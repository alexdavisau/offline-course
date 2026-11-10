+++
key = "redundancy"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Booking runs on three servers behind a load balancer. On Monday mornings each runs at about 75% of what it can handle. There's no autoscaling.

One server fails at 9 am on a Monday. What happens, and what does it show?"""
hint = "add up the work of three servers at 75%, then share it between two."

[[check.items.options]]
text = "the other two carry on: load balancing gives high availability"
why = "Load balancing spreads the work; it doesn't create room. The two left would each need about 112% of what they can handle."

[[check.items.options]]
text = "a cluster member takes over the failed server's work and data"
why = "These servers are load balanced, not clustered: nothing moves the failed one's work but the load balancer."

[[check.items.options]]
text = "the other two can't carry it: the spare room isn't there at peak"
correct = true
why = "The failed server's share pushes the other two to about 112% each. Load balancing gives high availability only with room to spare."

[[check.items.options]]
text = "nothing changes: the load balancer just stops sending it requests"
why = "It does stop sending it requests, and that's the problem: the other two get them all."

[[check.items]]
label = "Item 2"
question = """Last month a faulty update from the maker of the virtualisation platform that Larkspur's cloud provider uses in every region crashed every server on it for six hours. Booking was down the whole time, though its three servers sat in separate data centres of the provider's Sydney region.

Which change would have kept booking running?"""
hint = "what did every server that crashed have in common?"

[[check.items.options]]
text = "a standby on another provider's platform, still in Australia"
correct = true
why = "Another provider on another platform: one maker's faulty update can't reach both."

[[check.items.options]]
text = "more servers, in every Australian region the provider has"
why = "Every one of them runs the same platform, so the same update crashes them all."

[[check.items.options]]
text = "clustering the three servers, so any one can take the others' work"
why = "All three crashed at once, so there's no member left to take over."

[[check.items.options]]
text = "autoscaling, so each crashed server is replaced by a new one at once"
why = "The new servers start on the same platform and crash the same way."

[[check.items]]
label = "Item 3"
question = """Ana is redesigning the booking database. It must keep running if a server fails, and two customers must never be sold the same dock slot.

Which design fits?"""
hint = "if two servers each kept their own copy, what would happen when both were asked for the last slot?"

[[check.items.options]]
text = "a load balancer over two database servers, each keeping its own copy"
why = "Two copies take bookings separately, so both can sell the same slot."

[[check.items.options]]
text = "autoscaling, adding database servers when bookings rise"
why = "Autoscaling handles busy times; it doesn't keep the data in one place or cover a failed server by itself."

[[check.items.options]]
text = "a nightly copy to a standby server, switched over by hand"
why = "It covers a failure only after someone switches it, and the day's bookings are lost."

[[check.items.options]]
text = "a two-server database cluster, with failover between members"
correct = true
why = "Its members share one set of data, so a slot taken through one is taken for all, and the other member carries on if one fails."
+++
# Redundancy

## Concept

**High availability** means a service keeps running when a part fails: no single part whose failure stops it all. Ways to get there:

- **Load balancing**: requests are spread across several servers. If one fails, the rest take its share, but only if they have room: two servers each at 70% can't carry 140%.
- **Clustering**: servers that act as one over the same data, so another member takes over a failed member's work.
- **Autoscaling**: servers added as demand rises and removed as it falls. It handles load, not failures by itself.
- **Platform diversity**: more than one vendor, hardware type or virtualisation platform, so one flaw or faulty update can't stop everything.
- **Multicloud**: more than one cloud provider, so one provider's outage doesn't stop you.

**Storage** needs the same thought: RAID, such as mirrored disks, survives a failed disk, nothing more.

## Example

A sports club's court-booking site runs on two servers. On Sunday nights, when the next week's courts open, autoscaling adds four more and removes them by midnight. One Tuesday a server failed, and the other, at 30% on a weekday, took its work without trouble.

**Autoscaling** carried Sunday's crowd; the spare room on Tuesday came from two servers lightly loaded.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Whether load balancing gives high availability at a given load |
| 2 | Surviving one platform's fault |
| 3 | Keeping one set of data through a failure |

Item 1: the other two can't carry it is the only right pick: three servers at 75% is 225% of one server's work, or about 112% each for the two left. That load balancing gives high availability is the tempting trap (only with room to spare); there's no cluster; the load balancer stopping requests is what overloads the others. Item 2: a standby at a second provider on another platform is the only right pick: every crashed server shared one platform. More regions, clustering and autoscaling all stay on that platform. Item 3: a database cluster is the only right pick: its members share one set of data, so a slot can't be sold twice, and one carries on if the other fails. Load-balanced separate copies are the tempting trap (they can both sell the last slot); autoscaling handles load; a nightly standby loses the day's bookings.
