# The shared training server. Learners' Python and SQL run on it only inside
# its WebAssembly sandbox; the PTY, Run commands and command checks are
# compiled out, so no learner code reaches the host's shell.
#
# Build on the Docker host from a commit, streamed over ssh, with the classic builder:
#   git archive --format=tar <commit> | ssh <build-host> "docker build -t trainer-local:<YYYY-MM-DD>-<short commit> -"
# The Python runtime comes from the local image python-wasi-build:3.15.0
# (scripts/build-python-wasi.sh), which must already be on the host.
# Base images are pinned by digest, so a rebuild can't pull in a changed image;
# see deploy/README.md.

FROM python-wasi-build:3.15.0 AS pywasi

FROM rust:1.90-slim-bookworm@sha256:64232e656c058f4468e8d024e990acff04f0fd5a5c0a88a574dc37773d7325c9 AS build
WORKDIR /src
COPY . .
# The runtime must be the one VERSIONS.txt records: python.wasm by its
# SHA-256, lib/ by its manifest digest. `trainer serve` checks both again
# at start-up.
COPY --from=pywasi /out/python /runtime/python
RUN set -eu; \
    v=third_party/python-wasi/VERSIONS.txt; \
    wasm=$(sed -n 's/^build_wasm_sha256: //p' "$v"); \
    lib=$(sed -n 's/^build_stdlib_sha256: //p' "$v"); \
    [ -n "$wasm" ] && [ -n "$lib" ] || { echo "VERSIONS.txt records no build_wasm_sha256 or build_stdlib_sha256" >&2; exit 1; }; \
    echo "$wasm  /runtime/python/python.wasm" | sha256sum -c -; \
    got=$(cd /runtime/python/lib && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum | cut -d' ' -f1); \
    [ "$got" = "$lib" ] || { echo "the runtime's lib/ has digest $got; VERSIONS.txt records $lib" >&2; exit 1; }; \
    odd=$(find /runtime/python/lib ! -type f ! -type d); \
    [ -z "$odd" ] || { echo "the runtime's lib/ holds more than plain files and folders: $odd" >&2; exit 1; }; \
    chmod -R a+rX,go-w /runtime
# The server role with the sandbox: no PTY, Run commands or command checks.
# No BuildKit cache mount: the classic builder (a Docker without buildx) runs this.
RUN cargo build --release --locked --bin trainer --no-default-features --features sandbox \
    && mkdir /data

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
COPY --from=build /src/target/release/trainer /trainer
# The server ships with no courses: they are imported after
# install, by upload or from a GitHub source, into /data/courses.
# `trainer pack` makes a package of module folders. The runtime is
# root-owned, so the server (uid 1000) can read it but not change it.
COPY --from=build /runtime/python /app/python
# The runtime's licences: CPython (PSF-2.0), SQLite (public domain) and
# wasi-libc, which python.wasm links statically.
COPY third_party/python-wasi/LICENSE-CPython.txt third_party/python-wasi/LICENSE-SQLite.txt /app/licences/
COPY third_party/python-wasi/wasi-libc /app/licences/wasi-libc
# A new named volume mounted here inherits 1000:1000.
COPY --from=build --chown=1000:1000 /data /data
USER 1000:1000
EXPOSE 8747
# No shell or curl in distroless: the binary probes /healthz itself.
HEALTHCHECK --interval=30s --timeout=5s --retries=3 CMD ["/trainer","healthcheck"]
# The sandbox's scratch is one size-capped tmpfs per slot at /sandbox/0 …
# /sandbox/<N-1> (deploy/compose.yml, written by deploy/render-compose.sh).
# Without them the server refuses to start, saying what to mount.
ENTRYPOINT ["/trainer","serve","--data-dir","/data","--bind","0.0.0.0:8747","--sandbox-runtime","/app/python","--sandbox-scratch","/sandbox"]
