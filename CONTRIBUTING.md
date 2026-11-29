# Contributing to Trainersaurus

Thanks for helping out! Every bit of feedback counts.

## Where feedback goes

- **GitHub Discussions** is the place for questions, ideas and general feedback: [start a discussion](https://github.com/alexdavisau/offline-course/discussions). A quick comment is just as welcome as a detailed write-up.
- **GitHub issues** work too: [open an issue](https://github.com/alexdavisau/offline-course/issues/new/choose) with the bug, idea or question form.

Security problems are different: never post them in public. See [SECURITY.md](SECURITY.md).

## Code and course changes

Pull requests are welcome. For anything bigger than a small fix, open an issue or a discussion first so we can agree the approach before you spend time on it.

- Build and test: the tests need the Python sandbox runtime, so run `scripts/build-python-wasi-ci.sh` first (needs Docker), or set `TRAINER_PYTHON_WASI` to a runtime you have. Then `cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check`.
- Courses: follow [docs/AUTHORING.md](docs/AUTHORING.md), and run `cargo run -- validate modules/<course>` before you open the pull request.
- Add a line under "Unreleased" in [CHANGELOG.md](CHANGELOG.md).
- Contributions are released under the project's [0BSD licence](LICENSE).

Everyone is expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
