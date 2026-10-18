# Deploying the trainer server

The image runs `trainer serve` (the server role, built with
`--no-default-features`, so no learner code can run in it) as uid 1000 on
port 8747, with its data in `/data` and the repo's `modules/` read-only in
`/app/modules`.

## Build

On Pinky, from a clean checkout streamed over ssh, so nothing is left on the
host but the image:

```sh
git archive --format=tar HEAD | ssh alex@192.168.1.22 "docker build -t trainer-local:$(date +%F) -"
```

Only committed files are built. Bump the tag in `compose.yml` to match.
The Dockerfile needs no BuildKit features (Pinky's Docker has no buildx), so
the classic builder runs it; `DOCKER_BUILDKIT=1` is not needed.

### Base images

Both are pinned by digest (approval A5, 2026-10-18). Each digest is the
multi-platform index, read from the registry's `Docker-Content-Digest` header:

| Image | Digest |
|---|---|
| `rust:1.90-slim-bookworm` | `sha256:64232e656c058f4468e8d024e990acff04f0fd5a5c0a88a574dc37773d7325c9` |
| `gcr.io/distroless/cc-debian12:nonroot` | `sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f` |

To re-check one on Pinky: `docker buildx imagetools inspect rust:1.90-slim-bookworm`.
A new digest is a new approval.

## Run

`compose.yml` is the stack: `restart: unless-stopped`, `init: true` (so
`docker stop` takes about a second, not the 10 s grace), the host data
directory `/mnt/docker-data/data/trainer` (owned `1000:1000`, mode 750) on
`/data`, and the public origins learners reach it by. It holds no secrets.

Make the first admin inside the container (the password is typed, never
stored in the stack):

```sh
docker exec -it trainer /trainer serve --data-dir /data --create-admin alex
```

## Health

The image's `HEALTHCHECK` runs `/trainer healthcheck`, which asks
`http://127.0.0.1:8747/healthz` and exits 0 only on 200 with `"ok": true`
(the database answers and `/data` is writable). There is no shell or curl in
the image, so `docker exec trainer ls` fails by design.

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
