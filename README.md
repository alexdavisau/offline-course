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
