+++
key = "power"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The Brisbane depot loses mains power a few times each storm season, for up to eight hours. The cold rooms can go a minute or two without their compressors, but not hours. The generator Sam is pricing takes about 40 seconds to start and take the load.

When the cold-room controllers lose power, they take five minutes to restart, and until then their compressor and door alarms don't reach the duty phone.

Which plan fits?"""
hint = "the rooms can wait 40 seconds for the generator. Can everything else?"

[[check.items.options]]
text = "a generator, plus a UPS for the controllers and their network link"
correct = true
why = "The generator runs the compressors for hours; the UPS covers the 40 seconds, so the controllers never restart and the alarms keep reaching the duty phone."

[[check.items.options]]
text = "a generator alone: the rooms easily hold their cold for 40 seconds"
why = "The rooms would stay cold, but after every cut the controllers would restart and the alarms would be silent for five minutes."

[[check.items.options]]
text = "a UPS for the compressors and controllers, sized for eight hours"
why = "Batteries to run compressors for eight hours would be huge and costly: a UPS is for minutes."

[[check.items.options]]
text = "redundant power supplies in the controllers, each on its own circuit"
why = "In a blackout both circuits lose power."

[[check.items]]
label = "Item 2"
question = """Sam's plan for the new server rack at the Melbourne depot: each server has two power supplies, and both plug into the rack's one UPS, on the room's one circuit. A generator backs up the building.

Which single failure would still take every server down?"""
hint = "follow both cables from one server back towards the wall. Where do they meet?"

[[check.items.options]]
text = "one of the two power supplies failing in every server"
why = "Each server still has its other supply."

[[check.items.options]]
text = "a blackout lasting longer than the UPS's batteries"
why = "The generator starts long before the batteries run out."

[[check.items.options]]
text = "the rack's one UPS failing, or a fault on its circuit"
correct = true
why = "Both supplies in every server hang from the same UPS and circuit, so one fault there cuts them all. Feed each supply from its own source."

[[check.items.options]]
text = "a brief dip in the mains while the generator is still off"
why = "The UPS covers a dip at once; that's what its batteries are for."

[[check.items]]
label = "Item 3"
question = """At the Geelong depot, a summer storm sent a spike down the power lines. It killed three scanner chargers plugged straight into the wall. The office PCs, on a UPS, were fine, and the power never went off.

What should protect the chargers?"""
hint = "did the power go off, or was there too much of it?"

[[check.items.options]]
text = "a generator, so the depot can't lose power in a storm"
why = "The power never went off: a generator answers a problem the depot didn't have."

[[check.items.options]]
text = "surge protectors between each charger and its wall socket"
correct = true
why = "The damage was a spike, not lost power. A surge protector clips spikes, at a fraction of a UPS's price."

[[check.items.options]]
text = "a UPS big enough to run every charger through a long blackout"
why = "It would stop spikes too, but sizing it for blackouts pays for a problem the depot didn't have."

[[check.items.options]]
text = "chargers with redundant power supplies on two circuits"
why = "Both circuits carry the same spike."
+++
# Power

## Concept

Four tools, each for a different power problem:

- **UPS** (uninterruptible power supply): batteries that take over instantly. Minutes, not hours: enough to ride out a dip, shut down cleanly or carry the load until a generator is running.
- **Generator**: runs on fuel for hours or days, but takes seconds to a minute or two to start and take the load. Pair it with a UPS so nothing drops in that gap, and test it and keep its fuel topped up.
- **Redundant power supply** (RPS): two power supplies in one device, so it survives one failing. Fed from the same source, both die together.
- **Surge protector**: clips the brief spikes that lightning and faults send down the line. It does nothing in a blackout.

Size each for what it carries: a compressor draws far more than a server.

## Example

A bakery's till and router sit on a UPS that runs them for ten minutes. Blackouts there are rare and short, and the bakery can't sell anything without its ovens anyway. If one lasts past five minutes, the till saves the day's sales and shuts down cleanly.

A **UPS alone** is enough here: it rides out the short cuts and protects the data in the long ones.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Power for cold rooms through a long outage, with nothing dropping |
| 2 | Redundant power supplies fed from one source |
| 3 | A spike rather than an outage |

Item 1: a generator plus a UPS for the controllers and their network link is the only right pick: the generator runs the compressors for hours, and the UPS covers its 40-second start so the alarms never go silent. A generator alone is the tempting trap (the rooms hold their cold, but the controllers restart and the alarms are silent for five minutes); a UPS for eight hours of compressors is far too big; redundant supplies both lose power in a blackout. Item 2: the rack's UPS or its circuit is the only right pick: both supplies in every server meet there. One supply failing leaves the other; the generator outlasts the batteries; the UPS covers a dip. Item 3: surge protectors are the only right pick: the problem was a spike, and the power never went off. A UPS sized for blackouts would work but pays for the wrong problem; a generator and redundant supplies don't stop spikes.
