# offline-course

A browser-first training framework. Self-contained modules slot in, and one Rust binary (`trainer`) serves them in two roles. Lessons are checked automatically: answers, files, SQL, commands, and multi-step criteria.

- **The local app** (`trainer local`, [Quickstart](#quickstart)) is offline practice on your own computer: each lesson gets an embedded editor, terminal or Neovim. It can pair with a server to sync progress and download its courses over HTTPS, and a downloaded course asks before its code first runs.
- **The server** (`trainer serve`, [Server role](#server-role)) adds accounts, invites, login and roles (admin, facilitator, learner); learners' Python and SQL run in a WebAssembly sandbox. [Course management](#course-management) imports courses by upload or from GitHub, with [visibility](#visibility) rules, [groups and assignments](#groups-assignment-and-reminders) and a [daily update check](#the-daily-check-and-the-optional-kuma-push). [Event mode](#event-mode) runs team events, with a [test mode](#test-events) for rehearsals.

The local app serves the repo's `modules/` (eight modules: `case-0`, `case-1`, `foundations`, `neovim-config`, `python`, `shell`, `sql`, `vim`). A clean server ships with no courses: they are imported after install ([Server role](#server-role)). Screens: the library, a module page, the lesson (instructions beside an editor, terminal or Neovim; tabs on a phone), **My progress**, and **Theme** (the configurator). See [Themes](#themes).

Every lesson follows the lesson standard in design section 3.7 ("Lesson standard"): a `## Concept` section that assumes no knowledge beyond earlier lessons, a worked `## Example`, a `## Try it` task, an optional `## Hint`, and a `## Check` that says in plain words what is checked. The loader rejects a lesson that is missing a required heading. Ideas that aren't specific to the tool get their own short concept lesson first, checked by predicting a result.

Editor lessons can declare a Run command in their front matter (`[run] cmd = ["python3", "main.py"]`, optional `timeout_secs`). The lesson then shows a **Run** button that saves the file, runs the command in the learner's working copy and shows its output. Run is practice: it records no progress. On macOS and Linux, a Run or a `command` check runs in its own process group, which is ended when it finishes, so background jobs it left behind are ended quietly; on Windows they are not ([AUTHORING section 5.5](docs/AUTHORING.md#55-command-a-check-script)).

Learners never see the `## Check` section; it is for authors and reviewers. `## Hint` sits behind a **Hint** button. After a failed Check, a **Show answer** button asks for confirmation and then shows the solution read-only, without touching the learner's work. Revealing is recorded as a `revealed` progress event.

## Quickstart

Needs Rust (stable) to build from source. The local app runs on Windows, macOS and Linux (packages: `.tar.gz`, `.deb` and `.rpm` for x86_64 and aarch64, a universal `.dmg`, and `.msi` and `.zip` for Windows; see **Get the app**). What a learner needs depends on the course:

| Course | Needs |
| --- | --- |
| Python | Python 3.10 or later, for the lessons that run your own code. Python checks are marked by the app's built-in sandbox, so nothing needs installing to be marked |
| Vim, Neovim config | Neovim 0.10 or later. Their checks need no shell |
| Shell | A Unix shell: built in on macOS and Linux; on Windows, WSL with a Linux distribution |
| SQL, foundations, cases | Nothing |

Each course that needs a tool starts with a **Get set up** chapter that shows the steps for your operating system and checks the result, either by running the check on your computer or from output you paste. On a machine with no browser, run `trainer local` over SSH: it prints the `ssh -L` line to use from your own computer.

```sh
cargo run -- local --open
```

This serves the lessons at <http://127.0.0.1:4747> and opens the browser. It looks for them beside the app first (`modules` next to the program, then `../share/offline-course/modules`, then `../Resources/modules`), then `./modules` in the current folder, and stops with an error naming every path it tried if none exists. Progress, working copies, `config.toml` and your own themes are stored in `~/.offline-course`. Flags: `--port`, `--modules <dir>` (optional; used as given when set), `--data-dir <dir>`, `--watch` (reload modules from disk when they change, so edits and new lessons appear on a browser refresh without a restart; progress is kept). With no arguments at all, `trainer` runs `trainer local --open`, so double-clicking the program (the Windows zip's `trainer.exe`, or the Linux tarball's `trainer`) opens the app. When the app is already running on that port, a second `trainer local` says so, opens the browser on it (with `--open`, or with no arguments) and exits, so opening the app again just brings the page back. On macOS the `.app` starts `trainer` in the background and logs to `~/Library/Logs/Offline Course/trainer.log`. To stop the app, use **Quit app** at the top right of the page (or Ctrl+C where it runs in a terminal). It asks first, then sends `POST /api/local/quit`, a local-only route behind the same Host/Origin guard as every other change, so another site can't call it. The app answers, stops taking connections, gives requests in flight up to 3 seconds, and exits 0. Opening the app again starts it afresh.

Check that a module is well-formed. Every starter must fail its check and every solution must pass:

```sh
cargo run -- validate modules/python modules/vim
```

Author preview: add `?preview=1` to a lesson route, e.g. `#/l/python/hello?preview=1`. This shows a button that runs the lesson's check against its stored solution.

## Using the app on a machine without a browser

For a server you reach over SSH, run the app there and view it from your own machine. Progress syncs, so you can still read lessons anywhere.

1. On the remote machine, run `trainer local`. Over SSH it prints the tunnel command for you.
2. On your laptop, open the tunnel: `ssh -L 4747:127.0.0.1:4747 you@host`.
3. On your laptop, browse <http://127.0.0.1:4747>.

Use the same port on both sides (`--port` changes it). Lessons are marked on the machine running the app.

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

- Pick a theme and **Use this theme** to make it active (**Make default** on the server). The page restyles at once.
- Built-ins are read-only. **Duplicate to edit** copies one (TOML, logo and fonts) to a new folder name you choose (default `<name>-copy`); its display name becomes "<old> copy".
- For your own themes: colour pickers and hex fields, mode, fonts (built-in families or an uploaded WOFF2), corner radius, the game switch and a logo upload, with a live preview. **Save** writes `theme.toml`; invalid values are reported (most with the line) and nothing is written.
- Contrast warnings appear in the preview when a pair falls below WCAG AA 4.5:1: text on ground, text on surface, muted on surface, on_accent on accent, and each code colour on surface (dark set too in `both` mode). They warn and do not block saving. The built-ins are tested to pass.
- **Export** downloads `<name>.theme.json`, one file holding the TOML, logo and fonts (base64). **Import…** reads one; if the name is taken or reserved it asks for another. An import is all or nothing.

### On the server: the app name and each person's theme

The local app has one active theme. On the server (0.14.0):

- **App name.** An admin sets it at the top of `#/settings/theme` (1 to 40 characters, plain text). It is the header brand, the browser title, the sign-in page's header and the issuer on certificates, whichever theme anyone uses. The first start of 0.14.0 stores the name the header showed before (the active user theme's name, or "Training" under a built-in), so nothing changes visibly. It also records the theme that is the default at that moment as approved for everyone, so making another theme the default later keeps it available.
- **Approval and who may use a theme.** Each theme has an **Approved** switch and an **Available to** rule, the same one courses use: everyone, only the people and groups named, or everyone except them. Only admins create, edit and approve themes. Built-ins start approved for everyone; new, duplicated and imported themes start unapproved, and editing an approved theme keeps it approved. Admins and facilitators may use every approved theme. A group a theme's rule names can't be removed until the rule stops naming it.
- **The default.** **Make default** sets the site default (the old active theme). It is always approved and available to everyone, and can't be unapproved or restricted while it is the default, so everyone always has at least one theme. People who aren't signed in see it.
- **Choosing.** On the account page's Preferences, someone who may use two or more themes picks one (each with a small swatch); with one there is no picker. The choice is the `theme` preference, synced like the others. The server works out which theme a page gets from the choice and what the person may use, and refuses a save (403) or a synced push of a theme they may not use. A saved choice that stops being available (unapproved, removed, or they left a group) shows the default with a note, and comes back if access does. Their own "Show XP, levels and streaks" switch still applies on top.
- Themes someone may not use are absent for them: `/api/themes` leaves them out and their details and files answer 404. `/api/theme` answers the person's theme with `app_name`, `default`, `eligible` (the picker's list), `chosen` and `chosen_unavailable`.

### Not yet

- `extra.css` (full restyling beyond the tokens above) is future work and is not supported.
- In the server role these routes are admin-only (`ADMIN_ROUTES`, `src/web/roles.rs`); the local app has a single user on 127.0.0.1 and no gate.

## Server role

`trainer serve` runs the shared server: accounts, invites and learner pages, and the device sync API (`/api/sync/*`).

**A new server has no courses.** The image ships with none (Plan 2e.1): courses are added after install, by upload or from a GitHub source ([Course management](#course-management)), and `trainer pack` makes a package of module folders, such as the repo's `modules/`. `serve` starts cleanly with an empty library. `--modules <dir>` still loads a folder of modules read-only, for development and tests; nothing in `deploy/` passes it. The local app (`trainer local`) takes `--modules` as an option: without it, it looks beside the app first, then in `./modules`, and errors naming the paths tried if none is found.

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

**Sync from the local app.** Each local profile (one learner, chosen in **Profiles**) can be paired with one server account: make a pairing key on the server's account page, then enter the server's `https://` address it shows (`https://trainer.herpaderpa.cc`) and the key under **Sync** in the local app. A paired profile syncs at start, every minute, two seconds after a change, and on **Sync now**. Its progress events, working files and preferences go both ways. When both devices change a file, the later edit keeps the name and the other is kept as `<name>.conflict`, which the lesson offers to use or dismiss. Unpairing keeps everything on the computer.

**Get the app (downloads).** With `--downloads-dir DIR`, a signed-in learner sees **Get the app** (`#/get-app`): the packaged local app for their computer first, then the others, how to open an unsigned app the first time, the address to paste into **Sync**, and the headless steps (`trainer local` on the remote machine, `ssh -L 4747:127.0.0.1:4747 you@host`, then `http://127.0.0.1:4747`). `DIR/<version>/` holds what `scripts/package` writes: the packages and their `SHA256SUMS`. `<version>` is the server's own version, not the newest folder, so the app offered matches the server. `GET /api/downloads` lists the files named in `SHA256SUMS` that are on disk (`{version, origin, files: [{name, os, arch, kind, bytes, sha256}]}`; `files` is empty when the flag, the folder or `SHA256SUMS` is missing), and `GET /downloads/{name}` streams one of them. Both need a session, and only listed names are served: anything else, including a path, is a 404. The local app has neither.

**Downloaded modules ask before their code runs.** A module downloaded from a server can run commands on your computer: its command and SQL checks, **Run**, the author preview, a setup lesson's **Check my computer** (which runs the lesson's tool command here), and a Neovim lesson that loads its own config (`nvim_config = "lesson"`), which runs as soon as the pane opens. Its Python check scripts run in the app's built-in Python sandbox, which sees only the lesson's files; a lesson with one still asks, because its **Run** is native. The first time one of those would run, the app asks "Trust "<title>" v<version> from <server>?". The answer is kept per module version and server in `progress.db`, so a new version, or the same version from another server, asks again. Modules from `--modules` and answer-only lessons never ask. SQL checks can't attach other database files either way.

`trainer sync-audit --data-dir D --learner ID` prints a learner's event count and a digest of their event ids, so two stores can be compared after sync.

**Sync is HTTPS only (Plan 2f, R1).** The local app syncs through the tunnel at `https://trainer.herpaderpa.cc`, using the same rustls client as GitHub sources (C3), which checks the certificate against the public roots. Plain `http://` sync on the LAN is gone: an `http://` address is refused before anything connects ("Sync needs the server's https:// address…"), except a loopback one (`127.0.0.1`, `::1`, `localhost`) for development and tests. A redirect is never followed. A profile paired before this over `http://` shows **Pair again** and never sends its old token: unpair it (nothing is lost on the computer), make a new key, and pair with the https address. Pairing this computer again with the same account revokes its old device on the server (the server matches the account and this install's device id), which is how the token is rotated. Paired with a different account instead, the old device stays live: revoke it under **Pair a device** on the old account's page. Browsers on the LAN still use `http://` as before; only device sync changed.

**After the 2f deploy, re-pair each existing Mac app once.** Update it to the 2f build, **Unpair** under **Sync**, make a key on `https://trainer.herpaderpa.cc` as the same account, and pair with that address. The same account and install revokes the old device; nothing on the computer is lost, and it catches up on the next sync. LAN browser access is unchanged. The steps are in `deploy/README.md`, "Re-pairing Mac apps after the 2f deploy".

**Known limits.**
- **Dismissing a copy in the local app has a tiny race.** On disk, Dismiss compares the copy's digest and then removes it, so a sync pull that rewrites the copy in that microsecond window can still be removed.
- **"The copy shown" means the copy as read.** **Use it** and **Dismiss** act on the copy the notice read when it was drawn (or re-read after the page's own save named a new one); its content isn't displayed, so that read is what the person was told about.
- **`/healthz` can slow under heavy library loads.** Several concurrent library requests for learners with very long histories (around 100,000 events) can delay `/healthz` while they hold the database: about 400 ms with four at once, measured on the development Mac (Plan 2f bench, `tests/history_bench.rs`). The image's health check allows 5 s.
- **Windows command checks don't end background jobs.** Process groups are ended on macOS and Linux only; on Windows a check's or Run's leftover background job keeps running ([AUTHORING section 5.5](docs/AUTHORING.md#55-command-a-check-script)).

### Phone app

On a server, a learner on an iPhone opens the site in Safari and chooses **Add to your home screen** (Safari on an iPhone shows a short guide once; **Not now** dismisses it for good). The installed app signs in once, with a device name, and stays signed in: its session never expires through use and its cookie lasts 400 days. A Safari tab is unchanged: online only, 30-day session. Nothing here changes the laptop or the local app.

- **Three tiers per lesson**, decided by the platform from the lesson's work area, check and `[run]` (authors do nothing, AUTHORING section 8.3.1): **offline** (an `answer`-area lesson with an `answer`, `answers`, `choice` or all-`answer` `criteria` check, whose regex patterns are in a small subset the browser reads as the server does), **Needs signal** (works on the phone, checked by the server) and **Do this one on your computer**. Event mode is never offline.
- **Sync my courses** downloads each assigned, offline-capable course for the lessons the learner can open next (the phone window), stores them per person on the phone, and sends the answers given offline. The report reads `N courses, N lessons ready offline, X.X MB`. Signing in or opening the app on signal syncs too; a lost connection mid-sync loses nothing: the same answers can be sent again and are recorded once.
- **Offline answers.** Check works with no signal, and a pass is shown only after the answer is saved on the phone (`Couldn't save this answer on the phone. Try again.` otherwise). The header shows `N answers waiting to sync`. An answer is checked against the course version it was given in. A wrong phone clock never refuses an answer; the server records it at its receive time.
- **Storage** (under the account page) lists each course on the phone with **Remove from phone** and, afterwards, **Put back on phone**. Signing out needs signal, so the sign-out reaches the server.
- **Course deleted on the server.** The answers the phone sent stay saved; the phone shows `<title> was removed from the server; your N answers are saved there.` An admin or facilitator sees `N answers from N people are saved for <id> <version>, which was deleted.` on **Admin, Courses** and chooses **I've permanently deleted it** to purge them.
- **Devices.** An account page lists its devices; a person can remove one, and an admin can list and revoke a person's devices. Disabling an account or resetting its password ends its app sign-ins too. See `deploy/README.md`, "Phone app sign-in and `SameSite=Strict`".
- **Limits** of one upload (`POST /api/offline/answers`): 100 changes, 16 MiB, 16 KiB per answer; the phone batches to fit.
- Tests: `tests/offline_*.rs`, `tests/js/*.test.mjs`, and the phone scenario `tools/tester/test/pwa_offline.test.mjs` (a real browser at iPhone size, run in the nightly).

### Admin, the profile and the help menu

The top bar shows **Library**, **My progress**, **Events**, and for staff **Admin**; a **?** button opens the help menu, and the person's name opens their profile. A link is shown only to a role the server would allow.

- **Admin** (`#/admin`) has tabs by role. An admin sees **Site name**, **Themes**, **Users**, **Courses**, **Groups**, **Updates**, **Sources** and **Insights**, and `#/admin` opens Site name. A facilitator sees Courses, Groups, Updates, Sources and Insights, and `#/admin` opens Courses. Learners and the local app have no Admin link; a tab outside a person's role shows "Page not found". Roles are additive (learner, facilitator, admin): a person can do whatever any role they hold allows, so admins can run events and staff can be seated at real event tables.
- **Themes** has **Enabled** and **Who can use it** for each theme. An empty list means everyone.
- **?** has one item, **Authoring**, for everyone signed in (always in the local app): the schema reference and **Download starter module** at `#/help/authoring`, served by `/api/help/authoring` and `/api/help/starter.zip`. A learner who writes a course hands it to an admin, as `docs/AUTHORING.md` describes.
- **Your profile** (`#/profile`) has cards for Details, Theme, Preferences, Certificates (the count, linking to My progress), Pair a device and Sign out. Sign out is no longer in the header.
- **Old links** (`#/manage...`, and on the server `#/settings/theme`) redirect to the new routes, keeping their query: `#/manage` to `#/admin/courses`, `#/manage/authoring` to `#/help/authoring`, `#/settings/theme?name=X` to `#/admin/themes?name=X`.
- The installed phone app with no signal says it can't reach the app on Admin, ? and the profile; the header fits 390 px.
- Tests: `tests/roles.rs`, `tests/js/*.test.mjs`, and `tools/tester/test/header_roles.test.mjs` (every role at desktop and phone sizes, run in the nightly).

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

## Course management

Course management (Plan 2e) lets admins and facilitators bring courses into a running server without a new image: upload a package, or import from a GitHub repository. It is the only way courses reach a deployed server, which ships with none (Plan 2e.1): on a new server **Courses** says "No courses yet", with **Import course** and **Add a source**. It exists only in the server role (`#/admin/courses`, the **Admin** link in the header; `#/manage` redirects there); the routes are not mounted in the local app (404).

### Packing courses: `trainer pack`

`trainer pack <module-dir>... --out <file.zip>` writes module folders as one package for **Import course**:

```sh
trainer pack modules/* --out library.zip
```

Each folder must pass `trainer validate` (nothing is written otherwise); dotfiles and `__pycache__/` are left out, a symbolic link or a repeated id refuses the package, and the zip is read back with the server's own package reader before it is written, so it is one an import takes. The same files give the same bytes. All eight repo modules fit in one package. Details: [AUTHORING section 14.2](docs/AUTHORING.md#142-importing-a-course).

### Moving a server off bundled courses

Before Plan 2e.1 the image bundled the repo's eight modules (`case-0`, `case-1`, `foundations`, `neovim-config`, `python`, `shell`, `sql`, `vim`). Progress, working files, assignments and events are keyed by course id, never by where a course came from, so there is no data step:

0. **Before the swap, on the old server:** open the leaderboard of every closed event once (**Events**, each closed event's board), so every final board is frozen and no longer depends on the import; and list the assignments (`GET /api/manage/assignments`) of the ids you mean to import under a visibility rule (step 2). Back up `/data`.
1. Deploy the new image. Until step 2 those ids are simply missing: the library and **Courses** don't list them, their lessons answer 404, a draft event on one can't open (as after a rollback), and a closed event's kept final board still shows (a board never shown since its close can't be worked out until step 2). Nothing fails to start.
2. Pack the same modules at the deployed commit, so the versions match, and upload each package with **Validate only** first. Each course installs as a new import. One package with no rule, visible to everyone:

   ```sh
   trainer pack modules/* --out library.zip
   ```

   **Several packages with different rules.** An upload's visibility rule (the editor on **Courses**, or `?visibility=` on the upload) applies to every course in that package, so split the courses by who should see them. For example a public library and a package for one group:

   ```sh
   trainer pack modules/python modules/sql modules/shell modules/vim modules/neovim-config --out library.zip
   trainer pack modules/case-0 modules/case-1 modules/foundations --out cases.zip
   ```

   Create the group first (**Groups**: a rule names a group by id, and an unknown group is refused), upload `library.zip` with no rule, then `cases.zip` with **Only…** that group. Check the rule on each course's page.

   **Assignments hold a rule back.** Assignments are kept by course id, so one made while a course was bundled still stands. An import whose rule would hide the course from someone with an assignment of it is refused, naming them, on **Validate only** as well (the same rule as changing a course's visibility). Remove those assignments first, or widen the rule to include those people.
3. Everything reconnects: each learner's progress and working files, assignments, and event boards. `tests/no_bundled.rs` plays exactly this.

Import the same versions the image bundled: an event records its course's version, and a started or closed event scores only that version.

### Importing a course

- **Upload** a `.zip` on **Courses** (`#/admin/courses`), or add a **GitHub source** on **Sources** and press **Import now**. **Validate only** (`?dry_run=true`) vets the package and installs nothing.
- **Vetting.** Every course is treated as code and checked before anyone sees it: every static check `validate` runs, and on a server with the sandbox, each code-running lesson's solution must pass and its starter must fail, inside the sandbox. Nothing from a course runs on the host. The report lists each course's problems as `file:line: reason`, with a link to the AUTHORING section. A package with several courses vets each one separately: one refused course doesn't stop the others. The package's caps and file rules (below) are checked first, for the whole package: a package that breaks them is refused before any course is vetted.
- **Version rules.** A new id installs and activates. A higher version from the same place installs: an upload activates at once (unless a live event uses the course, see *Updates*), a GitHub version waits as **Update ready**. The same version with the same content changes nothing; the same version with different content is refused ("bump the version"); a lower version is refused (roll back instead). The id `upload` and ids already imported from somewhere else are refused; on a server started with `--modules` (development only), so are the ids in that folder (the Plan 2e "bundled ids are reserved" rule, which no longer applies to a deployed server).
- **Roll back and forward.** Every version is kept in `{data}/courses/<id>/<version>/`. On the course's page, **Activate** a kept version (it reads **Roll back** or **Roll forward**). Progress carries forward by lesson `revision`.
- **Remove** unloads a course and marks it removed; its files, versions and progress stay, and its assignments are removed. Re-importing it from the same place restores the course (not its assignments).
- **The starter module and the reference.** **Schema reference** (`#/help/authoring`, from the **?** menu) shows [docs/AUTHORING.md](docs/AUTHORING.md) with a contents list, and **Download starter module** gives `example-course.zip`, a three-lesson course that validates and imports as it is.

### Package format and caps

The package layout, what is skipped and refused, the caps and the version rules are in [AUTHORING section 14.2](docs/AUTHORING.md#142-importing-a-course). In short: one `.zip` of up to 25 MB holding one course or several (at the top or under `modules/`, one wrapper folder stripped); each course at most 2,000 files and 20 MB (so it can sync), and the package's courses together at most 8,000 files and 80 MB (a library zip or a GitHub repository counts as one package, so split a bigger library into separate uploads or sources), 5 MB a file; plain ASCII file paths; no symbolic links; versions exactly `MAJOR.MINOR.PATCH`. An upload's body must arrive within two minutes (408 otherwise).

### GitHub sources and tokens

- **A source** is `owner/name`, with an optional branch, tag or commit and an optional folder. Adding one fetches nothing. An import resolves the ref to a commit on `api.github.com`, then follows one redirect to `codeload.github.com` for the zipball. The server contacts no other GitHub host.
- **Private repositories** need a fine-grained token with read-only *Contents* on that one repository. Paste it into the source's token field. It is write-only: the screens and routes show only whether one is set, when and by whom. It is sent only to `api.github.com`, never to the redirect. **Clear** deletes it, and so does removing the source.
- **One import at a time.** Uploads, GitHub imports and the daily check share one slot. A second import gets "Another import is running" (or "The daily check is running; try again in a minute").
- **Errors** are short and fixed: "token rejected or repo not found" (a private repository without a working token looks the same as a missing one), "branch, tag or commit not found", "rate limited" (with when the limit resets), "GitHub unreachable", the size limit, a redirect to another host, and "GitHub answered unexpectedly". A source shows its last check: when, which commit, and the result.
- **A moved or renamed repository** is reported as moved and never followed: remove the source and add it again under its new name.
- **Removing a source** is refused while a course imported from it is still in the library: remove those courses first. Adding the same repository, ref and folder again brings the same source back, without its old token, and importing from it restores the courses removed with it. A different ref or folder is a separate source, which can't claim those course ids.

### The daily check and the optional Kuma push

- **The check.** 10 minutes after start, then every `--update-check-hours` (1–168, default 24), the server asks each source which commit it names now. An unchanged commit costs one request. A new one is downloaded and vetted, and each newer version, including a course new to the source, is installed as **ready**, never switched on. A removed course is left alone. **Check now** on **Updates** runs one at once, at most once a minute. A check that panics is logged (`course update check: PANICKED`) and the schedule carries on with the next interval.
- **Refused versions** install nothing. **Updates** lists them with their problems and no Update button ("fix it at the source") until the repository changes again. They don't count as a failed check.
- **`/healthz`** gains `"updates": {"last_check", "ok"}` on the server role, never naming a source or a reason.
- **The Kuma push is optional.** It is meant for a self-hosted install that runs Uptime Kuma (Alex's Pinky); a customer install that doesn't set it loses nothing: there is no push, one start-up line ("course update check: no Kuma push configured") and no per-check warning. To turn it on, create a Kuma push monitor (a heartbeat of 25 hours suits the 24-hour default) and set its push URL at the command line. There is no route for it, so no screen can aim the server's outbound requests:

  ```sh
  trainer secret set update-check-push-url --data-dir /data
  ```

  The value comes from standard input (typed with echo off, or piped), and the command prints only `secret update-check-push-url set`. It is read at each use, so no restart is needed. `trainer secret clear update-check-push-url --data-dir /data` removes it. An `https:` URL always goes to port 443: write no port or `:443`; any other port is refused. An `http:` URL may name any port. After each complete check the server pushes `status=up` with a summary ("2 sources, 1 update", plus "k refused"), or `status=down` when any source failed, naming the repository and the fixed reason. A failed push is one log line and changes nothing else.

### Updates, Update all, and live events

- **Update** applies one course's ready version; **Update all** applies every ready version you may manage, behind a confirm that lists what it skips and the draft events that will follow.
- **Updates wait for live events.** An event records its course's version (Plan 2d), and once started, a different loaded version stops its lessons. So a course a live event is using (lobby, running, paused or revealed) is never updated: Update, Roll back and Remove are disabled on it, naming the event, and a newer upload waits as **Update ready**. Close the event, then update. Draft events follow the new version, and a closed event's final board is kept before the swap.
- **The scheduler never applies anything.** Learners keep the version they have until someone presses Update.

### Visibility

- **Default: everyone.** A course's page sets **Everyone**, **Only…** or **Everyone except…**, naming people and groups. An upload can set the rule at import (the visibility editor on **Courses**); a GitHub import can't, so set it on the course's page afterwards. Courses from a `--modules` folder (development only) are always visible to everyone.
- **Hidden means absent.** A hidden course is missing from the library, the progress page, direct links, its lesson routes, its images (`/module-assets`), and a paired device's course list and bundle. Every one of those answers exactly as for a course that doesn't exist. Progress from a hidden course drops off the progress page while it is hidden, and comes back when it is visible again.
- **Who always sees a course:** admins, facilitators, and a member of a live event on it. The event exemption covers playing the course in the web app during the event only: a paired local app's course list and bundle use the course's normal rule, so a member it is hidden from can't download it to a device, even during the event.

### Groups, assignment and reminders

- **Groups** (`#/admin/groups`) are standing groups managed in the app; a person can be in several. Any admin or facilitator manages every group (the course scope doesn't apply). A removed group's name can be used again. Event tables (Plan 2d) are separate.
- **Assignment.** On a course's page, assign the course to a person or a group, with an optional due date (`YYYY-MM-DD`). The person sees it under **Assigned to you** at the top of the library, with done/total, status and due label; the course's page shows each assignee's progress, counted from their own progress only (an event table's progress doesn't count).
- **Assignment and visibility agree.** Assigning a course to someone it is hidden from is refused (409, naming them), and so is hiding a course, or changing a group, in a way that would hide it from an assignee. Roles don't exempt anyone here: the rule is judged as a learner would see the course. A disabled account can't be assigned or added to a group. A group named by a rule or a live assignment can't be removed. Removing a course removes its assignments.
- **Chapters missing.** If an update drops a chapter an assignment covers, the assignment shows "Chapters missing", naming them.
- **Reminders are in the platform only.** After sign-in, a dismissible banner lists the person's overdue work and work due within three days, in their own local date. Dismissing it lasts for the browser session; signing out or in clears it. There is no email or chat reminder.

### Who manages which course

`--facilitator-course-scope` decides what a facilitator may change. The default, `all`, lets every facilitator manage every imported course and every source: update, roll back, remove, set visibility, assign, set or clear a token. Admins always manage everything, and nobody changes a course from a `--modules` folder (development only; it can still be assigned). The optional switch `own` limits a facilitator to the courses they imported and the sources they added; any facilitator can still import a new course and read every list. Under `own`, importing through someone else's source is refused because it would use their token: add your own source for the same repository instead.

### Secrets and backups

- **`{data}/secrets/`** holds one file per secret (source tokens as `source-<id>`, and `update-check-push-url`): a 0700 folder and 0600 files. `serve` refuses to start if the folder or any file in it can be read by anyone but its owner, is a symbolic link, or is owned by a user other than the one the server runs as; its message names the path and gives the `chmod` or `chown` to fix it. Secrets never appear in a response, a log line, the course log or a Kuma message.
- **Run `trainer secret set` and `trainer secret clear` as the server's own user.** In Docker that is the container's normal user: `docker exec -i trainer /trainer secret set …`, never `docker exec -u root …`. Run as root on a fresh volume, it makes a root-owned `secrets/` folder that the server's user can't read, and `serve` refuses to start, naming the folder, until it is `chown`ed back to that user. On an existing folder the command itself refuses, for the same reason.
- **`trainer backup` includes neither `{data}/secrets` nor `{data}/courses`.** It copies `progress.db` only. Copy `{data}/courses` alongside the database backup, or imported courses go missing on restore (they show as load errors; nothing else breaks). The other direction is safe too: if the restored `progress.db` is older than `{data}/courses` (a course was uploaded or updated after the backup), `serve` deletes nothing. At start-up, each version folder with no record in the database is moved to `{data}/courses/.orphan-<unix time>-<course>-<version>`, with one log line per folder. These folders are never loaded or run, and that version can be imported again. To bring a course back, upload it again (or move its folder back and restore a database that records it). Delete `.orphan-*` folders by hand once you no longer need them. After a restore, set the source tokens and the push URL again. A host-level copy of the whole data volume does hold the secret files: keep such copies owner-only.

### Known limits

- **Assignments from the screens cover whole courses.** Chapter scope works through the API only (`chapters` on `POST /api/manage/assignments`); the page shows an existing chapter assignment but doesn't offer a chapter picker.
- **`last_check` is blank after a restart** until the first check, 10 minutes later. Refused versions are kept and still listed.
- **A person disabled after being assigned keeps a live assignment**, which stays "Not started". Disabling doesn't remove it; remove it on the course's page.
- **Paired local apps keep courses the server removed or hid.** A course downloaded to a local app stays there, with its progress and trust, as an ordinary downloaded course; nothing marks it as gone from the server.
- **A server rollback doesn't downgrade a local copy.** A local app is offered only versions higher than the one it has, so it keeps the newer copy until the learner deletes `{data}/modules/<id>@<version>`.
- **Only GitHub.** No other git hosts and no webhooks: changes arrive by the daily check or Check now.
- **A server grades with the course version it has.** sql, case-0 and case-1 are `0.1.1` since R4 (a text `'NULL'` no longer passes for a missing value); a server still on `0.1.0` grades the old way until they are re-imported.

## Insights (admins and facilitators)

Plan 2g. **Admin → Insights** shows how people are getting on. It is in the server role only, for admins and facilitators. A facilitator sees every course: reading isn't scoped by `--facilitator-course-scope`.

- **Courses** (`#/admin/insights`): one row per loaded course.
- **Course funnel**: one row per lesson, in course order, with the likely stall points first.
- **Lesson detail**: the lesson's figures, its most common failure reasons, and who is Stuck on it.
- **People** (`#/admin/insights/people`): one row per person, for all courses or one.

Four terms, one line each. The full definitions are in Analytics_Design section 3.3, and the screens are in section 3.2.

- **Started**: a person with at least one attempt on any lesson of the course.
- **Finished**: a current pass on every lesson of the active version. A course update that raises a lesson's revision un-finishes people until they pass it again.
- **Stuck**: no current pass on the lesson, and 3 failed attempts or a Show answer on it. A Stopped person is not Stuck.
  Failures and Show answer count only since the person's latest pass at an older revision of the lesson.
- **Stopped**: Started, not Finished, and no activity for 14 days.

Reading the numbers:

- **They are up to 5 minutes old.** One computation is shared by every viewer. **Refresh** recomputes it, at most once every 30 seconds.
- **Disabled users and staff are left out** by default. **Include disabled** and **Include staff** add them.
- **No learner text is shown.** Failure reasons are grouped labels such as "Wrong answer" or "File not there yet", never what the learner typed.
- **Times show in your own browser's time zone and locale.** CSVs use UTC.
- **Lesson opens** are recorded when the server serves a learner their own lesson, at most once per lesson per 24 hours. Admins and facilitators aren't recorded. Opens count as activity.
- **Attempts record the lesson revision** they were made against, so a course update doesn't count old attempts against the changed lesson.
- **Learners are told.** The invite page and the account page say that admins and facilitators can see course progress.

### CSV export

- Every table has its own **Download CSV**, with the screen's filters. The lesson screen has three (`?part=figures`, `?part=reasons` and `?part=stuck`), one for each of its tables.
- The People CSV has one row per person per live assignment, plus one row with empty assignment columns for a person with none. It has `due_on` and `due`, and no "overdue" column, because overdue depends on the viewer's date.
- A ratio is three columns: `_n`, `_d` and `_pct`. All three are empty when there is nobody to count.
- Times are ISO 8601 in UTC (`2026-10-23T01:02:03Z`). Durations are in seconds.
- A cell that starts with `=`, `+`, `-`, `@`, a tab or a CR gets a leading `'`, so a spreadsheet shows it as text.
- Every export is written to the course log as `insights_export`, with the table, the filters and the row count. The rows are never logged.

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

**Adventures:** a module with `kind = "adventure"` holds choose-your-own-adventure lessons (`work_area = "story"`), written as scenes with choices, endings and a final question. `trainer validate` checks the story map. The format is in [docs/AUTHORING.md](docs/AUTHORING.md) section 15.

The design behind it is in the design doc in the Nexus, `12_Personal_Projects/Offline_Course/Framework_Design.md`. The build plan is `Plan_1a_Local_Core.md`, in the same folder. `docs/SPEC.md` is the earlier v2 spec and has been superseded.

## Development

```sh
cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

The course tester plays every course in a real browser against a scratch server and reports problems and timings: see [tools/tester/README.md](tools/tester/README.md).

## Community

Questions, ideas and bug reports are welcome on Discord: [chat about Trainersaurus](https://discord.com/channels/1562238953594298560/1562292563606765568).

## Trademarks

CompTIA and Security+ are trademarks of CompTIA, Inc. ISC2 is a trademark of ISC2, Inc. Trainersaurus is not affiliated with or endorsed by either. The Security practitioner course is independent study material written to the published exam objectives.

## Third-party notices

Bundled third-party software and its licences are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
