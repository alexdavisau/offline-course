# Roadmap

Where Trainersaurus is heading. Plans change, so treat this as direction, not a promise. Ideas and votes are welcome in GitHub Discussions or as a GitHub issue (see [CONTRIBUTING.md](CONTRIBUTING.md)).

## A principle that doesn't change: not a compliance tool

Trainersaurus is for people who want to learn. Nothing tracks or enforces whether someone watched a video or read a lesson, and nothing ever will. Progress counts what you did (a check passed), not how long a page was open. If people want to learn, they will use the content; if they don't, no tracking would change that.

## Next

### Course checker, stage 1

One command that reports, for a whole course, everything that can be checked mechanically today: the structure, a solution for every lesson that passes its own check, and the course tester's clean and messy runs. Authors can also list "should fail" answers for a lesson, and the checker confirms each one is refused. No AI involved.

### Video in lessons

Let authors put videos in lessons, both embedded from streaming sites and hosted on the server itself. Watching is never tracked or required (see the principle above). The phone app shows a "watch on your computer" note instead.

### An AI pack for planning courses

A downloadable pack you load into the AI tool of your choice. It has a built-in prompt, takes your own context (your audience, topic and source material), and drafts or reviews a course or lesson plan against [AUTHORING.md](docs/AUTHORING.md). It flags gaps such as missing prerequisites, checks that can't be marked and sources that can't be traced, so a first version of a course arrives faster. Later stages use it to suggest other right and wrong answers for each lesson, run them through the real checks, and review the content for correctness. Its output is a report for the author: nothing is changed automatically.

## Later

### Native phone and tablet apps

App Store and Play Store apps, built in phases from the current installable web app: first what the web app does today, then the full lesson set on the device (Python and SQL offline, adventures, and terminal lessons if a phone or tablet can manage them). They will reuse the existing sign-in, offline download and sync.

## Ideas, not scheduled

- **Completions that travel between servers:** finish a course on one server and have it count on another, with no central server, for example as a signed completion record.
- **More courses:** Git, Rust and Lua are on the list.
- **A simpler server sandbox:** run the sandbox's scratch space in memory, so a server needs no per-slot mounts and capacity becomes one setting.
