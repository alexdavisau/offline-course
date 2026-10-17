# offline-course

A browser-first training framework. Self-contained modules slot in, and one Rust binary (`trainer`) serves them. Lessons are checked automatically: answers, files, SQL, commands, and multi-step criteria. Each lesson gets an embedded editor, terminal or Neovim. Phase 1 is the local app. The server role, sync and login come later.

Bundled modules: `python` (5 lessons) and `vim` (6 lessons).

## Quickstart

Needs Rust (stable). The bundled modules need `python3` and `nvim` on `PATH`.

```sh
cargo run -- local --open
```

This serves `./modules` at <http://127.0.0.1:4747> and opens the browser. Progress and working copies are stored in `~/.offline-course`. Flags: `--port`, `--modules <dir>`, `--data-dir <dir>`.

Check that a module is well-formed. Every starter must fail its check and every solution must pass:

```sh
cargo run -- validate modules/python modules/vim
```

Author preview: add `?preview=1` to a lesson route, e.g. `#/l/python/01-hello?preview=1`. This shows a button that runs the lesson's check against its stored solution.

## Module layout

```
modules/<id>/
  module.toml                 id, version, title, kind, summary, requires
  NN-chapter/_chapter.md
  NN-chapter/NN-lesson/lesson.md   +++ TOML front matter +++ then markdown
  solutions/NN-chapter/NN-lesson/  files overlaid on the starter (answer.txt for answer lessons)
  _lib/                       shared helpers (dirs starting _ or . are not chapters)
```

The full format and check types are in the design doc in the Nexus, `12_Personal_Projects/Offline_Course/Framework_Design.md`. The build plan is `Plan_1a_Local_Core.md`, in the same folder. `docs/SPEC.md` is the earlier v2 spec and has been superseded.

## Development

```sh
cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```
