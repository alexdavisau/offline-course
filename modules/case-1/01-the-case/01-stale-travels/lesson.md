+++
key = "stale-travels"
work_area = "answer"

[check]
type = "answer"
expected = "36"
match = "number"
hint = "the rebuild only copies what it was given. Follow the chain back to the load."
+++
# Stale travels downstream

## The case

Ironbark Parcels is a Sydney parcel carrier with four depots: Botany, Eastern Creek, Moorebank and Silverwater. On Thursday 22 October 2026, at a quarter to three in the afternoon, this email arrived.

![Email from the Chief Operating Officer on Thursday afternoon: customers report late parcels and depots have been on paper since Tuesday, but the dashboard says 99% on time.](assets/brief-email.png)

> **From:** Chief Operating Officer · **To:** Investigation team · Thu 22 Oct 2026, 14:45
>
> **Subject:** Late parcels, but the dashboard says 99%?
>
> Two of our largest customers rang me this morning about late parcels, and depot managers tell me they've been on paper manifests since Tuesday. The ops dashboard has said 99% on time all week. I present weekly performance to the executive at 9 tomorrow. What's the real number, and why didn't anything tell us?

Here is the dashboard on the operations room's big screen, as it looks right now.

![The operations dashboard: a green tile says on-time deliveries today are 99%, and deliveries today are 1,190. No date or time is shown.](assets/ops-dashboard.png)

Tap an image to enlarge it; the details are also written out below each one. The green tile reads **On-time deliveries today: 99%**, next to **Deliveries today: 1,190**. There is no date or time anywhere on the screen.

On Tuesday morning, the Moorebank depot manager posted this in the operations chat.

![Chat message from the Moorebank depot manager at 7:40 on Tuesday: scanners are down, drivers are on paper manifests, and the depot is hours behind.](assets/depot-message.png)

> **Depot manager, Moorebank** · Tue 20 Oct, 07:40: "Scanners down since early this morning. Drivers are on paper manifests and we're running hours behind."

And 25 minutes before the COO's email, the company that runs the depots' scanner system sent this.

![Email from the depot systems vendor: the API is still down; attached are daily totals up to 2 pm today, taken from the depot system.](assets/vendor-export.png)

> **From:** Depot systems vendor · Thu 22 Oct 2026, 14:20 · **Subject:** Depot API outage: daily totals attached
>
> "API still down; attached are daily totals to 14:00 today from the depot system itself." Attachment: `depot_daily.csv`.

That export is the ground truth: the depot system's own count of deliveries, and how many were on time, per depot per day. It's in the case database as the table `depot_daily`.

The case database holds a sample from the deliveries table, kept small so you can check every number yourself.

Your team's job: find the real on-time number, and why nothing warned anyone. Every clue is a question you answer with the data.

## Concept

**Lineage** is the chain that shows where a number comes from. Each link says "this feeds that". **Upstream** is towards the source; **downstream** is towards the report.

Each link is a job or a table, and each job runs on its own schedule. A job downstream can run as often as it likes, but it can't make the data any newer than what it was given. It only copies, sums or reshapes what's already upstream.

So a number on a screen is only as current as the **oldest successful link** upstream of it. To find how old the newest data on a tile really is, follow the chain upstream and find the last time each link succeeded. The rebuild that ran a minute ago doesn't count if the load before it last worked yesterday.

## Example

A café's menu board:

```
menu_board ← daily_specials ← supplier_feed
```

- `daily_specials` was rebuilt at **08:00 today**.
- `supplier_feed`, which `daily_specials` is built from, last loaded successfully **yesterday at 06:00**.

At 10:00 today, how old is the newest data on the board? The rebuild at 08:00 only copied what the feed had, and the feed's newest data is from yesterday at 06:00. From yesterday 06:00 to today 10:00 is **28 hours**.

## Try it

Predict the result. It's **Wednesday, 10:00**.

- A tile reads a summary that was rebuilt at **09:00 today**.
- The summary is built from a table whose load last succeeded on **Monday at 22:00**.

How many hours old is the newest data the tile can show?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

Next, choose a way to work the clues: **with SQL** (the rest of this chapter) or **without SQL** (the next chapter). If you're in a session, your facilitator will tell you which; on your own, choose either. Both lead to the same accusation, then to the reveal in the last chapter. You only need one route, so the module's progress shows 8 of 14 when you've finished the case.

## Check

The answer must be the number 36: from Monday 22:00 to Wednesday 10:00 (`36 hours` passes too). Likely mistakes: 1 (counting from the rebuild), 12 (Monday 22:00 to Tuesday 10:00), 24, 35.
