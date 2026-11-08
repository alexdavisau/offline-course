+++
key = "recovery-sites"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hollin's contract sets two targets for the tracking app after a disaster: running again within 12 hours, and no more than one hour of scans lost. Today the app's backups are copied off site once a night, and Larkspur has no recovery site.

Which set-up meets both targets at the lowest cost?"""
hint = "the 12 hours picks the kind of site. What decides how many scans are lost?"

[[check.items.options]]
text = "a hot site, kept in step with the live app at all times"
why = "It would meet both targets, at the highest price. The hour is an RPO, met by copying the data hourly, which a warm site can take too."

[[check.items.options]]
text = "a warm site, with the backups copied to it every hour"
correct = true
why = "A warm site is running in hours, inside the 12, and hourly copies keep the loss under an hour."

[[check.items.options]]
text = "a cold site, with the backups copied to it every hour"
why = "Hourly copies meet the RPO, but a cold site takes days to equip and set up."

[[check.items.options]]
text = "a warm site, with the nightly backups copied to it as now"
why = "It's running in time, but a failure late in the day loses nearly a day of scans."

[[check.items]]
label = "Item 2"
question = """Booking runs in its cloud provider's Sydney region and holds Hollin's records, which must stay in Australia. Sam has four candidates for its recovery site.

Which should he choose?"""
hint = "picture one bad storm or blackout across Sydney: which candidates go down with booking? And which rule still applies?"

[[check.items.options]]
text = "a second Sydney data centre, 5 km away, with its own network link"
why = "One storm, flood or blackout across Sydney could take both."

[[check.items.options]]
text = "a region overseas: cheaper, and far from any Australian disaster"
why = "Hollin's records must stay in Australia, however far away the region is."

[[check.items.options]]
text = "another hall of the same Sydney data centre, with its own power feed"
why = "Its own power helps, but a fire, a flood or the building's network takes both halls."

[[check.items.options]]
text = "a cloud region in Melbourne, in another state, about 700 km away"
correct = true
why = "Far enough that one flood, storm or power failure can't reach both, and still in Australia."

[[check.items]]
label = "Item 3"
question = """Larkspur's archive server, at head office, holds delivery records more than two years old. Staff search it a few times a month to settle disputes, and the business impact analysis says it can be down for up to three weeks. Its backups are copied to the Melbourne depot each night.

Which recovery site fits best?"""
hint = "three weeks is a long time. Which is the cheapest site that's still running in time?"

[[check.items.options]]
text = "a cold site: a spare room at Melbourne with power and network"
correct = true
why = "Three weeks leaves days to buy and set up a server, so the cheapest kind of site is enough."

[[check.items.options]]
text = "a warm site: a server waiting at Melbourne for last night's backup"
why = "It meets the three weeks, but Larkspur would pay all year for speed it doesn't need."

[[check.items.options]]
text = "a hot site: a second archive server at Melbourne, kept in step"
why = "Running in minutes, for a system that can wait three weeks: the most expensive way to meet it."

[[check.items.options]]
text = "none: the nightly backups at Melbourne are recovery enough"
why = "A backup is data, not a place to run it: something must still give the server power, space and a network, and planning that is a cold site."
+++
# Recovery sites

## Concept

**Business continuity** keeps the business working through a disaster; **disaster recovery** (both Security basics) brings systems back at a **recovery site**: a building or another cloud region. Three kinds, by readiness:

- **Hot**: a running copy with current data. Back in minutes, at nearly the cost of the original.
- **Warm**: hardware and network ready; the data is restored from the latest copy. Back in a few hours.
- **Cold**: space, power and network only; equipment is brought in and set up. Days to weeks, and the cheapest.

The **RTO** picks the kind: the cheapest site that's running in time. The **RPO** is met by how often the data is copied there.

**Geographic dispersion**: the site is far enough away that one flood, bushfire or blackout can't reach both. **Environmental** risks (a flood plain, unreliable power) count against a site, and local laws still reach the data.

## Example

A dental practice's appointment system may be down for at most 15 minutes. The practice pays for a second copy running in a data centre 600 km away, updated as each appointment is made. A warm site would take hours to start.

Running now, with current data: that's a **hot site**, and the price matches.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Matching a site's kind to the RTO, and the copies to the RPO |
| 2 | Geographic dispersion, inside the rules where the data may be |
| 3 | The cheapest site that meets a long RTO |

Item 1: a warm site with hourly copies is the only right pick: warm is running in hours, inside the 12, and hourly copies keep the loss under an hour. A hot site is the tempting trap (it meets both, at the highest price: the hour is an RPO, met by copying more often, not by a dearer site); a cold site misses the 12 hours; nightly copies miss the RPO. Item 2: the Melbourne region is the only right pick: far enough that one disaster can't reach both, and in Australia. The overseas region breaks Hollin's rule; a Sydney data centre 5 km away and another hall of the same building can be hit by the same storm, flood or fire. Item 3: a cold site is the only right pick: three weeks leaves time to equip it, so the cheapest kind is enough. Warm and hot meet the time at a price the archive doesn't need; backups alone leave nowhere to restore them.
