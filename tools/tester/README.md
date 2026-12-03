# Course tester

A learner robot for every course. It plays each course in a real browser the way a learner does, once cleanly and once making mistakes, and reports what broke and how long each step took. Use it before a deploy: one command says "every course finished, no problems, nothing slower than usual", or names what broke, where, with a replay.

It is a Node script driving Playwright (a dev-only dependency, never shipped in the server image). On a desktop it uses the installed Chrome, so no browser download.

## Running it

Needs Node 22.13 or later (for `node:sqlite` without a flag), Rust, Chrome, and the Python WASI runtime at `third_party/python-wasi/runtime` (a linked worktree falls back to the main checkout's). Install once, without a browser download:

```sh
cd tools/tester && PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 npm ci
```

Then, from `tools/tester/`:

```sh
node run.mjs                      # quick run: every course, clean once plus messy (about 20 minutes)
node run.mjs --mode full          # clean three times, messy, monkey; feeds the history
node run.mjs --course sql         # one course, while working on it (repeatable)
```

`npm run tester -- --mode full` does the same.

| Flag | Meaning |
| --- | --- |
| `--mode quick` | The default and the deploy check: every playable lesson clean once, then the messy pass. No monkey. Timings are reported, not added to the history. About 20 minutes on a recent laptop. |
| `--mode full` | Clean three times (the history takes the middle value of each step), messy, then the monkey at desktop width and again at 390 px. The only mode whose clean timings enter `history.db`. Much longer than quick: three clean passes, and 30 seconds per monkey screen at each width. |
| `--mode clean`, `messy`, `monkey` | One pass only, for working on the tester. |
| `--course ID` | Only this course. Give it more than once for several. |
| `--seed N` | The seed for the messy and monkey passes. Without it, one is taken from the clock and printed. |
| `--results DIR` | Where results go. Default `~/.local/share/trainer-tester/`. Never inside the repo (refused). |
| `--machine NAME` | The machine name in the run folder and history. Default: the short host name. |
| `--modules DIR` | Another modules folder (the tests use `tests/fixtures_courses`). Default: the repo's `modules/`. |
| `--headed` | Show the browser. |
| `--target URL` | Use an already running scratch server instead of building one (see below). |
| `--allow-remote-target` | With `--target`: let it be off this machine's loopback, for a scratch container on a private network. Needs `TESTER_LIVE_HOSTS` set (below); the live addresses are still refused. |

Exit codes: `0` no problems; `1` problems found (including the server dying mid-run); `2` the harness itself failed (bad arguments, build, server start, setup) or the run was interrupted.

At the end it prints one block: lessons played, lessons not played (with the server's reasons), problems by pass and kind, run-limit waits, the comparison headline and the path of `report.html`.

To run every mechanical check on a course in one go (`trainer validate`, `validate --sandbox`, then this tester in quick mode) and get one report, use `validate-course.mjs` beside it: `node validate-course.mjs --course python`. See `docs/AUTHORING.md` section 9.1.

## What it does

1. Builds the server-role binary with the sandbox (`cargo build --no-default-features --features sandbox`, into `target/tester/`).
2. Starts `trainer serve` on a free loopback port with a fresh temporary data dir, a random admin password and the sandbox on. If the sandbox runtime is missing, the run fails: it never falls back to no sandbox.
3. Packs and imports every module through the API, and computes each adventure's best path with a separate setup learner.
4. Plays the passes. Each course in each pass gets a fresh learner (the run limit is per learner), who signs in through the invite page; after that everything is clicks and typing.
5. Writes the run folder, adds a full run's clean timings to the history, compares, writes the report.
6. Stops the server and deletes its data, also on Ctrl-C or a crash.

### The passes

- **Clean**: every lesson in the order the learner sees it, with the right answer from the module's `solutions/` folder, then Check, which must pass, then the pass moment's **Next lesson** link to the following lesson (its own timed step, `next`). The first lesson, and one after a lesson that didn't pass, is opened from the course page (`open`); a Next link that goes anywhere but the next lesson is a problem. Adventures follow the best path, then answer the final question. After each course, its page must show exactly the lessons passed as done.
- **Messy**: every lesson again, first making one to four seeded mistakes: empty, near-miss, junk, 10 000 characters, emoji and other scripts, HTML and `<script>`, SQL and shell metacharacters; broken code, an infinite loop and a print flood in editor lessons; Hint and Show answer; reload, Back and Forward, leave and return, a double-clicked Check; phone width; in adventures, fatal endings, Go back and Start again. Then the right answer must still pass.
- **Monkey** (full only): on each screen type (library, each course page, one lesson of each work area, an adventure, My progress, the account page), random clicks, typing and key presses for 30 seconds, seeded. It never presses sign out, delete, remove or reset password, and never follows a link off the server. It doesn't try to finish anything.

Terminal and Neovim lessons, and any lesson the server says doesn't run there, are **not played**: counted and listed with the server's reason, never skipped silently.

### What counts as a problem

Each is recorded with its course, lesson, pass, step and seed, plus a screenshot and a Playwright trace of that step:

- an uncaught page error or a `console.error`;
- a response of 500 or above, a request that doesn't complete, or a 4xx that isn't the app's expected answer (the list is `lib/expected.mjs`);
- the app's own error text where an outcome should be;
- no next screen within the step limit (15 s; a Check that runs code: its own time limit plus 5 s);
- a right answer marked wrong, or a wrong answer marked right;
- a lesson that couldn't be finished, or a course page that doesn't show it finished;
- sideways scroll at 390 px;
- a lesson with no readable solution;
- the scratch server exiting, or a panic line in its log.

A Check turned away by the per-learner run limit (429) is waited out and tried again, as a learner would; the waits are counted and shown, not hidden. The waits are left out of every step's time, and a turned-away attempt is its own step (`check-throttled`), so it never enters the history, the comparison or the click and time totals: only the Check that got a verdict does.

## Results

```
~/.local/share/trainer-tester/
  history.db                         one row per step per full run's clean pass (SQLite)
  runs/
    2026-10-27T04-52-40Z-my-laptop/  one folder per run, UTC start time and machine
      summary.json                   status, seed, commit, courses, problems, steps, waits
      report.html                    problems, run-limit waits, comparison, trend charts
      artifacts/                     a screenshot and trace for each step with a problem
```

The last 30 run folders are kept, and the last 30 runs per machine in `history.db`. A write to `history.db` waits up to 10 seconds for another run's lock; if it still can't be written, the run keeps its status and its report, and the summary and report say it isn't in the history. `status` in `summary.json` is one of `ok`, `problems`, `server-died`, `harness-failed` or `interrupted`. Only a full run that finished (`ok` or `problems`) enters the history.

Open `report.html` in a browser; it needs no server. Times are stored in UTC and shown in the viewer's own time zone. To replay a problem's trace: `npx playwright show-trace <run folder>/artifacts/<name>.trace.zip`.

### The comparison

A full run's clean steps are compared with the median of the last 5 full runs **on the same machine**. A step, lesson or course is slower (or faster) only when it is more than 20 % **and** at least 100 ms off, so tiny steps don't cry wolf; any change in a click count is flagged. Until 5 earlier full runs exist on that machine, the report says "baseline building (n of 5)" and makes no claims. Timing changes are reported but never fail the exit code; correctness problems do.

## Never the live server

The tester refuses, before any request, any target on port `8747` or `4747` (the server's and the local app's ports), or on a host listed in `TESTER_LIVE_HOSTS`, and exits 2 (`lib/guard.mjs`).

- **`TESTER_LIVE_HOSTS`**: the hosts the tester must never touch, comma-separated host names or IPv4 addresses, such as `trainer.example.org,192.0.2.22`. An IPv4 is refused in its IPv6 spellings too, such as `[::ffff:192.0.2.22]`. It is read at each check.
- It also refuses any address that isn't this machine's loopback (`127.0.0.0/8`, `::1`, `localhost`) unless `--allow-remote-target` is given; the live hosts are refused even then.
- **It fails closed.** With `--allow-remote-target`, the tester refuses to run at all unless `TESTER_LIVE_HOSTS` is set and not empty, so a remote run can't start without knowing what to avoid.

The setup client and the browser's address both go through that check. It only ever plays against a scratch server with its own data, so nobody's progress or Insights are touched.

`--target URL` is for an already running scratch server. On loopback it needs nothing more; a scratch container on a private network (such as the nightly's) needs `--allow-remote-target` and `TESTER_LIVE_HOSTS` as well. Another name for a live server behind a proxy can't be told apart, so only point a remote target at a scratch server. `--target` skips the build and the server start, and still imports the courses, so it needs the target's admin in `TESTER_ADMIN_USER` and `TESTER_ADMIN_PASSWORD`, and a `trainer` binary to pack with (`TRAINER_BIN`, else `target/tester/debug/trainer`).

## Nightly

`nightly/run-nightly.sh` runs on a Docker host from cron. It tests the image the live `trainer` container runs (`docker container inspect`), never the live container itself: the `trainer-nightly` compose project (`nightly/compose.yml`) starts a scratch trainer from that image on port 8800, with its own volume, the live service's limits and sandbox slots, no published ports and a private network. An `init` service creates the admin `nightly-admin` with a random password, kept only in a 0600 file under `$XDG_RUNTIME_DIR` that is deleted at the end. The tester image (`Dockerfile`: Playwright's `v1.64.0-noble` image, the trainer binary from the image under test, `modules/` and this folder) then runs a full run against `http://trainer:8800` under the machine name from `TESTER_MACHINE` (default `nightly`). Every run starts and ends with `docker compose -p trainer-nightly down -v`, so nothing is left behind.

It needs these set in the environment (cron or its wrapper sets them). Without any of the required ones it says which are missing and exits 2, doing nothing:

| Variable | Required | Meaning |
| --- | --- | --- |
| `TESTER_RESULTS_DIR` | yes | Where run folders (`runs/`) and `history.db` go |
| `TESTER_KUMA_TOKEN_FILE` | with `TESTER_KUMA_URL` | A JSON file mapping Uptime Kuma monitor names to push tokens |
| `TESTER_KUMA_URL` | with `TESTER_KUMA_TOKEN_FILE` | The Uptime Kuma base URL, such as `http://kuma.example.org:3001`. Both Kuma variables are optional, but together: set neither and the nightly run pushes nothing (one line in the log); set only one and it refuses to start |
| `TESTER_LIVE_HOSTS` | yes | The live server's host names and addresses, comma-separated, which the tester must never touch (above) |
| `TESTER_MACHINE` | no | The machine name in run folders and the history; default `nightly` |
| `MODE` | no | `full` (the default) or `quick` |
| `NIGHTLY_TIMEOUT` | no | How long before the tester is stopped (below) |

A crontab line, for example:

```sh
0 2 * * * TESTER_RESULTS_DIR=$HOME/trainer-tester TESTER_KUMA_TOKEN_FILE=$HOME/.config/kuma-tokens.json TESTER_KUMA_URL=http://kuma.example.org:3001 TESTER_LIVE_HOSTS=trainer.example.org,192.0.2.22 /path/to/offline-course/tools/tester/nightly/run-nightly.sh
```

- Results: under `TESTER_RESULTS_DIR` (run folders under `runs/`, plus `history.db`), owned by the image's `pwuser` (uid 1001). If uid 1001 is another account on the host, `ls -l` shows that name; you can read the runs but not delete them without docker. The tester keeps the last 30 itself.
- The phone app's offline scenario, `test/pwa_offline.test.mjs`, runs after a clean tester run as the `pwa` service in `nightly/compose.yml`, on the same scratch trainer (restarted for it, since the tester's `up` stops the stack). It uses the same `nightly-admin` and password file, packs `test/fixtures/pwa-phone` with the image's `trainer`, makes its own scratch learner, and drives a phone-sized Chromium (service worker, sync, offline passes, sync back). `PWA_ALLOW_REMOTE=1` lets it use `http://trainer:8800` and marks that origin secure for the browser. A failure fails the nightly run (the push says `failed at pwa_offline`); `PWA_TIMEOUT` (default 20m) bounds it. Screenshots go under `pwa/` in `TESTER_RESULTS_DIR`. By hand against a loopback scratch server, see the header of the test file.
- Every role's header, `test/header_roles.test.mjs`, runs after a clean `pwa_offline` as the `header` service, on the same scratch trainer. With the same `nightly-admin` it makes four scratch accounts (learner, facilitator, admin, admin and facilitator), packs `test/fixtures/pwa-phone` and `test/fixtures/header-event`, and checks each role's top links, Admin tabs, old links and profile at 1280 px, 390 px and as the installed app, in light and dark: nothing the server refuses, the header within 390 px, and Admin, Help and the profile saying they need signal offline. A failure fails the nightly run (`failed at header_roles`); `HEADER_TIMEOUT` (default 20m) bounds it. Screenshots go under `header/` in `TESTER_RESULTS_DIR`.

- Log: `~/.local/state/trainer-nightly.log`, cut to its last 50 000 lines once it passes 10 MB.
- One run at a time: a second run while one holds `~/.local/state/trainer-nightly.lock` logs "another run is already running" and exits 75 without touching anything. The tester is stopped after 90 minutes (quick) or 6 hours (full; `NIGHTLY_TIMEOUT` overrides) and reported down, exit 124.
- Uptime Kuma: the push monitor "Trainer: course tester nightly" gets `up` with the tester's summary line, or `down` with the exit code and the report path. Without its token in `TESTER_KUMA_TOKEN_FILE` the push is skipped and logged.

By hand, from a checkout on the Docker host, with the variables above set (about 20 minutes; the summary's commit is that checkout's):

```sh
MODE=quick tools/tester/nightly/run-nightly.sh
```

## Replaying a messy run

Every mistake comes from the seed, and each lesson draws from its own seed (the run's seed with the course and lesson), so a lesson's mistakes are the same whatever ran before it. To replay a problem, take the seed from the summary or the problem's row in the report and run that course alone:

```sh
node run.mjs --mode messy --course python --seed 2075398520 --headed
```

The monkey replays the same way (`--mode monkey`): each screen draws from the seed and its address.

## Ctrl-C

Ctrl-C (or SIGTERM) stops the scratch server, deletes its data, marks the run folder `interrupted` and exits 2. An interrupted run never enters the history.

## Tests

```sh
cd tools/tester
node --test $(ls test/*.test.mjs | grep -v e2e)       # pure, fast
node --test --test-concurrency=1 test/*.e2e.test.mjs  # real binary and Chrome
```
