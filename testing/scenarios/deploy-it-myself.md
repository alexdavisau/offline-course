> **Draft** for Alex's approval: briefs and debrief questions.

# Deploy it myself

## Purpose

Tests "easily deployed anywhere": whether someone can get the platform running on their own machine or server from the README alone. Runs whenever a release changes deployment, and at least once a month.

## Roles and mode

| Role | Mode |
| ---- | ---- |
| One person | Solo |

## Brief per role

**Deployer.** Get Trainersaurus running on your own computer or server, using only the README. Don't ask anyone for help; tell us afterwards where you would have.

While the repo is private, this needs read access to it, which Alex grants.

## Reveal

Read [the dream](../DREAM.md) after the first-impressions question.

## Debrief questions

1. What was your first impression? (Asked straight away, before the reveal.)
2. Where did you get stuck, or have to guess?
3. Having read the dream, do you see it here? What's missing?
4. At what point would you have asked for help, or given up?

Please also say what you deployed on (operating system, and computer or server).

## Touches

`README.md` quickstart. Rust build and `trainer local`. Prerequisites (`python3`, `nvim`). `trainer serve`, `deploy/` and `deploy/render-compose.sh`. Dockerfile and the Python sandbox runtime. `/healthz`. Upgrades with existing data.
