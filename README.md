# Trainersaurus

<p align="center"><img src="docs/brand/trainasaurus-rex.svg" width="360" alt="Terry, a cheerful green T. rex, being spoon-fed a book labelled SQL"></p>

Trainersaurus is a course app where you learn by doing the real thing: type into a real terminal, edit in a real code editor or Neovim, query a real database, and the app checks your work as you go. It runs on your own computer and works offline; a shared server adds accounts, sync, a phone app and team events when you want them. It is for people who want to learn, so it is deliberately not a compliance tool: nothing tracks whether you watched or read something, and nothing nags. Terry, the slightly lame T. rex, is the mascot.

## Try it in five minutes

**Option 1: download the app.** Get the package (the app is still called Offline Course inside the packages) for your computer from [GitHub Releases](https://github.com/alexdavisau/trainersaurus/releases): a `.dmg` for macOS, an `.msi` or `.zip` for Windows, and `.deb`, `.rpm` or `.tar.gz` for Linux (x86_64 and aarch64). Open it, and the app opens in your browser at <http://127.0.0.1:4747>. The packages include the built-in Python that marks Python and SQL lessons.

The app isn't signed yet, so the first launch needs one extra step:

- **macOS:** macOS says it can't verify the app. Open System Settings, then Privacy & Security, and choose **Open Anyway** next to Offline Course. Open it again and choose **Open**.
- **Windows:** SmartScreen says it protected your PC. Choose **More info**, then **Run anyway**.

**Option 2: build from source.** You need Rust 1.90 or later (install it from <https://rustup.rs>) and git. Then:

```sh
git clone https://github.com/alexdavisau/trainersaurus.git
cd trainersaurus
cargo run --release -- local --open
```

The first build takes a few minutes. Your browser then opens the course library. Start with **Data foundations**, **AI usage fundamentals** or **Security basics**: they need nothing else installed, and every lesson in them works straight from a source build.

What else each course needs:

| Course | Needs |
| --- | --- |
| Data foundations, AI usage fundamentals, Security basics, Governance adventures | Nothing |
| SQL, Case 0, Case 1 | Nothing in the downloaded app. From source, the built-in Python (below) for the lessons it marks |
| Python | The built-in Python (from source, below), plus Python 3.10 or later for the **Run** button |
| Regex | The built-in Python (from source, below), Python 3.10 or later for **Run**, and a Unix shell for the last chapter (WSL on Windows) |
| Vim | Neovim 0.10 or later, and from source the built-in Python for two lessons |
| Neovim config | Neovim 0.10 or later |
| Lua | Neovim 0.10 or later (Neovim config's **Get set up** chapter installs it) |
| Rust | Rust's `cargo` 1.70 or later, and the local app (its first lesson, **Install Rust**, walks you through it) |
| Shell | A Unix shell: built in on macOS and Linux; WSL on Windows |
| Git | Git 2.28 or later and a Unix shell (WSL on Windows), with the local app; finish Shell's **Finding your way** and **Reading and redirecting** first |
| Security practitioner | A Unix shell, and from source the built-in Python |

Python, Shell, Vim and Neovim config start with a **Get set up** chapter that walks you through installing the tool and checks the result.

**The built-in Python, from source.** The downloaded app includes it. In a source checkout, build it once with Docker (it compiles CPython and SQLite, so allow a while), then point the app at it:

```sh
scripts/build-python-wasi-ci.sh
TRAINER_PYTHON_WASI=third_party/python-wasi/runtime cargo run --release -- local --open
```

Without it, those lessons say "the built-in Python is missing", and every other lesson still works. Progress is kept in `~/.offline-course`.

## Screenshots

| | |
| --- | --- |
| ![The course library](docs/screenshots/library.png) | ![An SQL lesson: instructions beside a code editor, after a passed check](docs/screenshots/lesson-editor.png) |
| The library | A lesson with the editor |
| ![A shell lesson with a real terminal](docs/screenshots/terminal.png) | ![My progress: levels, streaks and courses](docs/screenshots/progress.png) |
| A terminal lesson | My progress |

<p align="center"><img src="docs/screenshots/phone.png" width="240" alt="A lesson on a phone-sized screen"><br>On a phone</p>

## The courses

The repo ships 20 courses in `modules/`:

| Course | What it covers |
| --- | --- |
| AI usage fundamentals | Using AI assistants well at work: how they work, asking well, checking what they give you, and using them safely. No coding |
| Case 0: The board pack that counted twice | A data mystery: the board pack says 63 active customers, billing says 40. Find out why |
| Case 1: The dashboard that never blinked | A data mystery: the dashboard says 99% on time while customers ring about late parcels |
| Data foundations | Plain-language data ideas: tables, keys and joins, metrics, the catalogue, lineage, data quality and governance. No coding |
| Git | Version control from the terminal: commits, history, branches, conflicts, undoing, remotes and team habits, in one recipes repository |
| Governance adventures | Choose-your-own-adventure stories about trusting data |
| Lua | The Lua language for Neovim: values, tables, loops, functions and modules, then Neovim's own Lua API |
| Neovim config | Write your own Neovim config in Lua, with no plugin manager |
| Python | Python fundamentals: variables, types, decisions, lists, loops and functions |
| Regex | Patterns for checking, extracting and cleaning text, in Python and then in grep and sed |
| Rust | Rust from the start: values, control flow, ownership and borrowing, structs and enums, collections, errors, traits, iterators, modules and tests, building a log summariser for the command line |
| Security basics, part 1 | The ideas behind cyber security: risk, controls, access and protecting data |
| Security basics, part 2 | Networks, zero trust, the cloud, security operations and incidents; with part 1, prepares you for ISC2 CC |
| Security practitioner, part 1 | Concepts, change, cryptography, threats and weaknesses (Security+ SY0-801, part 1 of 4) |
| Security practitioner, part 2 | Signs of attack, AI threats, architecture, data protection and resilience (part 2 of 4) |
| Security practitioner, part 3 | Hardening, apps and email, vulnerabilities, monitoring, automation and identity (part 3 of 4) |
| Security practitioner, part 4 | Incidents, governance, risk, third parties, audits and exam preparation (part 4 of 4) |
| Shell | Work in a terminal: files, pipes, finding things, permissions and small scripts |
| SQL | Ask a database questions, using a small café's orders, menu and customers |
| Vim | Move around and edit text with Vim motions, inside Neovim |

## What's in it

- **The local app** (`trainer local`): offline practice on your own computer. Each lesson gets an editor, a terminal, Neovim or an answer box, a **Hint**, and **Show answer** after a failed check. Themes, levels and streaks are optional.
- **The server** (`trainer serve`): accounts, invites and roles (admin, facilitator, learner); learners' Python and SQL run in a WebAssembly sandbox. Courses are imported by upload or from GitHub, with visibility rules, groups, assignments and a daily update check.
- **Sync and the phone app**: pair the local app with a server to sync progress both ways. On a phone, add the site to the home screen to do answer lessons offline.
- **Event mode**: run a case as a timed, scored team game in a room, with QR table cards and a live leaderboard.
- **Insights**: where learners get stuck or stop, for admins and facilitators.

The full reference (every screen, flag, limit and rule) is [docs/REFERENCE.md](docs/REFERENCE.md). What's coming next is in [ROADMAP.md](ROADMAP.md).

## Running a shared server

The server runs as a Docker image behind your reverse proxy or tunnel, with the Python sandbox built in. In short:

1. On the Docker host, from a checkout of the repo, build the sandbox runtime and then the image, with a tag:

   ```sh
   scripts/build-python-wasi-ci.sh
   git archive --format=tar HEAD | docker build -t trainer-local:mine -
   ```

2. Make the data folder and render the compose file with that image and your public address:

   ```sh
   sudo install -d -o 1000 -g 1000 -m 750 /mnt/docker-data/data/trainer
   TRAINER_IMAGE=trainer-local:mine TRAINER_PUBLIC_ORIGINS=https://trainer.example.org TRAINER_CPUS=2 deploy/render-compose.sh
   ```

   `TRAINER_PUBLIC_ORIGINS` is required. `TRAINER_CPUS` (default 2) must not exceed the host's CPU count; raise it on a bigger host. Settings are listed in [deploy/README.md](deploy/README.md).

3. Start it and make the first admin:

   ```sh
   docker compose -f deploy/compose.yml up -d
   docker exec -it trainer /trainer serve --data-dir /data --create-admin admin
   ```

4. Point your reverse proxy or tunnel at port 8747, sign in, and import courses. Pack them with the image itself (no Rust needed), then upload `library.zip` on **Admin, Courses**:

   ```sh
   docker run --rm --user "$(id -u):$(id -g)" --entrypoint /trainer -v "$PWD/modules:/modules:ro" -v "$PWD:/out" trainer-local:mine pack $(cd modules && for d in */; do printf '/modules/%s ' "${d%/}"; done) --out /out/library.zip
   ```

Every step, with backup, health checks and rollback, is in [deploy/README.md](deploy/README.md).

## Writing courses

A course is a folder of Markdown lessons with TOML front matter, a solution for every lesson, and a check that marks it: an answer, a file, an SQL result, a command, a Python script or several goals at once. [docs/AUTHORING.md](docs/AUTHORING.md) is the complete format reference, written so a person or an AI can produce a course from it alone. The app also offers it under **?**, with a starter course to download. Check a course before you share it:

```sh
cargo run --release -- validate modules/python
```

## Development

The tests need the Python sandbox runtime. Build it once with `scripts/build-python-wasi-ci.sh` (needs Docker), or point `TRAINER_PYTHON_WASI` at a runtime you already have.

```sh
cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

The course tester plays every course in a real browser and reports what broke: see [tools/tester/README.md](tools/tester/README.md). Contributions: [CONTRIBUTING.md](CONTRIBUTING.md). Security reports: [SECURITY.md](SECURITY.md). Everyone follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Community

Questions and ideas are welcome in [GitHub Discussions](https://github.com/alexdavisau/trainersaurus/discussions), and bug reports as a [GitHub issue](https://github.com/alexdavisau/trainersaurus/issues).

## Trademarks

CompTIA and Security+ are trademarks of CompTIA, Inc. ISC2 is a trademark of ISC2, Inc. Trainersaurus is not affiliated with or endorsed by either. The Security practitioner course is independent study material written to the published exam objectives.

## Third-party notices

Bundled third-party software and its licences are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Licence

Trainersaurus is released under the [0BSD licence](LICENSE).
