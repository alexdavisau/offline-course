# offline-course

A browser-first training framework. Self-contained modules slot in, and one Rust binary (`trainer`) serves them. Lessons are checked automatically: answers, files, SQL, commands, and multi-step criteria. Each lesson gets an embedded editor, terminal or Neovim. Phase 1 is the local app. The server role, sync and login come later.

Bundled modules: `python` (15 lessons) and `vim` (12 lessons). Screens: the library, a module page, the lesson (instructions beside an editor, terminal or Neovim; tabs on a phone), **My progress**, and **Theme** (the configurator). See [Themes](#themes).

Every lesson follows the lesson standard in design §3.7 ("Lesson standard"): a `## Concept` section that assumes no knowledge beyond earlier lessons, a worked `## Example`, a `## Try it` task, an optional `## Hint`, and a `## Check` that says in plain words what is checked. The loader rejects a lesson that is missing a required heading. Ideas that aren't specific to the tool get their own short concept lesson first, checked by predicting a result.

Editor lessons can declare a Run command in their front matter (`[run] cmd = ["python3", "main.py"]`, optional `timeout_secs`). The lesson then shows a **Run** button that saves the file, runs the command in the learner's working copy and shows its output. Run is practice: it records no progress.

Learners never see the `## Check` section; it is for authors and reviewers. `## Hint` sits behind a **Hint** button. After a failed Check, a **Show answer** button asks for confirmation and then shows the solution read-only, without touching the learner's work. Revealing is recorded as a `revealed` progress event.

## Quickstart

Needs Rust (stable). The bundled modules need `python3` and `nvim` on `PATH`.

```sh
cargo run -- local --open
```

This serves `./modules` at <http://127.0.0.1:4747> and opens the browser. Progress, working copies, `config.toml` and your own themes are stored in `~/.offline-course`. Flags: `--port`, `--modules <dir>`, `--data-dir <dir>`, `--watch` (reload modules from disk when they change, so edits and new lessons appear on a browser refresh without a restart; progress is kept).

Check that a module is well-formed. Every starter must fail its check and every solution must pass:

```sh
cargo run -- validate modules/python modules/vim
```

Author preview: add `?preview=1` to a lesson route, e.g. `#/l/python/hello?preview=1`. This shows a button that runs the lesson's check against its stored solution.

## Themes

The look is a theme: colours, fonts, corner radius, an optional logo, and whether the game layer (XP, levels, streaks) shows. Built-ins: Arcade (default, dark), Playground and Studio (light). Change them at `#/settings/theme` (the **Theme** link in the header).

### Where files live

| What | Where |
| ---- | ----- |
| Built-in themes | `themes/<name>/theme.toml`, compiled into the binary. Read-only. |
| Your themes | `<data-dir>/themes/<name>/theme.toml` (default data dir `~/.offline-course`) |
| Logo | `<data-dir>/themes/<name>/logo.png` or `logo.webp` (the format is checked from the file, not the name; max 512 KB) |
| Fonts | `<data-dir>/themes/<name>/fonts/<file>.woff2` (max 6 per theme, 1 MB each, file names `[A-Za-z0-9_-]` only) |
| Active theme | `theme = "<name>"` in `<data-dir>/config.toml`. Missing or broken falls back to Arcade. |

The folder name is the theme's name: `a-z`, `0-9` and `-`, 1 to 40 characters. `active` and `import` are reserved, and a user theme cannot reuse a built-in name. A theme that fails validation shows as Broken in the picker and is never applied. Everything is served from the app itself (nothing loads from the network).

### theme.toml reference

`theme.toml` is at most 64 KB. Unknown keys are errors. Most error messages name the line.

| Key | Values | Default |
| --- | ------ | ------- |
| `name` | Display name, 1 to 60 characters. Required. | none |
| `mode` | `"dark"`, `"light"` or `"both"` (light by default, dark when the OS prefers it). Required. | none |
| `radius` | Integer 0 to 32 (px) | `12` |
| `game` | `true` or `false` | `false` |

| Table | Keys |
| ----- | ---- |
| `[colours]` (required) | All of: `ground`, `surface`, `raised`, `line`, `text`, `muted`, `accent`, `on_accent`, `xp`, `pass`, `fail` |
| `[colours_dark]` | Same keys. Required when `mode = "both"`, an error otherwise. |
| `[code]` | Optional: `keyword`, `string`, `number`, `comment`, `def`, `builtin`, `operator`. Missing ones take defaults for the mode. |
| `[code_dark]` | Same keys. Only with `mode = "both"`; missing ones take the dark defaults. |
| `[fonts]` (required) | `display`, `body`, `mono`. Each is `"system"`, a built-in family, or `"fonts/<file>.woff2"` from the theme's folder. |

Every colour is `#rrggbb` (no short form, no alpha). Built-in font families: Sora, IBM Plex Sans, JetBrains Mono, Newsreader, Public Sans, Fredoka, Nunito Sans.

Arcade's file:

```toml
name = "Arcade"
mode = "dark"
radius = 14
game = true

[colours]
ground = "#10131C"
surface = "#171B27"
raised = "#1F2433"
line = "#262B3B"
text = "#E8EAF2"
muted = "#9AA1B5"
accent = "#F2B544"
on_accent = "#10131C"
xp = "#9C8CFF"
pass = "#3DD6B5"
fail = "#FF7A59"

[code]
keyword = "#9C8CFF"
string = "#A8E6A1"
number = "#FF9E64"
comment = "#8A92AD"
def = "#7DCFFF"
builtin = "#7DCFFF"
operator = "#9C8CFF"

[fonts]
display = "Sora"
body = "IBM Plex Sans"
mono = "JetBrains Mono"
```

`game = false` hides the streak and XP chips, "+XP" on a pass and in recent activity, project XP, and the level and streak cards on the progress page. Lessons, checks and progress recording are unchanged.

### The configurator

At `#/settings/theme`:

- Pick a theme and **Use this theme** to make it active. The page restyles at once.
- Built-ins are read-only. **Duplicate to edit** copies one (TOML, logo and fonts) to a new folder name you choose (default `<name>-copy`); its display name becomes "<old> copy".
- For your own themes: colour pickers and hex fields, mode, fonts (built-in families or an uploaded WOFF2), corner radius, the game switch and a logo upload, with a live preview. **Save** writes `theme.toml`; invalid values are reported (most with the line) and nothing is written.
- Contrast warnings appear in the preview when a pair falls below WCAG AA 4.5:1: text on ground, text on surface, muted on surface, on_accent on accent, and each code colour on surface (dark set too in `both` mode). They warn and do not block saving. The built-ins are tested to pass.
- **Export** downloads `<name>.theme.json`, one file holding the TOML, logo and fonts (base64). **Import…** reads one; if the name is taken or reserved it asks for another. An import is all or nothing.

### Not yet

- `extra.css` (full restyling beyond the tokens above) is future work and is not supported.
- In the server role these routes are admin-only (`ADMIN_ROUTES`, `src/web/roles.rs`); the local app has a single user on 127.0.0.1 and no gate.

## Server role

`trainer serve` runs the shared server: accounts, invites and learner pages, and the device sync API (`/api/sync/*`).

**Learner code runs in a sandbox.** Python and SQL (the `python` and `sql_rows` checks, `sqlcheck` goals and **Run**) execute inside a wasmtime WebAssembly sandbox in the server process: CPython 3.15 and SQLite 3.54 built for WASI, no network, no host files. Only the read-only runtime and stdlib are visible, plus the lesson's inputs in memory and a private scratch tmpfs. Shells, Vim and Neovim lessons are never run on the server.

| Flag | Environment variable | Default | Meaning |
| - | - | - | - |
| `--sandbox-runtime` | | | Directory with `python.wasm` and the stdlib (`/app/python` in the image) |
| `--sandbox-scratch` | | | Parent of the per-slot tmpfs mounts (`/sandbox`) |
| `--sandbox-slots` | `TRAINER_SANDBOX_SLOTS` | 4 (the deployed compose uses 8) | Concurrent runs, 1–64; each needs its own tmpfs `/sandbox/<i>` |
| `--sandbox-slot-memory-mb` | `TRAINER_SANDBOX_SLOT_MEMORY_MB` | 256 | Memory per run |
| `--sandbox-slot-scratch-mb` | `TRAINER_SANDBOX_SLOT_SCRATCH_MB` | 24 | Scratch tmpfs per slot |

- **Limits:** Run times out at the lesson's setting (5 s default, 15 s cap on the server); all goals of one check share a 20 s budget; output and scratch writes are capped.
- **Start-up:** `serve` refuses to start if the runtime is missing or not the expected one, or if the tmpfs mounts don't match the slot count. `deploy/render-compose.sh` writes a matching compose (see `deploy/README.md`).
- **`/healthz`:** includes a `sandbox` field. A self-test runs every 5 minutes; `/healthz` returns 503 ("sandbox: self-test failed" or "sandbox: self-test stale") when it fails or is older than 11 minutes.
- **Run log:** one line per run, `… ms N wait W outcome O`, never any learner content.

**Sync from the local app.** Each local profile (one learner, chosen in **Profiles**) can be paired with one server account: make a pairing key on the server's account page, then enter the server address and the key under **Sync** in the local app. A paired profile syncs at start, every minute, two seconds after a change, and on **Sync now**. Its progress events, working files and preferences go both ways. When both devices change a file, the later edit keeps the name and the other is kept as `<name>.conflict`, which the lesson offers to use or dismiss. Unpairing keeps everything on the computer.

**Downloaded modules ask before their code runs.** A module downloaded from a server can run commands on your computer: its command and SQL checks, **Run**, the author preview, and a Neovim lesson that loads its own config (`nvim_config = "lesson"`), which runs as soon as the pane opens. The first time one of those would run, the app asks "Trust "<title>" v<version> from <server>?". The answer is kept per module version and server in `progress.db`, so a new version, or the same version from another server, asks again. Modules from `--modules` and answer-only lessons never ask. SQL checks can't attach other database files either way.

`trainer sync-audit --data-dir D --learner ID` prints a learner's event count and a digest of their event ids, so two stores can be compared after sync.

**Known limit (2a):** sync is plain `http://` only, so the Mac pairs with the LAN address (`http://192.168.1.22:8747`) and syncs on the LAN. Off the LAN it shows as offline and catches up later. An `https://` address is refused ("HTTPS sync arrives with TLS on the server"): sync through `https://trainer.herpaderpa.cc` needs a TLS client crate, which is a new approval.

## Event mode

Event mode (Plan 2d) runs a case module as a timed, scored team game in a room, with a facilitator walking around on a phone or tablet. It exists only in the server role: the event and facilitator routes are not mounted in the local app (404).

**The facilitator role.** An admin gives an account the `facilitator` role in **Admin users**. A facilitator sees **Events** (`#/facilitator`): the event list, each event's console, its table cards and its leaderboard. Facilitators never message teams through the system: there are no pushed hints, nudges or free text.

**Creating an event.** **New event** picks a case module and a number of tables (1–30, named "Table 1…n" and renamable). The settings default from the module:
- **Play chapters**, played for points: the module's first chapter whose lessons all run on this server. On Pinky (sandbox on) that is `01-the-case`; without a sandbox it is `02-without-sql`. The play scope also includes the lessons those chapters `builds_on`, so a no-SQL event still opens on the case brief.
- **Gated chapters**: the module's last chapter (the debrief), locked until the reveal.
- **The accusation**: the play chapter's `project = true` lesson.

Event creation refuses a chapter with a lesson that can't run here, and names it.

**Team modes.** People keep their own accounts; each table plays as one shared learner identity (`team:<team id>`), so a table shares its drafts, passes and hint unlocks, and every step records who did it. A member's own practice in the module is untouched and comes back when the event closes. The mode is set per event, changeable in `draft` and `lobby`:
- **Assigned** (the default): the facilitator seats each person.
- **Self-select**: people pick their table when they open the event, and can switch until it starts running.

The facilitator can seat, move or remove anyone until the reveal. A move takes no progress with it: progress belongs to the table.

**Adding people.** Add existing accounts to the roster by search or by pasting usernames, one per line. Unknown names, and people already in another live event (a person can be in at most one), are listed and the rest are added. There are no event invite links or join codes; new people get an account through **Admin users → invite**, as before.

**QR table cards.** **Cards** (`#/facilitator/e/<id>/cards`) prints one card per table, with a QR code for `<origin>/#/event/<id>/t/<team id>`, plus the event's join link `<origin>/#/event/<id>`. The QR codes are drawn in the browser (the vendored `qrcode-generator`, `web/vendor/VERSIONS.txt`). The origin is the server's first `https` public origin, so cards printed on the LAN still open through the tunnel. The links are plain URLs, not secrets: the server checks membership on every request, and a team id on a card grants nothing on its own.

**Lifecycle.** `draft → lobby → running ⇄ paused → revealed → closed`. **Abort** closes an event before the reveal; nothing reopens.
- `lobby`: members see a waiting card.
- `paused`: viewing only; every lesson action answers 423 "Paused by the facilitator".
- `revealed`: the gated chapters open, play stops, and members see the leaderboard.
- `closed`: the final board is kept, and members are back on their own progress.

**Auto-close.** A forgotten event closes itself, counted from its last change (any transition: open, Start, Pause, Resume or Reveal). A live event that isn't paused closes 24 hours after its last change; a paused one waits 7 days, so an event paused overnight is still there to resume in the morning. Before the reveal that is an abort, after it an ordinary close. The events list shows each live event's "Live since" time and when it will close by itself.

**Hints.** A lesson's `## Hint` unlocks for a table after the table has made N wrong answers on that lesson (`hint_unlock_after`, per event, default 2, range 0–10). Blank answers don't count. Hints are free. The hint is never in the lesson JSON: `POST …/hint` answers 423 until it unlocks. An `answer` box's `hint` text, which ends a wrong answer's message in practice, is held back until then too.

**Scoring.** Scores are derived every time from the progress events the server itself recorded under each table's identity, plus the facilitator's log. Nothing is stored as a total. Wrong answers cost nothing. The defaults, all settings:

| What | Points |
| - | - |
| Each clue | 100, plus 50 / 30 / 20 bonuses for the first, second and third tables |
| The accusation | 300, plus 300 / 200 / 100 bonuses |
| Each optional (stretch) goal | 50 |
| The debrief, after the reveal | 150 |

**Bonus mode** decides who gets the bonuses: `first` (the default) by the order the tables solved it; `fastest` by each table's split, the time since that table's previous solve (or the start). The accusation shows a count only ("4 of 6 right"), Show answer is off for members, and members see the leaderboard only from the reveal. The facilitator always sees it.

**Prizes.** The facilitator can give a table a prize: points (up to 1,000 either way) and a label (up to 60 characters), for example for the best explanation. A prize can be cancelled. Awards are leaderboard lines, not messages, and members see them from the reveal.

**The live board.** The console polls every 3 seconds and members' screens every 5, by polling rather than WebSocket. Polling stops while the tab is hidden. An unchanged board costs one small request.

**Known limits.**
- **A module's files and solutions aren't secret** (P16). Case modules ship with the local app and in the sync bundle any paired device can download (`solutions/` included), `/module-assets/*` is public, and practice mode has Show answer. Event scoring is fair against tampering with the server, not against a player who opens the module's files. The room is the mitigation: the facilitator sees every table.
- **Events refuse lessons that run learner Python** (P4). A play-scope or gated lesson with an editable `.py` file can't be in an event, at creation or at request time, because most Python checks load the learner's code into the check's own interpreter, where it could fake a pass. This is permanent (Alex, 2026-10-20). Case lessons are answers and SQL, so cases are unaffected.
- **Don't redeploy a changed module while an event is running** (`running` to `revealed`). An event records its module's version. Before Start it follows the course as loaded; once started, a different loaded version stops its lessons (409 "This event's course changed on the server") and the console says so.
- **Two phones at one table editing one draft** follow the sync conflict rule: the later save keeps the name and the other becomes `<name>.conflict`. The cards say "One person types the accusation".

**Rolling back to the 2c image.** The previous image is `trainer-local:2026-10-20-76fce01` (Plan 2c, 8 slots). Its compose is in `infra-stacks` at `1216025` (`deploy/compose.prev.yml` is now the 2d stack, the one-step rollback; `deploy/README.md`, "Rollback"), put with the same `PUT` to stack 39. The 2d schema is additive (the `em_*` tables, their indexes and triggers only), so a rollback needs no data step: the 2c binary ignores them. **But** the 2c image doesn't refuse `team:` learner ids in pairing, sync or links, and team ids are printed on the table cards. After a rollback, don't hand out cards and don't pair devices until 2d is back.

### Test events

Plan 2d.1. A test event runs under an event's exact rules (play and gated chapters, hints, bonus mode, pause, reveal, auto-close, team identity) to rehearse a module without publishing results.

- **The switch.** Tick **Test event** on create; it can change only in `draft` and `lobby`. A TEST badge shows on the console, the list, the cards (printed too) and members' screens. Facilitator-role accounts may join a test event as players; a test event with one on its roster can't be switched to real (409 naming them).
- **Hidden results.** Members, facilitators who play included, never see a score, rank or leaderboard, even after the reveal: status carries `leaderboard_visible: false`, and `/api/event/leaderboard` answers 403 "Results are hidden for a test event". Facilitators still see the board and the final board in every state. The events list keeps `test: true`, so reports and certificates must leave those events out.
- **Delete.** **Delete test event** (console More menu; `DELETE /api/facilitator/events/{id}`) works on a test event in `draft` or `closed` only, and a real event is never deletable. It removes the tables, roster, final board and the tables' progress, work files and change counters in one transaction, and writes an audit line. `em_log` is append-only, so its rows and the event row stay, marked in `em_deleted_events`; the event is then 404 everywhere and never listed.
- **Rollback caveat.** A 2d image doesn't know the flag or the deleted mark: after a rollback to it, a test event reads as a real one (members see results from the reveal) and deleted events reappear as closed events with no tables. Don't roll back while test events matter.

## Module layout

```
modules/<id>/
  module.toml                 id, version, title, kind, summary, requires, glyph, accent
  NN-chapter/_chapter.md
  NN-chapter/NN-lesson/lesson.md   +++ TOML front matter +++ then markdown
  solutions/NN-chapter/NN-lesson/  files overlaid on the starter (answer.txt for answer lessons)
  _lib/                       shared helpers (dirs starting _ or . are not chapters)
```

**Writing a module:** [docs/AUTHORING.md](docs/AUTHORING.md) is the format reference for people and AI: every `module.toml` and front-matter key, the check types, the lesson standard, annotated examples and a pre-hand-over checklist.

The design behind it is in the design doc in the Nexus, `12_Personal_Projects/Offline_Course/Framework_Design.md`. The build plan is `Plan_1a_Local_Core.md`, in the same folder. `docs/SPEC.md` is the earlier v2 spec and has been superseded.

## Development

```sh
cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

## Community

Questions, ideas and bug reports are welcome on Discord: [chat about Trainersaurus](https://discord.com/channels/1562238953594298560/1562292563606765568).
