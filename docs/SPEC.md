# Offline Backend Practice Course — Build Spec (v2, researched)

Purpose: an original, fully offline practice course that follows the public Boot.dev
backend path order with vim/neovim chapters woven in, then SQL and Rust tracks in the same
framework. Nothing here copies Boot.dev content; lesson text, exercises and tests are
written from scratch. Chapter *topics* mirror the publicly listed chapter names.

Hand this file to Claude Code: "Build the project described in OFFLINE_COURSE_SPEC.md,
starting with Phase 1." Work through phases in order; the Phase 4 test-suite must pass
before any phase is called done.

---

## 0. Research notes (why the plan looks like this)

- Boot.dev "Learn Python for Beginners" chapters (Oct 2026): Introduction, Variables,
  Functions, Scope, Testing and Debugging, Computing, Comparisons, Loops, Lists,
  Dictionaries, Sets, Errors, Type Hints, Practice, Quiz. Our Python chapters follow this.
- Boot.dev "Learn SQL" chapters: Introduction, Tables, Constraints, CRUD, Basic Queries,
  Structuring, Aggregations, Subqueries, Normalization, Joins, Performance. It runs on
  SQLite. Python's standard-library `sqlite3` means SQL lessons need no install.
- Rust: Rustlings (official, offline once installed via `cargo install rustlings --locked`
  then `rustlings init`) already covers syntax drills in this order: intro, variables,
  functions, if, primitive_types, vecs, move_semantics, structs, enums, strings, modules,
  hashmaps, options, error_handling, generics, traits, lifetimes, tests, iterators,
  smart_pointers, threads, macros, clippy, conversions. The Rust Book is offline via
  `rustup doc --book`. Our Rust chapters therefore (a) point to the matching Rustlings
  set and Book chapter, and (b) add *applied* exercises (small programs with tests), not
  more syntax drills. Checker uses `cargo test --offline`; std-only, no crates.
- Neovim: 0.11+ configures LSP with `vim.lsp.config()` / `vim.lsp.enable()`;
  nvim-lspconfig master requires 0.11.3+ and `require('lspconfig')` is deprecated.
  lazy.nvim's documented bootstrap block is used verbatim. Neovim ships `vimtutor`
  (`:Tutor`) offline — our first vim lesson sends the learner there.
- Offline reference commands worth teaching: `python -m pydoc <name>`, `:help <topic>`
  in Neovim, `rustup doc`, `sqlite3` CLI `.help`.

---

## 1. Requirements

- Core (Python + vim + SQL tracks) runs with only Python 3.10+ and Neovim 0.10+
  installed. No pip packages. No network.
- Rust track additionally needs rustup/cargo (one online install), nothing else.
- Works on Linux, macOS, Windows (WSL recommended; native Windows must still work for
  Python and SQL lessons).
- One folder (`offline-course/`), safe to copy between machines.
- Every lesson auto-checkable offline, including vim lessons.
- Progress stored locally; only `reset` touches learner files.

---

## 2. Folder layout

```
offline-course/
  course.py            # runner, single file, stdlib only
  coursekit.py         # helpers imported by each lesson's check.py
  README.md
  .progress.json       # created on first pass; {"done": ["py01-01", ...]}
  .pristine/           # exact copies of every editable starter, used by `reset`
  tests/
    test_lessons.py    # unittest: starter fails, solution passes, lesson.md well-formed
    solutions/<id>/    # one solution file per lesson
  lessons/
    py01-variables/
      _chapter.md
      01-hello/
        lesson.md
        main.py          # learner edits
        check.py         # def check(d: Path) -> list[str]
    vi01-moving/
      01-tutor/
        lesson.md
        practice.txt     # learner edits in nvim
        check.py
    sq01-tables/
      01-create-table/
        lesson.md
        seed.sql         # builds the starting DB (never edited)
        query.sql        # learner edits
        check.py
    rs01-ownership/
      01-borrow-count/
        lesson.md
        Cargo.toml
        src/main.rs      # learner edits
        src/lib.rs? / tests/   # as needed
        check.py
```

Lesson ID = `<chapter-folder-prefix>-<lesson-number>`, e.g. `py03-02`, `vi02-04`, `sq05-01`,
`rs02-03`. Track prefix: `py` Python, `vi` vim/neovim, `sq` SQL, `rs` Rust. Chapters and
lessons are discovered from folder names (sorted), never hard-coded.

---

## 3. Runner — `course.py`

Stdlib only.

| Command | Behaviour |
|---|---|
| `python course.py list [track]` | Chapters and lessons with `[x]`/`[ ]`, IDs, `>` on current. Optional track filter `py`/`vi`/`sq`/`rs`. |
| `python course.py show [id]` | Prints `lesson.md` as plain text. No id → current lesson. |
| `python course.py check [id]` | Runs `check(lesson_dir)`. Empty list → `PASS`, saved to progress. Else prints failures one per line, exit 1. |
| `python course.py next` | First unfinished lesson (respects track order below). |
| `python course.py reset <id>` | Restores editable files from `.pristine/`, with confirmation. |
| `python course.py progress` | Totals and per-chapter counts. |
| `python course.py open [id]` | Opens the editable file in `$EDITOR` (default `nvim`). |
| `python course.py doctor` | Reports Python version, `nvim --version`, `cargo --version`, `sqlite3` module version, and which tracks are usable. |
| `python course.py --build-pristine` | Dev command, hidden from help. Rebuilds `.pristine/` from current starters. |

Track order for `next`: Python and vim interleaved as listed in §6, then SQL, then Rust.
"Current lesson" = first lesson not in `done`.

Rules:
- `check` never shows a raw traceback; learner code errors become one readable line.
- Learner code runs in a subprocess with a 5 s timeout (Rust: 60 s for compile).
- Exit codes: 0 pass, 1 fail, 2 usage.
- Colours optional; off when not a TTY.

---

## 4. Check API — `coursekit.py`

Each `check.py` exposes `def check(d: Path) -> list[str]`.

```python
load_module(d, "main.py")                       # fresh import; CheckError with friendly msg
run_script(d, "main.py", timeout=5) -> str      # subprocess stdout
expect_equal(actual, expected, label) -> str | None
file_equals(d, "practice.txt", expected) -> str | None     # normalises CRLF, trailing ws
file_contains(d, "init.lua", [needles]) -> list[str]
run_sql(d, "seed.sql", "query.sql") -> list[tuple]        # fresh in-memory sqlite3 each time
sql_rows_equal(rows, expected, ordered=False) -> str | None
cargo_test(d, timeout=60) -> str | None         # runs `cargo test --offline -q`, returns failure text
```

Failure messages are for the learner, e.g. `add(2, 3) returned 6, expected 5`,
`practice.txt line 3 should be "banana" but is "bananas"`,
`query returned 4 rows, expected 3 — did you forget the WHERE clause?`

---

## 5. Lesson file format — `lesson.md`

```
# <Title>

<2–6 short paragraphs. One idea per lesson. One worked example.>

## Assignment
<Exactly what to do; numbered if more than one step.>

## Check
python course.py check <id>
```

Vim lessons add a key table and end with the `:wq` reminder and `reset` reminder.
Rust lessons add the matching Rustlings exercise set and Book chapter.
Aim for ~5 minutes per lesson.

---

## 6. Curriculum — Phase 1–3 (Python + vim)

Vim chapters sit after Python chapters 1, 3, 6 and 10 so the editor is in daily use.

### py01 — Variables (Boot.dev ch 2)
| ID | Title | Learner does | Check |
|---|---|---|---|
| py01-01 | Hello | `print("Hello, world")` | stdout |
| py01-02 | Variables & types | assign `name`, `age`, `height`, `is_student` | import; types + values |
| py01-03 | Arithmetic | `total`, `average`, `remainder`; `//` vs `/` vs `%` | values |
| py01-04 | f-strings | build `summary` from variables | value |
| py01-05 | Reading docs offline | run `python -m pydoc str.upper`; set `answer` to what it returns for "abc" | value |

### vi01 — Moving (vim)
| ID | Title | Keys | Task | Check |
|---|---|---|---|---|
| vi01-01 | vimtutor first | `:Tutor`, `:q`, `:wq` | run vimtutor lessons 1–2, then delete line 3 of practice.txt with `dd` | file == expected |
| vi01-02 | Words | `w b e` | delete 4th word of line 2 with `dw` | file == expected |
| vi01-03 | Lines | `0 ^ $ gg G` | delete first and last lines | file == expected |
| vi01-04 | Find on a line | `f t F ; , D` | `f,D` on line 2 | file == expected |
| vi01-05 | Counts | `3j 5w 2dd` | delete lines 4–6 with `3dd` | file == expected |
| vi01-06 | Help offline | `:help w`, `:help motion.txt` | find the help topic for `}`; add the name of that help tag as a new last line | file == expected |

### py02 — Functions (ch 3)
| py02-01 | Define & call | `area(w, h)` | cases |
| py02-02 | Return early | `sign(n)` | cases |
| py02-03 | Multiple returns | `min_max(nums)` → tuple | cases |
| py02-04 | Default args | `greet(name, punctuation="!")` | cases |
| py02-05 | Print vs return | fix a function that prints instead of returns | cases, `None` check |

### py03 — Scope (ch 4)
| py03-01 | Local vs global | fix a buggy file relying on a global | run; stdout |
| py03-02 | Pass, don't peek | rewrite to take parameters | cases, source must not contain `global` |
| py03-03 | Nested functions | inner helper | cases |

### vi02 — Editing (vim)
| vi02-01 | Insert modes | `i a I A o O` | add header line and trailing line | file == expected |
| vi02-02 | Delete, yank, put | `dd yy p P x` | duplicate line 2, delete line 5 | file == expected |
| vi02-03 | Undo, redo, repeat | `u Ctrl-r .` | three edits, undo one, dot-repeat one | file == expected |
| vi02-04 | Change | `cw cc C r ~` | change "red"→"blue", uppercase a letter | file == expected |
| vi02-05 | Visual mode | `v V Ctrl-v d y >` | indent lines 2–4, delete a block | file == expected |

### py04 — Testing and Debugging (ch 5)
| py04-01 | Read the traceback | fix a file with 3 deliberate bugs; lesson explains traceback anatomy | run; stdout |
| py04-02 | assert | write `assert`s in a `test_` block | run; stdout `all tests passed` |
| py04-03 | Unit test | write `unittest.TestCase` for a given function | run `python -m unittest`; pass |

### py05 — Computing (ch 6)
| py05-01 | Integer vs float | `average(nums)` returns float; `floor_div` | cases |
| py05-02 | Binary & bits | `to_binary(n)`, `bit_count(n)` | cases |
| py05-03 | Scientific notation & rounding | `round(x, 2)`, `format(x, ".2e")` | cases |
| py05-04 | Logical operators | `and or not` truth-table function | cases |
| py05-05 | Bitwise ops | `has_flag(perms, flag)` with `&` | cases |

### py06 — Comparisons (ch 7)
| py06-01 | Booleans & comparisons | `is_adult`, `can_vote` | cases |
| py06-02 | if / elif / else | `grade(score)` | boundaries |
| py06-03 | Ternary | `label = "even" if n % 2 == 0 else "odd"` | cases |
| py06-04 | match statement | `http_message(code)` with `match` (3.10+) | cases, source must contain `match` |

### vi03 — Power moves (vim)
| vi03-01 | Text objects | `ciw diw di" da( dap cit` | change word in quotes, delete a paragraph | file == expected |
| vi03-02 | Search | `/ ? n N * #` | delete the line containing `TODO` | file == expected |
| vi03-03 | Substitute | `:s/a/b/g` `:%s` `:5,9s` | global and ranged renames | file == expected |
| vi03-04 | Dot repeat | `* cw n .` | replace every `foo` with `bar` | file == expected |
| vi03-05 | Marks & jumps | `ma 'a Ctrl-o Ctrl-i` | move a line to a marked spot | file == expected |
| vi03-06 | Macros | `qa … q @a 5@a` | prefix 8 lines with `- ` | file == expected |
| vi03-07 | Registers | `"ayy "ap "+y` | yank two lines into registers, paste in order | file == expected |
| vi03-08 | Buffers & splits | `:e :bn :sp :vs Ctrl-w` | copy a line from `other.txt` into `practice.txt` | file == expected |

### py07 — Loops (ch 8)
| py07-01 | while | `countdown(n)` → list | cases |
| py07-02 | for & range | `sum_evens(limit)` | cases |
| py07-03 | Nested loops | `multiplication_table(n)` | cases |
| py07-04 | break & continue | `first_negative(nums)` | cases |
| py07-05 | FizzBuzz | returns list | 1–15 exact |

### py08 — Lists (ch 9)
| py08-01 | Index & length | `last`, `middle` | cases |
| py08-02 | Slicing | `first_three`, `every_other`, `reversed_copy` | cases |
| py08-03 | Methods | `tidy(items)` uses append/pop/insert/remove/sort | cases, no mutation where asked |
| py08-04 | enumerate | `numbered(items)` → `["1. x", ...]` | cases |
| py08-05 | Comprehensions | `squares`, `evens`, `lengths` | cases |
| py08-06 | Nested lists | `flatten`, `transpose` | cases |
| py08-07 | Strings as sequences | `join`, `split`, `word_count` | cases |

### py09 — Dictionaries (ch 10)
| py09-01 | Basics | `inventory_add` | cases |
| py09-02 | get with default | `count_letters` | cases |
| py09-03 | Iterating | `.items()`, `most_common` | cases |
| py09-04 | Nested data | `total_cost(order)` | cases |
| py09-05 | Tuples & unpacking | `swap`, `split_name` | cases |

### py10 — Sets (ch 11)
| py10-01 | Set basics | `unique(items)` | cases |
| py10-02 | Set ops | `shared`, `only_in_a`, `either` | cases |
| py10-03 | When to use a set | dedupe-preserving-order problem | cases |

### vi04 — Neovim setup (vim)
Sandbox `init.lua` inside each lesson folder; only the last lesson touches the real config.
Neovim 0.10+ assumed; lesson text notes `nvim --version` and `:checkhealth`.
| vi04-01 | Where config lives | explains `~/.config/nvim/init.lua` (Linux/macOS/WSL) vs `%LOCALAPPDATA%\nvim\init.lua` (Windows), `:echo stdpath('config')`; learner writes `vim.opt.number = true` | file_contains |
| vi04-02 | Options | relativenumber, tabstop/shiftwidth=4, expandtab, ignorecase+smartcase, scrolloff=8, undofile | file_contains |
| vi04-03 | Leader & keymaps | `vim.g.mapleader = " "`, `vim.keymap.set("n", "<leader>w", ":w<CR>")` + 2 more | file_contains |
| vi04-04 | Plugin manager | add lazy.nvim bootstrap (verbatim from lazy.folke.io/installation), `require("lazy").setup({...})` with one plugin; note: first launch needs internet to clone | file_contains bootstrap lines |
| vi04-05 | LSP for Python | spec `neovim/nvim-lspconfig`; `vim.lsp.enable('pyright')`; `vim.lsp.config('*', { ... on_attach keymaps })`; note pyright needs `npm i -g pyright` or `pip install pyright` once online | file_contains |
| vi04-06 | Install it for real | copy sandbox to real config path; check reads real path, skips with message if missing | file_contains on real path |

### py11 — Errors (ch 12)
| py11-01 | try / except | `safe_divide` | cases |
| py11-02 | Specific exceptions | `parse_int` handles ValueError only | TypeError must propagate |
| py11-03 | raise | `withdraw` raises ValueError with message | message checked |
| py11-04 | Custom exceptions & finally | `class InsufficientFunds(Exception)` | isinstance |

### py12 — Type hints (ch 13)
| py12-01 | Annotate | add hints to 3 functions; check inspects `__annotations__` | annotations present |
| py12-02 | Optional & Union | `find(items, target) -> int | None` | annotations + cases |
| py12-03 | Collections | `list[int]`, `dict[str, int]` | annotations |

### py13 — Practice (ch 14)
| py13-01 | Word frequency | `top_words(text, n)` | cases |
| py13-02 | Caesar cipher | encode/decode | cases |
| py13-03 | Inventory report | combine dicts, lists, sorting, f-strings | stdout exact |
| py13-04 | Mini BookBot | count words and letters in `book.txt` (original text written for the course) and print a report | stdout exact |

Phase 1–3 total: 13 Python chapters (58 lessons) + 4 vim chapters (25 lessons) = 83.

---

## 7. Curriculum — Phase 5 (SQL track, SQLite via stdlib)

Every lesson: `seed.sql` builds a fresh in-memory DB; learner writes `query.sql`;
check runs seed then query and compares rows. For DDL lessons the check inspects
`sqlite_master` / `PRAGMA table_info`. Learner can explore with
`python -c "import sqlite3..."` or the `sqlite3` CLI if present (`doctor` reports it).
Chapters mirror Boot.dev's public chapter list.

| Chapter | Lessons (IDs sq01-01 …) |
|---|---|
| sq01 Introduction | run a SELECT; SELECT specific columns; WHERE; comments |
| sq02 Tables | CREATE TABLE with types; ALTER TABLE ADD COLUMN; DROP; INSERT |
| sq03 Constraints | PRIMARY KEY; NOT NULL; UNIQUE; DEFAULT; FOREIGN KEY |
| sq04 CRUD | INSERT multiple; UPDATE with WHERE; DELETE with WHERE; UPSERT (ON CONFLICT) |
| sq05 Basic queries | AS; ORDER BY; LIMIT; DISTINCT; BETWEEN; IN; LIKE; IS NULL |
| sq06 Structuring | CASE; COALESCE; string functions; date functions (`date()`, `strftime`) |
| sq07 Aggregations | COUNT; SUM/AVG; MIN/MAX; GROUP BY; HAVING; ROUND |
| sq08 Subqueries | subquery in WHERE; IN (subquery); subquery in SELECT; EXISTS |
| sq09 Normalization | split a flat table into two (DDL + INSERT…SELECT); identify the key |
| sq10 Joins | INNER; LEFT; multiple joins; self join; join + aggregate |
| sq11 Performance | CREATE INDEX; EXPLAIN QUERY PLAN (check reads plan for `USING INDEX`); when not to index |

Approx 55 lessons. Seed data: an original small "bakery orders" schema (customers,
products, orders, order_items) reused across chapters so the learner builds familiarity.

---

## 8. Curriculum — Phase 6 (Rust track, complements Rustlings)

Prereq lesson rs00-01 installs rustup, runs `cargo install rustlings --locked` and
`rustlings init`, and shows `rustup doc --book` — the one online moment. Each later
lesson names the Rustlings set + Book chapter to do first, then gives an applied exercise
checked by `cargo test --offline`. Std-only: no dependencies in any `Cargo.toml`.

| Chapter | Pairs with Rustlings | Applied lessons |
|---|---|---|
| rs01 Basics | 01_variables, 02_functions, 03_if, 04_primitive_types | temperature converter; fizzbuzz returning String; tuple min_max |
| rs02 Ownership | 06_move_semantics, 09_strings | `fn longest_word(&str) -> &str`; take ownership vs borrow; String vs &str builder |
| rs03 Collections | 05_vecs, 11_hashmaps | word frequency with HashMap; dedupe Vec preserving order; matrix transpose |
| rs04 Structs & enums | 07_structs, 08_enums | `struct Account` with impl; `enum Command` + `match` parser; `impl Display` |
| rs05 Options & errors | 12_options, 13_error_handling | `parse_kv(&str) -> Option<(…)>`; custom error enum + `?`; `Result` chain |
| rs06 Generics & traits | 14_generics, 15_traits, 16_lifetimes | generic `largest<T: PartialOrd>`; trait `Shape` with area; lifetime-annotated `first_word` |
| rs07 Iterators & closures | 18_iterators | map/filter/collect pipeline; `fold`; custom iterator `impl Iterator` |
| rs08 Modules & tests | 10_modules, 17_tests | split into `lib.rs` + modules; write the tests yourself (check runs them and also hidden tests) |
| rs09 Smart pointers & threads | 19_smart_pointers, 20_threads | `Rc<RefCell>` tree; spawn threads + `mpsc`; `Arc<Mutex>` counter |
| rs10 Mini project | — | CLI todo app: args parsing (std::env), file persistence, tests |

Approx 32 lessons. Phase 6 depends only on Phase 1 framework; it can be built before
Phase 5 if preferred.

---

## 9. Design rules

Vim lessons
- Practice files are written for the course (lists, short original verses, config-like
  text). Under 15 lines so mistakes are easy to spot.
- Check compares final file only; any method passes.
- Every vim lesson says: `nvim practice.txt`, do the task, `:wq`, run check; mentions
  `course.py reset <id>`.

Python lessons
- Starter has the signature with `pass` + `# TODO`, and an `if __name__ == "__main__":`
  block printing a sample call.
- 3–6 cases incl. an edge case. Messages name the call and both values.
- No external modules. No `input()`.

SQL lessons
- `seed.sql` is never edited; checks always rebuild from it, so a bad query can't corrupt
  anything.
- Expected rows compared unordered unless the lesson is about ORDER BY.

Rust lessons
- Each lesson is its own tiny cargo package; `cargo test --offline` must work with no
  `~/.cargo/registry` access. Check also greps `Cargo.toml` to ensure `[dependencies]` is
  empty.
- Compile errors are shown to the learner trimmed to the first error block.

---

## 10. Build phases (for Claude Code)

1. **Phase 1 — Framework + first chapters.** `course.py`, `coursekit.py`, `README.md`,
   `tests/test_lessons.py`, and chapters py01, vi01, py02, py03, vi02. `--build-pristine`.
2. **Phase 2 — Python core.** py04–py10.
3. **Phase 3 — Vim remainder + Python tail.** vi03, vi04, py11–py13.
4. **Phase 4 — Verification.** For every lesson the test-suite asserts: starter FAILS;
   `tests/solutions/<id>/` applied PASSES; `lesson.md` has `## Assignment` and `## Check`;
   `.pristine/` matches starters. Run with `python -m unittest`. Vim solutions are the
   expected `practice.txt`; SQL solutions are a `query.sql`; Rust solutions are a `src/`.
5. **Phase 5 — SQL track.** `run_sql` helper, bakery seed schema, sq01–sq11.
6. **Phase 6 — Rust track.** `cargo_test` helper, rs00–rs10. Skip gracefully in the
   test-suite if `cargo` is absent.
7. **Phase 7 — Polish.** `doctor`, README quickstart, "add a lesson in 3 steps".

Definition of done per phase: `python -m unittest` passes; `python course.py list` shows
every lesson in that phase; `python course.py doctor` runs clean.

---

## 11. Decisions already made (change if you like)

- Vim interleaved after py01, py03, py06, py10; vi04 (Neovim config) last of the vim set.
- Neovim config lessons sandbox to the lesson folder; only vi04-06 touches the real config.
- Neovim 0.10+ is the floor (0.11+ where a lesson says so); LSP via `vim.lsp.enable`, not `require('lspconfig')`.
- Short lessons (~5 min), chapters of 3–8.
- Python 3.10+ (needed for `match` and `X | None`).
- SQL before Rust in `next` order; Rust is std-only so it stays offline after one install.
- Rust track is "applied" work that assumes Rustlings for drills, not a Rustlings clone.
