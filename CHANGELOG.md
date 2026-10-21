# Changelog

All notable changes to Trainersaurus are recorded here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Event mode for facilitators: team events with QR table cards, a gate, hints, accusations, scoring by solve order with a first-or-fastest bonus mode, frozen final boards and auto-close (Plan 2d).
- Event test mode: run a course under the full event setup with results hidden from members, and delete test events afterwards (Plan 2d.1).
- Course management on the server (Plan 2e):
  - import by zip upload or from a GitHub repo, with write-only tokens for private repos;
  - versions with activate and roll back;
  - a daily update check with Update and Update all, and an optional Kuma push;
  - visibility rules, standing groups, assignments with due dates and an in-app reminder;
  - a starter module and schema reference;
  - management screens for phone and tablet;
  - delivery of imported courses to paired local apps.
- `trainer pack` builds a course library package from course folders (Plan 2e.1).

### Changed

- The server image ships with no courses. A clean install starts empty, and courses are imported (Plan 2e.1).
