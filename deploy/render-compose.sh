#!/usr/bin/env bash
# Writes deploy/compose.yml for a sandbox of TRAINER_SANDBOX_SLOTS slots:
# one scratch tmpfs per slot, the matching `--sandbox-slots`, and a
# `mem_limit` from the sizing formula in deploy/README.md ("Sizing the
# sandbox"). Change the number, run this, deploy the result:
#
#   TRAINER_PUBLIC_ORIGINS=https://trainer.example.org TRAINER_SANDBOX_SLOTS=8 deploy/render-compose.sh
#
# TRAINER_SANDBOX_SLOTS defaults to 8. TRAINER_CPUS (default 2) is the
# container's `cpus` limit: Docker refuses a value above the host's CPU count.
# Optional: TRAINER_SANDBOX_SLOT_MEMORY_MB (default 256),
# TRAINER_SANDBOX_SLOT_SCRATCH_MB (default 24), TRAINER_SANDBOX_MEM_LIMIT
# (a floor for mem_limit, default 3g, chosen for 8 slots: the rendered
# mem_limit is the larger of it and the formula)
# and TRAINER_IMAGE (default: the image compose.yml names now).
# TRAINER_PUBLIC_ORIGINS: the origins the server answers on, space-separated
# (each becomes a `--public-origin`). It is required: unset or empty, the
# script stops, because a stack with the wrong origin refuses every real
# request. TRAINER_TRUSTED_PROXY: the reverse proxy's
# address as the server sees it, such as 172.18.0.1/32 (becomes
# `--trusted-proxy`); unset, no proxy is trusted. `--stdout` prints the file
# instead of writing it. Same input, same output: running it twice changes
# nothing. compose.yml is generated: change this script or its inputs,
# never the file.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
compose="$here/compose.yml"

die() {
    echo "render-compose: $*" >&2
    exit 1
}

# The server's own memory, measured on the build host (2026-10-19):
# 226-244 MiB at its start-up peak (compiling python.wasm), at most 281 MiB
# through a 60-learner class and 358 MiB held after a worst-case fill,
# rounded up. See deploy/README.md.
baseline_mb=384
# Each busy slot's cost beyond its run memory and tmpfs: the host side of a
# run (its 1 MiB stdout and stderr caps, the response, wasmtime's own
# structures). Measured at about 8 MiB a slot with every slot at its memory
# limit, a full tmpfs and full output at once (fix round 1); doubled.
overhead_mb=16

stdout=false
case "${1:-}" in
"") ;;
--stdout) stdout=true ;;
*) die "usage: TRAINER_PUBLIC_ORIGINS="https://..." [TRAINER_SANDBOX_SLOTS=N] $0 [--stdout]" ;;
esac

# A positive number, whole or with a decimal part, such as 2 or 0.5.
cpus_value() {
    local value=$1
    [[ $value =~ ^[0-9]{1,3}(\.[0-9]{1,2})?$ ]] || die "TRAINER_CPUS is \"$value\", not a positive number such as 2 or 0.5"
    [[ $value =~ ^[0.]*$ ]] && die "TRAINER_CPUS is \"$value\"; it must be above 0"
    echo "$value"
}

# The same bounds `trainer serve` enforces.
number() {
    local name=$1 value=$2 lo=$3 hi=$4
    # At most 4 digits before any arithmetic, so a huge number can't wrap.
    [[ $value =~ ^[0-9]{1,4}$ ]] || die "$name is \"$value\", not a whole number from $lo to $hi"
    ((10#$value >= lo && 10#$value <= hi)) || die "$name is $value; it must be from $lo to $hi"
    echo $((10#$value))
}
slots=$(number TRAINER_SANDBOX_SLOTS "${TRAINER_SANDBOX_SLOTS:-8}" 1 64)
memory_mb=$(number TRAINER_SANDBOX_SLOT_MEMORY_MB "${TRAINER_SANDBOX_SLOT_MEMORY_MB:-256}" 64 4096)
scratch_mb=$(number TRAINER_SANDBOX_SLOT_SCRATCH_MB "${TRAINER_SANDBOX_SLOT_SCRATCH_MB:-24}" 16 1024)

cpus=$(cpus_value "${TRAINER_CPUS:-2}")

image=${TRAINER_IMAGE:-}
if [ -z "$image" ]; then
    [ -f "$compose" ] || die "no $compose to read the image from: set TRAINER_IMAGE"
    image=$(sed -n 's/^    image: //p' "$compose")
    [ -n "$image" ] || die "$compose names no image: set TRAINER_IMAGE"
fi
# Only a plain image reference goes into the YAML.
[[ $image =~ ^[a-z0-9._/-]+:[A-Za-z0-9._-]+$ ]] || die "TRAINER_IMAGE is \"$image\", not an image name:tag"

# Origins: whitespace-separated, each a plain http(s) origin, so nothing
# else can reach the YAML.
origins=${TRAINER_PUBLIC_ORIGINS:-}
[ -n "${origins//[[:space:]]/}" ] || die "TRAINER_PUBLIC_ORIGINS is not set: give the origins the server answers on, space-separated, such as https://trainer.example.org (a stack with the wrong origin refuses every real request)"
origin_re='^https?://[][A-Za-z0-9._:-]+$'
set -f # the origins are split on spaces, never globbed ("[" is legal in an IPv6 origin)
for o in $origins; do
    [[ $o =~ $origin_re ]] || die "TRAINER_PUBLIC_ORIGINS has \"$o\", not an origin such as https://trainer.example.org"
done
proxy=${TRAINER_TRUSTED_PROXY:-}
if [ -n "$proxy" ]; then
    [[ $proxy =~ ^[0-9A-Fa-f.:]+(/[0-9]{1,3})?$ ]] || die "TRAINER_TRUSTED_PROXY is \"$proxy\", not an address or CIDR such as 172.18.0.1/32"
fi

floor=${TRAINER_SANDBOX_MEM_LIMIT:-3g}
[[ $floor =~ ^([0-9]{1,6})([mg]?)$ ]] || die "TRAINER_SANDBOX_MEM_LIMIT is \"$floor\", not a size such as 2g or 2048m"
floor_mb=$((10#${BASH_REMATCH[1]}))
[ "${BASH_REMATCH[2]}" = g ] && floor_mb=$((floor_mb * 1024))

# Each slot's run memory, its tmpfs (tmpfs pages count against the
# container's memory) and its host-side overhead, plus the server itself;
# never below the floor.
formula_mb=$((slots * (memory_mb + scratch_mb + overhead_mb) + baseline_mb))
if ((formula_mb > floor_mb)); then
    mem_limit=${formula_mb}m
    mem_why="$slots slots × ($memory_mb MiB of run memory + a $scratch_mb MiB tmpfs + $overhead_mb MiB overhead) + $baseline_mb MiB for the server"
else
    mem_limit=$floor
    mem_why="The floor TRAINER_SANDBOX_MEM_LIMIT=$floor; the formula gives ${formula_mb} MiB ($slots slots × ($memory_mb + $scratch_mb + $overhead_mb) + $baseline_mb)"
fi

render() {
    cat <<EOF
# The trainer server. No secrets here: the admin account is made
# with \`--create-admin\` inside the container, and everything else is flags.
#
# Written by deploy/render-compose.sh for TRAINER_SANDBOX_SLOTS=$slots
# (TRAINER_SANDBOX_SLOT_MEMORY_MB=$memory_mb, TRAINER_SANDBOX_SLOT_SCRATCH_MB=$scratch_mb).
# Generated: don't edit this file. Change render-compose.sh or its inputs
# and run it again (deploy/README.md, "Sizing the sandbox").
services:
  trainer:
    # Built on the Docker host from a commit (\`trainer-local:<date>-<short commit>\`);
    # see deploy/README.md. Rolling back is not a tag swap: an older image
    # may not know this file's flags. Put back the previous image and its
    # compose together (deploy/compose.prev.yml; deploy/README.md, "Rollback").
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
    # $mem_why.
    mem_limit: $mem_limit
    cpus: "$cpus"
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
EOF
    for o in $origins; do
        echo "      - --public-origin"
        echo "      - $o"
    done
    if [ -n "$proxy" ]; then
        echo "      # The reverse proxy's address as the trainer sees it (TRAINER_TRUSTED_PROXY)."
        echo "      - --trusted-proxy"
        echo "      - $proxy"
    else
        echo "      # TRAINER_TRUSTED_PROXY was not set: no reverse proxy is trusted."
    fi
    cat <<EOF
      # "Get the app": the packages for this server's version, in
      # /data/downloads/<version>/ with their SHA256SUMS (deploy/README.md).
      - --downloads-dir
      - /data/downloads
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
    echo "render-compose: wrote $compose ($slots slots, mem_limit $mem_limit)"
fi
