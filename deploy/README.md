# Deploying the trainer server

The image runs `trainer serve` (the server role, built with
`--no-default-features --features sandbox`) as uid 1000 on port 8747, with
its data in `/data`, the repo's `modules/` read-only in `/app/modules`, and
the Python sandbox runtime read-only in `/app/python`. Learners' Python and
SQL run only inside the sandbox; there is no PTY, no Run command and no
command check in the image.

## Build

On Pinky, from a commit streamed over ssh, so nothing is left on the host but
the image:

```sh
git archive --format=tar HEAD | ssh alex@192.168.1.22 "docker build -t trainer-local:$(date +%F)-$(git rev-parse --short HEAD) -"
```

Only committed files are built. Bump the tag in `compose.yml` to match
(`TRAINER_IMAGE=<tag> deploy/render-compose.sh`). The Dockerfile needs no
BuildKit features (Pinky's Docker has no buildx), so the classic builder runs
it; `DOCKER_BUILDKIT=1` is not needed. The runtime is copied from the local
image `python-wasi-build:3.15.0` (below), which must already be on Pinky; the
build checks it against `third_party/python-wasi/VERSIONS.txt` and stops on
any difference.

### Base images

Both are pinned by digest (approval A5, 2026-10-18). Each digest is the
multi-platform index, read from the registry's `Docker-Content-Digest` header:

| Image | Digest |
|---|---|
| `rust:1.90-slim-bookworm` | `sha256:64232e656c058f4468e8d024e990acff04f0fd5a5c0a88a574dc37773d7325c9` |
| `gcr.io/distroless/cc-debian12:nonroot` | `sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f` |

To re-check one on Pinky: `docker buildx imagetools inspect rust:1.90-slim-bookworm`.
A new digest is a new approval.

### The Python sandbox runtime

The sandbox runs our own CPython 3.15.0 WASI build with `_sqlite3`
(SQLite 3.54.1, wasi-sdk 33; approvals B2 option b and B3), made by
`deploy/python-wasi.Dockerfile`. To rebuild it on Pinky and install the tree
in `third_party/python-wasi/runtime/` (gitignored) on the Mac:

```sh
scripts/build-python-wasi.sh
```

The script streams the Dockerfile and the source lines of
`third_party/python-wasi/VERSIONS.txt` to Pinky, builds
`python-wasi-build:3.15.0` with the classic builder, and streams the tree
back with one `docker run --rm`. Every download is checked against its
recorded SHA-256 in the build, and the built `python.wasm` against
`build_wasm_size` and `build_wasm_sha256`; on any mismatch nothing is
installed. A build that differs is a new artefact: record it in
`VERSIONS.txt` on purpose. Pinky keeps only the image and its build cache.

| Image | Digest |
|---|---|
| `debian:bookworm-slim` (Pinky's `debian:12-slim`) | `sha256:67b30a61dc87758f0caf819646104f29ecbda97d920aaf5edc834128ac8493d3` |

`scripts/fetch-python-wasi.sh` installs the interim test runtime (no
`_sqlite3`, never shipped); it won't replace our own build. The tests accept
it only with `TRAINER_SANDBOX_INTERIM=1`, and then every test that needs
`_sqlite3` fails.

## Run

`compose.yml` is the stack, written by `deploy/render-compose.sh` (see
"Sizing the sandbox"; don't edit its sandbox lines by hand):
`restart: unless-stopped`, `init: true` (so `docker stop` takes about a
second, not the 10 s grace), the host data directory
`/mnt/docker-data/data/trainer` (owned `1000:1000`, mode 750) on `/data`,
one scratch tmpfs per sandbox slot, `mem_limit` and `cpus: "6"`, and the
public origins learners reach it by. It holds no secrets.

Make the first admin inside the container (the password is typed, never
stored in the stack):

```sh
docker exec -it trainer /trainer serve --data-dir /data --create-admin alex
```

## Sizing the sandbox

Capacity is one number: the sandbox slots, the runs that can go at once.
A check or Run waits up to 10 s for a slot, then gets "The server is busy"
(503). Each slot needs its own size-capped tmpfs at `/sandbox/<i>` (the
kernel caps each run's files), and the server refuses to start unless the
mounts are exactly `/sandbox/0` … `/sandbox/<N-1>`.

To change it, set the number and render the stack, then deploy the result:

```sh
TRAINER_SANDBOX_SLOTS=8 deploy/render-compose.sh
```

The script writes `compose.yml` with one tmpfs line per slot
(`/sandbox/<i>:size=24m,mode=0700,uid=1000,gid=1000`), `--sandbox-slots N`
and the `mem_limit` below. It is idempotent, and `tests/deploy_compose.rs`
fails if the committed `compose.yml` isn't its output for 4 slots. Two more
settings, rarely changed, default to today's values:
`TRAINER_SANDBOX_SLOT_MEMORY_MB` (256, each run's memory) and
`TRAINER_SANDBOX_SLOT_SCRATCH_MB` (24, each slot's tmpfs; a run may write
8 MiB less). The server reads the same three names from its environment
when the flags (`--sandbox-slots`, `--sandbox-slot-memory-mb`,
`--sandbox-slot-scratch-mb`) are absent.

`mem_limit` = N × (slot memory + slot scratch) + 384 MiB. The tmpfs pages
count against the container's memory, so the scratch is in the sum. The
384 MiB baseline is the server itself, measured on Pinky on 2026-10-19
(Plan 2c Task 9): 244 MiB at its start-up peak (compiling `python.wasm`)
and at most 281 MiB through a 60-learner class, plus headroom for the host
side of each run.

| Slots | `mem_limit` | tmpfs lines |
|---|---|---|
| 4 (deployed) | `1504m` | `/sandbox/0` … `/sandbox/3` |
| 8 | `2624m` | `/sandbox/0` … `/sandbox/7` |
| 12 | `3744m` | `/sandbox/0` … `/sandbox/11` |

Watch the run log to decide: each run's line ends `ms <total> wait <queue>
outcome <how>`. A rising `wait`, or `outcome busy` lines, mean learners are
queueing for slots; more slots need more CPU as well as memory (`cpus`).
The measured class numbers are in the Plan 2c Task 9 report.

## Health

The image's `HEALTHCHECK` runs `/trainer healthcheck`, which asks
`http://127.0.0.1:8747/healthz` and exits 0 only on 200 with `"ok": true`
(the database answers, `/data` is writable, and the sandbox's last self-test,
run at start and every 5 minutes, passed within the last 11 minutes). There
is no shell or curl in the image, so `docker exec trainer ls` fails by
design.

At start-up `serve` also refuses a runtime that isn't the one this build
records (`python.wasm` by its SHA-256, `lib/` by its manifest digest), a
missing or wrongly sized slot tmpfs, and a slot count that doesn't match the
mounts, each with the reason on standard error.

To check every bundled lesson in the image's own sandbox:

```sh
docker exec trainer /trainer validate --sandbox --sandbox-runtime /app/python /app/modules/case-0 /app/modules/case-1 /app/modules/foundations /app/modules/neovim-config /app/modules/python /app/modules/shell /app/modules/sql /app/modules/vim
```

## Licences

The runtime's licence texts are in the image at `/app/licences/`: CPython
(PSF-2.0), SQLite (public domain), and wasi-libc (`wasi-libc/`, linked into
`python.wasm`), as recorded in `third_party/python-wasi/VERSIONS.txt`.

## Backup and restore

Never copy a live `progress.db` and its `-wal` file by hand. Take an online
backup while the server runs:

```sh
docker exec trainer /trainer backup --data-dir /data --to /data/backups/progress-$(date +%F).db
```

It creates `/data/backups/` (0750) if missing, copies with SQLite's online
backup, writes the copy owner-only (it holds password and token hashes),
checks it with `PRAGMA integrity_check`, and exits non-zero on any failure.

To restore, stop the container, put the backup in place as `progress.db`
(removing any `progress.db-wal` and `progress.db-shm`), keep it owned by
`1000:1000`, and start the container again. The restored file becomes
0600 on first start (the server tightens it, and its `-wal` and `-shm`).
