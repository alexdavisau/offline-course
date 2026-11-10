+++
key = "threat-intelligence-sources"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """Rosa reads that a criminal forum is selling logins stolen from freight companies. She wants to know whether any Larkspur staff logins are among them, and to hear early if more turn up.

Which source of threat intelligence fits best?"""
hint = "where are stolen logins traded, and which source watches there for your own name?"

[[check.items.options]]
text = "an open-source feed of attacker addresses and domains"
why = "A feed of indicators lists the attackers' infrastructure to block. It can't say whether Larkspur's own logins are on sale."

[[check.items.options]]
text = "the freight industry sharing group's weekly alerts"
why = "The sharing group warns members about threats to the sector. It doesn't search the forums for each member's own logins."

[[check.items.options]]
text = "a dark web monitoring service"
correct = true
why = "Stolen logins are traded on criminal forums and markets. Dark web monitoring watches those places for Larkspur's domain and alerts when its data turns up."

[[check.items.options]]
text = "OSINT: searching public sites and social media"
why = "OSINT covers what anyone can see in public. Criminal forums sit out of public view, which is why dark web monitoring is a source of its own."
+++
# Sources of threat intelligence

## Concept

Security basics used advisories and indicators. Security+ sorts the sources:

- **threat feeds**: streams of indicators, **commercial** (paid), **open source** (free and public), **government** (such as ACSC or CISA), or from **sharing groups** such as an industry **ISAC** (information sharing and analysis centre);
- **OSINT** (open-source intelligence): anything public, such as news, websites, social media and job ads;
- **dark web monitoring**: watching criminal forums and markets, often through a service, for your own stolen data.

Rate each threat by **likelihood** (how probable for you) and **impact** (how bad if it happens).

The exam objectives print only "life cycle" here. Our reading is the usual intelligence life cycle: **direction** (what do we need to know?), **collection**, **processing**, **analysis**, **dissemination** (to whoever needs it) and **feedback** (was it useful?), then round again.

## Example

A council blocks every address in a government feed at its firewall. A month later its IT officer tells the feed's team which entries were false alarms.

Telling the source what worked is **feedback**, the step that improves the next round.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Dark web monitoring is the only right pick: it watches the criminal forums where stolen logins are traded, for Larkspur's own data. The open-source feed is the tempting trap (it lists attackers' addresses and domains, not whose logins are for sale). The sharing group warns its members about threats to the sector, but it doesn't search the forums for each member's logins. OSINT covers public sources, and these forums aren't public.
