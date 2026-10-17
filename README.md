# offline-course

A browser-first training framework. Self-contained modules slot in, and one Rust binary (`trainer`) serves them. Lessons are checked automatically: answers, files, SQL, commands, and multi-step criteria. Each lesson gets an embedded editor, terminal or Neovim. Phase 1 is the local app. The server role, sync and login come later.

Bundled modules: `python` (14 lessons) and `vim` (11 lessons).

Every lesson follows the lesson standard in design §3.7 ("Lesson standard"): a `## Concept` section that assumes no knowledge beyond earlier lessons, a worked `## Example`, a `## Try it` task, an optional `## Hint`, and a `## Check` that says in plain words what is checked. The loader rejects a lesson that is missing a required heading. Ideas that aren't specific to the tool get their own short concept lesson first, checked by predicting a result.

Editor lessons can declare a Run command in their front matter (`[run] cmd = ["python3", "main.py"]`, optional `timeout_secs`). The lesson then shows a **Run** button that saves the file, runs the command in the learner's working copy and shows its output. Run is practice: it records no progress.

Learners never see the `## Check` section; it is for authors and reviewers. `## Hint` sits behind a **Hint** button. After a failed Check, a **Show answer** button asks for confirmation and then shows the solution read-only, without touching the learner's work. Revealing is recorded as a `revealed` progress event.

## Quickstart

Needs Rust (stable). The bundled modules need `python3` and `nvim` on `PATH`.

```sh
cargo run -- local --open
```

This serves `./modules` at <http://127.0.0.1:4747> and opens the browser. Progress and working copies are stored in `~/.offline-course`. Flags: `--port`, `--modules <dir>`, `--data-dir <dir>`, `--watch` (reload modules from disk when they change, so edits and new lessons appear on a browser refresh without a restart; progress is kept).

Check that a module is well-formed. Every starter must fail its check and every solution must pass:

```sh
cargo run -- validate modules/python modules/vim
```

Author preview: add `?preview=1` to a lesson route, e.g. `#/l/python/hello?preview=1`. This shows a button that runs the lesson's check against its stored solution.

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
