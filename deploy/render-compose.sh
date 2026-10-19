#!/usr/bin/env bash
# Writes deploy/compose.yml for a sandbox of TRAINER_SANDBOX_SLOTS slots:
# one scratch tmpfs per slot, the matching `--sandbox-slots`, and a
# `mem_limit` from the sizing formula in deploy/README.md ("Sizing the
# sandbox"). Change the number, run this, deploy the result:
#
#   TRAINER_SANDBOX_SLOTS=8 deploy/render-compose.sh
#
# Optional: TRAINER_SANDBOX_SLOT_MEMORY_MB (default 256),
# TRAINER_SANDBOX_SLOT_SCRATCH_MB (default 24), TRAINER_IMAGE (default: the
# image compose.yml names now). `--stdout` prints the file instead of
# writing it. Same input, same output: running it twice changes nothing.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
compose="$here/compose.yml"

die() {
    echo "render-compose: $*" >&2
    exit 1
}

# The server's own memory, measured on Pinky (Plan 2c Task 9, 2026-10-19):
# 244 MiB at its start-up peak (compiling python.wasm) and at most 281 MiB
# through a 60-learner class, plus headroom for the host side of each run
# (output buffers, wasmtime's own structures). See deploy/README.md.
baseline_mb=384

stdout=false
case "${1:-}" in
"") ;;
--stdout) stdout=true ;;
*) die "usage: [TRAINER_SANDBOX_SLOTS=N] $0 [--stdout]" ;;
esac

# The same bounds `trainer serve` enforces.
number() {
    local name=$1 value=$2 lo=$3 hi=$4
    [[ $value =~ ^[0-9]+$ ]] || die "$name is \"$value\", not a whole number"
    ((10#$value >= lo && 10#$value <= hi)) || die "$name is $value; it must be from $lo to $hi"
    echo $((10#$value))
}
slots=$(number TRAINER_SANDBOX_SLOTS "${TRAINER_SANDBOX_SLOTS:-4}" 1 64)
memory_mb=$(number TRAINER_SANDBOX_SLOT_MEMORY_MB "${TRAINER_SANDBOX_SLOT_MEMORY_MB:-256}" 64 4096)
scratch_mb=$(number TRAINER_SANDBOX_SLOT_SCRATCH_MB "${TRAINER_SANDBOX_SLOT_SCRATCH_MB:-24}" 16 1024)

image=${TRAINER_IMAGE:-}
if [ -z "$image" ]; then
    [ -f "$compose" ] || die "no $compose to read the image from: set TRAINER_IMAGE"
    image=$(sed -n 's/^    image: //p' "$compose")
    [ -n "$image" ] || die "$compose names no image: set TRAINER_IMAGE"
fi

# Each slot's run memory and its tmpfs (tmpfs pages count against the
# container's memory), plus the server itself.
mem_limit_mb=$((slots * (memory_mb + scratch_mb) + baseline_mb))

render() {
    cat <<EOF
# The trainer server on Pinky. No secrets here: the admin account is made
# with \`--create-admin\` inside the container, and everything else is flags.
#
# Written by deploy/render-compose.sh for TRAINER_SANDBOX_SLOTS=$slots
# (TRAINER_SANDBOX_SLOT_MEMORY_MB=$memory_mb, TRAINER_SANDBOX_SLOT_SCRATCH_MB=$scratch_mb).
# Don't edit the sandbox lines by hand: change the number and run it again
# (deploy/README.md, "Sizing the sandbox").
services:
  trainer:
    # Built on Pinky from a commit (\`trainer-local:<date>-<short commit>\`);
    # see deploy/README.md. Keep the previous tag for rollback.
    image: $image
    container_name: trainer
    restart: unless-stopped
    # Docker's bundled init (tini) is PID 1 and forwards SIGTERM, so a stop
    # or redeploy ends \`trainer\` at once instead of waiting out the grace
    # period and killing it. Nothing to pull or install.
    init: true
    stop_grace_period: 15s
    ports:
      - "8747:8747"
    user: "1000:1000"
    # $slots slots × ($memory_mb MiB of run memory + a $scratch_mb MiB tmpfs) + $baseline_mb MiB for the server.
    mem_limit: ${mem_limit_mb}m
    cpus: "6"
    environment:
      - TZ=Australia/Sydney
    volumes:
      - /mnt/docker-data/data/trainer:/data
    # The sandbox's scratch: its own size-capped tmpfs per slot, so the
    # kernel caps each run's files (the server checks them at start-up).
    tmpfs:
EOF
    for ((i = 0; i < slots; i++)); do
        echo "      - /sandbox/$i:size=${scratch_mb}m,mode=0700,uid=1000,gid=1000"
    done
    cat <<EOF
    # Appended to the image's \`serve\` entrypoint (which already passes
    # \`--sandbox-runtime /app/python --sandbox-scratch /sandbox\`).
    command:
      - --public-origin
      - http://192.168.1.22:8747
      - --public-origin
      - http://pinky.local:8747
      - --public-origin
      - https://trainer.herpaderpa.cc
      # The tunnel's peer as the trainer sees it, measured 2026-10-18 (a Docker
      # bridge gateway; see trainer.md for the caveat).
      - --trusted-proxy
      - 192.168.80.1/32
      - --sandbox-slots
      - "$slots"
      - --sandbox-slot-memory-mb
      - "$memory_mb"
      - --sandbox-slot-scratch-mb
      - "$scratch_mb"
EOF
}

if $stdout; then
    render
else
    tmp=$(mktemp "$compose.XXXXXX")
    trap 'rm -f "$tmp"' EXIT
    render >"$tmp"
    chmod 644 "$tmp"
    mv "$tmp" "$compose"
    trap - EXIT
    echo "render-compose: wrote $compose ($slots slots, mem_limit ${mem_limit_mb}m)"
fi
