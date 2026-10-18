# The shared training server (no learner code runs in it).
# Build on Pinky from a clean checkout, streamed over ssh:
#   git archive --format=tar HEAD | ssh alex@192.168.1.22 "docker build -t trainer-local:$(date +%F) -"
# Base images are pinned by digest (approval A5, 2026-10-18); see deploy/README.md.

FROM rust:1.90-slim-bookworm@sha256:64232e656c058f4468e8d024e990acff04f0fd5a5c0a88a574dc37773d7325c9 AS build
WORKDIR /src
COPY . .
# The server role only: the PTY, Run and command checks are compiled out.
# No BuildKit cache mount: Pinky's Docker has no buildx, so the classic builder runs this.
RUN cargo build --release --locked --no-default-features \
    && mkdir /data

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
COPY --from=build /src/target/release/trainer /trainer
# Root-owned, so the server (uid 1000) can read the modules but not change them.
COPY modules /app/modules
# A new named volume mounted here inherits 1000:1000.
COPY --from=build --chown=1000:1000 /data /data
USER 1000:1000
EXPOSE 8747
# No shell or curl in distroless: the binary probes /healthz itself.
HEALTHCHECK --interval=30s --timeout=5s --retries=3 CMD ["/trainer","healthcheck"]
ENTRYPOINT ["/trainer","serve","--data-dir","/data","--modules","/app/modules","--bind","0.0.0.0:8747"]
