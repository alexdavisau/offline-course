+++
key = "supply-chain-and-endpoint-vectors"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Brightline IT looks after Larkspur's laptops with a remote-management tool that its staff use from Brightline's office. Attackers phish a Brightline technician, take over his Brightline account, and use the tool to push ransomware to 40 Larkspur laptops.

The tool's maker wasn't breached, and nobody touched Larkspur's own firewall or sign-ins. Which vector is it?"""
hint = "whose account did the attackers take over, and what does that company do for Larkspur?"

[[check.items.options]]
text = "a SaaS provider: the tool runs as a cloud service"
why = "The tool's maker wasn't breached. The attackers came in through Brightline, the company that runs Larkspur's IT with it."

[[check.items.options]]
text = "living off the land: the attackers used a legitimate tool"
why = "Living off the land uses tools built into the system itself. This is a support company's tool, used with that company's stolen access."

[[check.items.options]]
text = "supply chain, through a managed service provider"
correct = true
why = "Brightline runs Larkspur's IT with standing access. The attackers broke into Brightline and used that trusted access to reach Larkspur."

[[check.items.options]]
text = "a malicious update from the laptops' maker"
+++
# Supply chain and endpoint vectors

## Concept

**Supply chain** vectors come through someone you trust:

- **managed service providers** (MSPs), who run your IT with standing access to it;
- **third-party providers**: **vendors** and **suppliers** of hardware, software and updates;
- **SaaS** providers, whose cloud services hold your data;
- **logistics** partners, who handle your goods and devices.

Break into one supplier, and you may reach all its customers at once.

**Endpoint** vectors are the devices themselves: **workstations**, **servers**, **mobiles**, **tablets**, and **trusted devices** that other systems let in without question. **Built-in tools** and **living-off-the-land tools** (from **Advanced persistent threats**) are the device's own programs, turned against it.

**External media**: a **malicious USB** device can carry malware, or pretend to be a keyboard and type commands.

Ask whose access the attacker used.

## Example

A school's timetables run on a SaaS provider's service. The provider is breached, and attackers download timetables and student names for every school it serves.

The school's own systems were never touched: the route in was the **SaaS provider**.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Supply chain through a managed service provider is the only right pick: the attackers used Brightline's trusted access. The SaaS provider is the tempting trap (the tool's maker wasn't breached; Brightline was). Living off the land is the other trap: it means tools built into the system, not a supplier's tool used with stolen access. No update was involved.
