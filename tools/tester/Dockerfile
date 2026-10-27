# The course tester in a container, for the nightly run on Pinky
# (nightly/compose.yml, nightly/run-nightly.sh). Build with the repo root as
# the context:
#   docker build -f tools/tester/Dockerfile --build-arg TRAINER_IMAGE=trainer-local:<tag> .
# TRAINER_IMAGE is the trainer image under test: its binary packs the courses
# here, and the same image serves them in the trainer service.
# Only two images: the local trainer image and Playwright's, whose chromium
# matches the pinned npm playwright (1.64.0). No browser download.
ARG TRAINER_IMAGE
FROM ${TRAINER_IMAGE} AS trainer

FROM mcr.microsoft.com/playwright:v1.64.0-noble
# run-nightly.sh prunes superseded images by this label, and no others.
LABEL org.offline-course.role=nightly-tester
COPY --from=trainer /trainer /usr/local/bin/trainer
WORKDIR /app/tools/tester
# The lockfile only, and no install scripts.
COPY tools/tester/package.json tools/tester/package-lock.json ./
RUN PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 npm ci --ignore-scripts --no-audit --no-fund
COPY modules /app/modules
COPY tools/tester /app/tools/tester
# The init service writes the scratch server's data as the trainer's user:
# a new named volume mounted here inherits 1000:1000.
RUN mkdir /data && chown 1000:1000 /data
# There is no .git in the image: the summary's commit comes from here.
ARG TESTER_COMMIT=
ENV TESTER_COMMIT=${TESTER_COMMIT} TRAINER_BIN=/usr/local/bin/trainer PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1
USER pwuser
ENTRYPOINT ["node", "/app/tools/tester/run.mjs"]
