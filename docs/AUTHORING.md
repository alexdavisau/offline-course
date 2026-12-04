# Authoring modules

This is the format reference for writing a course module, for people and for AI. With only this file and a topic, you should be able to write a module that passes `trainer validate`.

Everything here is checked against the code (`src/module.rs`, `src/frontmatter.rs`, `src/check/`, `src/validate.rs`, `src/courses/`, `src/web/`) and the bundled modules in `modules/`.

Contents:

1. [Module layout](#1-module-layout)
2. [`module.toml`](#2-moduletoml)
3. [Chapters and `_chapter.md`](#3-chapters-and-_chaptermd)
4. [`lesson.md`: front matter](#4-lessonmd-front-matter)
5. [Check types](#5-check-types)
6. [`[run]`: the Run button](#6-run-the-run-button)
7. [`lesson.md`: the body](#7-lessonmd-the-body)
8. [Work areas](#8-work-areas)
9. [Starters and solutions](#9-starters-and-solutions)
10. [Shared helpers in `_lib/`; `checkkit.py`](#10-shared-helpers-in-_lib-checkkitpy)
11. [The lesson standard](#11-the-lesson-standard)
12. [Annotated examples](#12-annotated-examples)
13. [Before you hand it over](#13-before-you-hand-it-over)
14. [Starter module](#14-starter-module), and [importing a course](#142-importing-a-course)
15. [Adventures](#15-adventures)

---

## 1. Module layout

```
modules/<id>/
  module.toml                          the module's manifest (section 2)
  01-<chapter>/
    _chapter.md                        the chapter title (section 3)
    01-<lesson>/
      lesson.md                        front matter + body (sections 4–7)
      main.py, practice.txt, …         starter files: what the learner starts with (section 9)
      check.py, check.sh, …            check scripts (not editable, never shown)
    02-<lesson>/
      …
  02-<chapter>/
    …
  solutions/
    01-<chapter>/01-<lesson>/          files overlaid on the starter, or answer.txt (section 9)
    01-<chapter>/01-<lesson>.should-fail.toml
                                       optional: wrong answers the check must refuse (section 9)
    01-<chapter>/01-<lesson>.steps.sh  optional, terminal lessons: the commands that finish the task (section 9)
  _lib/                                shared helpers, e.g. checkkit.py (section 10)
  assets/                              lesson images: PNG, WebP or JPEG (section 7)
```

- **Order comes from folder names.** Chapters and lessons are sorted by folder name, so number them with a zero-padded prefix (`01-`, `02-`, … `10-`). Nothing is hard-coded.
- **Skipped folders.** Any folder whose name starts with `_` or `.` is never a chapter or a lesson. Use `_lib/` for shared code. The folders named `solutions` and `assets` are never chapters.
- **Every other folder in a chapter is a lesson** and must contain `lesson.md`. Plain files in a chapter folder (a shared `seed.sql`, say) are ignored by the loader, so they're a good home for data that several lessons share.
- The lesson ID is `<module id>/<key>` and the learner's working copy lives at `<data-dir>/work/<learner>/<module id>/<key>/`. Folder names can change; keys must not (section 4).
- A `README.md` in the module folder is not read by the app. Keep one if it helps reviewers.

## 2. `module.toml`

The bundled Python module's manifest:

```toml
id = "python"
version = "0.1.0"
title = "Python"
kind = "tech"
summary = "Python fundamentals: variables, types, decisions, lists and loops, functions, and the built-in docs."
glyph = "py"
```

| Key | Required | Value |
| --- | --- | --- |
| `id` | yes | Letters, digits, `_` and `-` only. It's a URL segment and a folder name. Unique across installed modules (two modules with the same id are both dropped). An imported course can't use `upload`, which is reserved, nor, on a server started with `--modules` (for development; the deployed server has none), the id of a course in that folder (section 14.2). |
| `version` | yes | A string, `MAJOR.MINOR.PATCH` exactly (`"0.1.0"`): three whole numbers with no leading zeros, and no pre-release or build suffix (`"1.0.0-beta"`). Recorded with each progress event. An import refuses any other form, and each new import of a course needs a higher version (section 14.2). |
| `title` | yes | Shown on the library card and module page. |
| `kind` | yes | A string. Use `"tech"` for technical modules, `"case"` for events (section 11), and `"adventure"` for a module of choose-your-own-adventure stories (section 15). `kind` is a free label: nothing branches on it. `"adventure"` is the convention for a module of story lessons; the behaviour comes from `work_area = "story"` (section 8), so a story lesson may sit in a module of any kind. |
| `summary` | no | One sentence for the library card and module page. Defaults to empty. |
| `requires` | no | A list, e.g. `["local"]`. Use `["local"]` for a module whose lessons need a terminal or Neovim, or run a `command` check or a `[run] cmd`. Python and SQL modules written with `python` checks and `[run] python`/`sql` don't need it. `requires` no longer decides anything on a server: each lesson's work area, check and Run do, and whether the server has the sandbox (section 8.3). |
| `glyph` | no | The card tile's text: 1 to 3 visible characters, e.g. `"py"`. Without it, the tile shows the first two letters or digits of the title, lowercased. |
| `accent` | no | The tile's colour, `#rrggbb` exactly (e.g. `"#7DCFFF"`). Without it, the tile takes a theme colour picked by the module's place in the library. |
| `[certificate]` | no | A table: how the course's completion certificate is worded, and which lessons complete it. See below. |

Unknown keys are errors: a misspelt key (`glyf`) is reported as `module.toml:7: unknown key `glyf` in module.toml`.

### The `[certificate]` table

A learner who completes a course gets a certificate: a page that says "<name> has <phrase> <title>", with the date, the number of lessons passed, the deployment's name and their avatar, and saves as a PDF from the browser's print. The table is optional, and so are both keys:

```toml
[certificate]
phrase = "solved"                   # the verb phrase on the certificate
complete_when = ["five-decisions"]  # lesson keys that complete the course
```

| Key | Value |
| --- | --- |
| `phrase` | 1 to 30 characters, no control characters. Without it, a `kind = "case"` module says "solved" and any other says "completed". |
| `complete_when` | Lesson keys in this module, each listed once; the course is complete when every listed lesson is done at its current revision. Without it, every lesson must be done. Use it for a module with alternative routes, such as a case with an SQL route and a route without SQL: list the final lesson both routes lead to. An empty list is an error. |

The same rule unlocks Detective Terry. A certificate stays once earned, even if a later revision reopens a lesson, but a pass made before a lesson was revised never combines with passes made after it; publish a revised lesson in a new module `version`, or passes from before the revision count as stale too. Adding a lesson to a module without `complete_when` hides certificates already earned until learners pass the new lesson. `validate` reports a phrase out of bounds, an empty `complete_when`, a key listed twice, a key that names no lesson here, and an unknown key in the table.

## 3. Chapters and `_chapter.md`

Each chapter folder needs `_chapter.md`. The app reads its first `# ` heading, which becomes the chapter title (and the optional front matter below):

```markdown
# Variables
```

A missing file, or one without a `# ` heading, is a validation error. Anything below the heading is not shown.

**An intro chapter (optional, from 0.20).** In a module with alternative routes (`[certificate] complete_when`, section 2), a chapter every route starts with can say so in front matter at the top of its `_chapter.md`:

```markdown
+++
intro = true
+++
# Before you start
```

On a phone, an intro chapter leads every route rather than being a route of its own: a lesson in it that the phone can't do stops every route, and the closing part opens only when the intro and one route are passed (section 8.3.1, "The phone window"). `intro` is the only key, and the front matter takes no comments (an older app would show a `# ` comment as the title). `validate` refuses it in a module without `complete_when`, on a chapter after a route chapter, and on the closing part (the chapter holding a `complete_when` lesson, or one after it). Apps before 0.20 read only the heading, so they carry the front matter and keep their older window, where the intro counts as a route.

**Every chapter ends in a project:** its last lesson (by folder order) must have `project = true`. `validate` rejects a chapter that doesn't (section 11).

## 4. `lesson.md`: front matter

A lesson is one file: TOML front matter between `+++` lines, then the Markdown body.

```
+++
key = "arithmetic"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"

[run]
python = "main.py"
+++
# Arithmetic in Python
…
```

> **Unknown keys are errors, and so is a key in the wrong table.**
>
> 1. A key not in the table below (a typo such as `edtiable`) is reported with its line: `lesson.md:3: unknown key `edtiable` in lesson front matter`. The same goes for unknown keys inside `[check]`, `[[check.items]]` and `[run]` (`unknown key `ordred` in [check]`).
> 2. **A top-level key written after a `[table]` header belongs to that table.** That's how TOML works: `project = true` placed below `[run]` is read as part of `[run]`. The loader reports it as `unknown key `project` in [run] — keys after a [table] header belong to that table; move it above [check]/[run]`. Always write the top-level keys first, then `[check]`, then `[run]` last.

- The very first line of the file must be `+++`, and the closing fence must be a line that is exactly `+++` (no spaces after it). Windows line endings are fine. Blank lines inside the front matter, including one just before the closing `+++`, are fine.
- `#` starts a TOML comment, so you can leave notes for reviewers.

| Key | Required | Syntax | Meaning |
| --- | --- | --- | --- |
| `key` | write it always | `key = "arithmetic"` | The lesson's stable ID. Letters, digits, `_`, `-`. **No number prefix** (`"arithmetic"`, not `"09-arithmetic"`). Unique in the module. Never rename a key once a module is in use: progress is stored against it. If omitted it defaults to the folder name, which is why it must always be written. |
| `revision` | no | `revision = 1` | Defaults to `1`. Leave it at `1` for new lessons. Bump it only when you change what passes. A pass recorded at a lower revision then stops counting: the lesson shows as not done again, and its XP can be earned again. |
| `work_area` | yes | `work_area = "editor"` | One of `"answer"`, `"editor"`, `"terminal"`, `"neovim"` (section 8). `"web"` parses but isn't available in this version: don't use it. |
| `editable` | editor and neovim: yes; terminal: when it needs files; answer: no | `editable = ["main.py"]` | The starter files copied into the learner's working copy, as plain paths inside the lesson folder (no leading `/`, no `..`; subfolders like `"docs/notes.txt"` are fine). Each needs a file of that name in the lesson folder (section 9). The editor and Neovim open the **first** one, so order matters there; for terminal lessons order doesn't matter (section 8.1). Leave it out for answer lessons. |
| `project` | last lesson of each chapter | `project = true` | Marks the chapter's project. Defaults to `false`. |
| `builds_on` | projects | `builds_on = ["variables", "arithmetic"]` | Keys of **earlier** lessons in this module that the lesson uses. The lesson screen lists their titles under "You'll use". Naming the lesson itself, a later lesson or a key that doesn't exist is an error. |
| `needs_setup` | no | `needs_setup = "get-set-up"` | The key of the course's setup lesson (section 5.10). Until the learner passes it, this lesson shows "Finish **Get set up** first" (the setup lesson's title) above its text, linking to it. The lesson still opens and checks: nothing is locked. Naming the lesson itself or a key that isn't in the module is a validation problem. |
| `nvim_config` | no | `nvim_config = "lesson"` | Neovim lessons only (anything else is an error). `"clean"`, the default, starts Neovim with no config at all. `"lesson"` starts it with the working copy's own config, in a sandbox of XDG folders inside the working copy; its checks use the section 8.2 recipe. Use it only for lessons about Neovim's own config and plugins (section 8.2); motion and editing lessons leave it out. |
| `[check]` | yes | a table | How the lesson is checked (section 5). |
| `[run]` | no | a table | The Run button (section 6). Editor lessons only. |
| `[setup]` | no | a table | Terminal lessons only: a command run once in a fresh working copy before the learner starts, such as one that makes a Git repository (section 8.1.1). |

There is no top-level `hint` key. A lesson's hint is its `## Hint` section (section 7). The answer check has its own `hint` field, a short line added to its failure message (section 5.1).

## 5. Check types

`[check]` has a `type` and that type's fields. A check never runs learner-facing code from the lesson text: all pass values live in the front matter or a check script. The learner never sees `[check]` or the check scripts.

Write every failure message for the learner: plain, friendly, specific, and never a giveaway.

**Failure messages and Insights.** Insights groups failed attempts by the shape of the check's message and never keeps the text. A new failure message shape shows as "Other (check message)" in Insights until it is added to `insights::reasons`, and an author `{"fail": …}` message always shows as "Other (check message)".

### 5.1 `answer`: a typed answer

```toml
[check]
type = "answer"
expected = "5"
match = "number"
hint = "work out the right-hand side first, then store it."
```

| Field | Required | Meaning |
| --- | --- | --- |
| `expected` | yes | The right answer. |
| `match` | no | `"exact"` (default), `"case_insensitive"`, `"regex"` or `"number"`. |
| `hint` | no | Added after a failure: `you answered "7", which isn't right — <hint>`. Write it lowercase-first with a full stop, as above. |

The learner's answer has surrounding spaces trimmed. An empty answer fails with "type an answer first" (and the UI doesn't count it as an attempt). People answer in sentences, so in `case_insensitive`, `number` and `regex` modes trailing `.`, `!` and `?` and one pair of wrapping quotes (`"…"`, `'…'`, `` `…` ``, `“…”`, `‘…’`) are ignored (on both sides, except in `regex`, whose `expected` is a pattern): `"True."` matches `true`, `5 customers.` matches `5`, and `"no"` matches the pattern `(?i)no`. `exact` keeps them.

| `match` | Passes when |
| --- | --- |
| `exact` | the trimmed answer equals `expected` character for character. `expected` itself is not trimmed, so don't put spaces round it. |
| `case_insensitive` | the same, ignoring upper and lower case. |
| `regex` | the **whole** trimmed answer matches `expected` (it's wrapped as `^(?:expected)[.!?]*$`, so trailing sentence punctuation is always accepted and you never add it yourself; Rust regex syntax). The answer is tried as typed and then with one pair of wrapping quotes removed, so `(?i)no` accepts `no`, `"no"` and `'No'`: don't add quote classes such as `[\"']?` yourself. Use it to accept several forms, e.g. `expected = '(?i)(the\s+)?config(\s+folder)?'` accepts `config`, `the config folder` and `"Config"`. Write regexes as TOML literal strings `'…'`: they need no escaping of backslashes or `"`. |
| `number` | both are numbers and differ by at most 1e-9, so `10`, `10.0` and ` 10 ` all match `"10"`. The answer may also be English number words from zero to one thousand (`ten`, `forty-five`, `forty five`, `one hundred and five`, any capitals), and may be followed by up to three words made only of letters, hyphenated or not (`10 customers`, `forty active customers`, `16 give-ups`). No part of a trailing word may be a number word or one of `and`, `or`, `half` and `quarter`, so `5 or 6`, `five or six`, `752 and-a-half` and `752 give-or-take-ten` fail. Also accepted: one leading hedge word from `about`, `around`, `roughly`, `approximately`, `exactly`, `only` and `just` (`about 752`; not `almost` or `nearly`, which change the value); a trailing `of [the] <number>` before the words, where the first number is the value (`752 of the 3075 deliveries`); a letter unit glued to the digits (`36h`, `44hrs`, `3days`); one leading `$` and one trailing `%` (`$4.50`, `75.5%`), also with a space (`$ 20`, `75 %`); and thousands commas (`1,000`, `$1,000.50`, `1,000 customers`), though not a comma in any other place (`1,00`, `10,5` and `1,0000` fail). Fractions in words (`a quarter of an hour`) aren't supported: ask in a fixed unit ("in minutes") instead. Use it for every numeric answer, and don't add regexes for units, symbols or number words: `number` already accepts them. |

**Word answers: people write sentences.** A learner asked "which mode?" may type `Normal`, `normal mode` or `You're in Normal mode`. In `regex` mode, accept a short lead-in and tail around the word: `(?i)((you[’']?re|it[’']?s|you are|it is)\s+)?(in\s+)?normal(\s+mode)?` (phones type `’` as often as `'`; a pattern holding `'` goes in a TOML `'''…'''` string, as a `'…'` one can't hold it). For a yes/no question, accept the word followed by a reason, and spell out the likely phrasings that don't start with it: `(?i)(no\b|not\s+(yet|until)\b).*` accepts `no`, `No, not yet` and `not until a restart`. Don't accept a bare `not\b.*` or `.*no.*`: `not sure` and `I don't know` would pass. Try the sentences as well as the words (section 13).

**Path and name answers too.** Accept the same short lead-in (`it's`, `the one in`, `the file`) and, for a file, the path with or without its extension. For a home folder, accept `~` and `$HOME` as well as the full path. A pattern that accepts a shorter answer (`plugin/`) must accept every longer correct one (`plugin/clock`, `plugin/clock.lua`). Accept, as for word answers, a reason after it: end the pattern with `(\s*[,;(—-].*|\s+(because|since|as|as it|runs)\b.*)?`, so `plugin/clock.lua, because nothing calls require` passes. Only a separator or `because`/`since` may start the tail, so `plugin/clock.lua and lua/clock/init.lua` still fails.

Answer lessons need `solutions/<chapter>/<lesson>/answer.txt` holding a right answer (section 9).

### 5.2 `file_equals`: the whole file

```toml
[check]
type = "file_equals"
file = "practice.txt"
expected = "shopping list\nmilk\nbread\ntea\n"
```

`file` is a path in the learner's working copy. Before comparing, both sides have `\r\n` turned into `\n`, trailing whitespace (spaces and tabs) at the end of each line removed, and blank lines at the end dropped. Everything else must match exactly. The failure names the first wrong line (`practice.txt line 3 should be "bread" but is "eggs"`) or the line count.

For several lines, a TOML multi-line string reads better. A newline straight after the opening `"""` is dropped:

```toml
expected = """
Packing list for the beach
- towel
"""
```

Use it for Neovim lessons, where the result is a file.

### 5.3 `file_contains`: some text is in the file

```toml
[check]
type = "file_contains"
file = "notes.txt"
needles = ["alpha", "beta"]
```

Passes when every needle appears somewhere in the file, as a plain substring of the raw text (no trimming, case-sensitive). Each missing needle is its own failure: `notes.txt is missing: beta`. A missing file fails with `notes.txt doesn't exist yet`. Weaker than `file_equals`: make sure a wrong answer can't contain every needle by accident.

### 5.4 `sql_rows`: a query's result

```toml
[check]
type = "sql_rows"
seed = "../seed.sql"
query = "query.sql"
expected = [["Ada", 36], ["Grace", 45.5], ["Linus", "NULL"]]
# a literal text 'NULL', a NULL written out, and a blob's bytes in hex:
#   [{text = "NULL"}], [{null = true}], [{blob = "00ff"}]
ordered = false
column_order = "exact"   # optional: "any" accepts the columns in any order
where_hint = false       # optional: true adds the WHERE nudge
columns = ["name", "total_cents"]   # optional: required result headers
```

| Field | Meaning |
| --- | --- |
| `seed` | A file of SQL statements (`CREATE TABLE`, `INSERT`) run first into a fresh in-memory SQLite database. The path is **relative to the lesson folder** and must stay inside the module folder and outside `solutions/` (in any case): `"seed.sql"` for one in the lesson folder, `"../seed.sql"` for one shared by the chapter. `..` may climb to the chapter or the module folder, never above it, and an absolute path is refused. It's read from the module, not the working copy, and the learner can't edit it. It must name a file that exists: `validate` reports one that leaves the module, reaches into `solutions/` or names no file (`seed ../seed.sql isn't a file in the module`), at its line. |
| `query` | The learner's file in the working copy, e.g. `"query.sql"` (also in `editable`). Empty or missing fails. |
| `expected` | The rows, as a list of lists. A NULL and a blob are compared by type; numbers and text are compared as text. Write a SQL `NULL` as `"NULL"` (or `{null = true}`); it matches only a NULL, never the text `'NULL'`. A learner's text `'NULL'` (from `COALESCE(x, 'NULL')`, say) fails, and the failure adds "that's the text 'NULL', not a missing value: leave a missing value as NULL (no COALESCE or IFNULL to 'NULL')" when the answer has a NULL and the learner has more text `'NULL'` cells than the answer asks for. For the rare answer that really is the text `NULL`, write `{text = "NULL"}`; `{text = "…"}` otherwise follows the plain-string rules. A blob is `{blob = "00ff"}` (an even number of hex digits, either case) and matches only those bytes: it never matches text. Numbers can be TOML numbers (`2` matches a stored `2.0`, `45.5` matches `45.5`). Text that is plainly a decimal (`-?digits.digits`, such as `printf('%.1f', …)` output `'20.0'`) compares as that number, so it matches `20`; text of digits matches the number too (`'20'` matches `20`); text with a leading zero stays text, so `'0800'` doesn't match `800`. A real `-0.0` keeps its sign (`-0.0` matches `-0.0`, not `0`), unless SQLite stored it in a `REAL` column, which gives `0`. `validate` refuses any other cell, naming it (`sql_rows expected row 2, column 1: …`): a TOML boolean (SQLite has none: write `1` or `0`, or the text `"true"`), a datetime, an array, or a table of any other shape. A check whose `expected` can't be compared fails with "this lesson's check has an expected value sql_rows can't compare; the author needs to fix `expected`". |
| `ordered` | `false` (default) compares rows as a multiset, so any order passes. `true` requires this exact order: use it only when the lesson teaches `ORDER BY`. |
| `column_order` | `"exact"` (default) needs the columns in the order of `expected`. `"any"` accepts the learner's columns in any order, by finding an arrangement under which the values match (`expected` carries no column names). Use `"any"` when the lesson doesn't say which order to list the columns in; leave it exact when the order is part of the task ("name, then price"). Any other value is rejected by `validate`. |
| `columns` | Optional. The learner's result headers must match these names (case-insensitive), in this order, or in any order with `column_order = "any"`. Use it so alias lessons (`AS total_cents`) can be checked. Unset (default): headers are ignored. A mismatch fails with `your columns are named (a, b); the question asks for (c, d). Check your aliases (AS ...)`; a wrong column count also names the answer's columns. |
| `where_hint` | `false` (default). `true` adds ` — did you forget the WHERE clause?` when the query returns more rows than expected. Set it only in lessons about filtering. |

Failures: `write a query first` (the file is empty or only comments), `your query returns 3 columns (id, name, cost); the answer has 2 columns. Check which columns you chose` (the column count is wrong; shown once instead of every row, with the learner's real header names), `query returned 5 rows, expected 3` (plus ` — did you forget the WHERE clause?` when `where_hint = true` and there are too many), `unexpected row (…)` (one per row of the learner's that isn't in the answer) followed by `1 expected row is missing` or `3 expected rows are missing` (a count only), `row 2 is (…), which isn't the row that belongs there — check the ORDER BY and the values` (ordered: the learner's row, never the expected one), or `your query failed: <SQLite's message>` (one line, without the query echoed back; an aggregate in `WHERE` adds " — aggregates go in HAVING, not WHERE", here and in `sqlcheck`). No failure ever shows an expected row or value: a check must not show the answer. Column names are compared only when `columns` is set. In exact mode, when the values are right but the columns are in a different order, the failure is `right values, columns in the wrong order — check the order in your SELECT`. With `column_order = "any"`, a result so wide or repetitive that the search gives up fails with `couldn't match your columns automatically — list them in the order the question gives`: the learner can always pass by following the question's order. `validate` rejects `columns` whose length differs from the width of `expected`; `column_order = "any"` has no column limit.

The SQL is hardened, in the local app as on a server: `ATTACH` (and `VACUUM INTO`) fails, so nothing reaches a file; a value over 1 MiB fails with SQLite's `string or blob too big`; a query that returns more than 10,000 rows fails with `your query returned more than 10,000 rows — is a join missing its ON?`; and the seed and query together get 5 seconds, after which the check fails with `your query took too long — does a recursive query never stop?`.

**The limits apply to the seed too.** The 5-second deadline starts before the seed loads, and SQLite's limit on SQL text, 256 KiB, applies to the whole seed file, not just to each statement in it: a seed file over 256 KiB fails to load (`the lesson's seed failed to load: statement too long` locally, `… query string is too large` on a server), so every check and Run on it fails. Keep seeds small (the bundled ones are under 16 KiB), and split a large one across lessons rather than growing one file. A learner's query file has the same 256 KiB limit.

Only the query file's **first statement** runs: anything after it is ignored, as `prepare` ignores it, so a file with two queries is graded on the first.

**On a server** the seed and query run inside the sandbox (section 10, "On the server"), in our runtime's SQLite 3.54.1, with the same hardening, deadline and row cap; the local app runs them in its own SQLite 3.46. The query is the learner's saved file (or its starter, as `/work` has them in section 10), read exactly as written, `\r\n` included; only the runner, the seed and the query are mounted. Values come back exactly (an integer's digits, a real's bits, a text's or a blob's bytes) and are compared as the local app compares them, so a result, a failure and its wording are the same in both, and `tests/sandbox_sql.rs` checks every bundled `sql_rows` lesson both ways. Known differences:

- SQL that turns a real into text itself (`CAST(x AS TEXT)`, `x || ''`) gets up to 17 significant digits on a server where the local app gets 15: `CAST(1.0/3 AS TEXT)` is `'0.33333333333333332'` there and `'0.333333333333333'` locally, so it compares as `0.3333333333333333` against `0.333333333333333`. A real left as a real compares the same in both. Round values in SQL (`ROUND`, `printf('%.2f', …)`), as the bundled lessons do;
- SQL functions newer than SQLite 3.46 work only on a server: don't use them in lessons;
- a result that comes to more than 1 MiB as the sandbox sends it back (text goes as base64, so roughly 1,000 rows of 1,000 characters, or several thousand rows of a few text columns) fails on a server with `the server couldn't run the SQL: its result was too large to send back (more than 1 MiB)`, where the local app would compare it. Either way such a result isn't a lesson's answer, so the verdict, a fail, is the same; only the message differs. A SQL Run whose results are that large shows that message on a server instead of its first 1 MiB.

### 5.5 `command`: a check script

**Use `command` only for shell or Neovim checks: it never runs on a server.** A Python check script is a `python` check (section 5.9), which runs locally exactly as a `command` would, and on a server inside its sandbox.

```toml
[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 15
```

| Field | Meaning |
| --- | --- |
| `run` | The program and its arguments, run directly, **not through a shell**. The framework replaces `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` anywhere inside an argument (`luafile $LESSON_DIR/check.lua`); no other `$NAME` is expanded, and an unknown one stays as written, and there is no escape for a literal `$LESSON_DIR`. The same expansion applies to the `args` of a `python` check (section 5.9) and to `[run] cmd` (section 6). Prefer this shell-less form for new checks: it runs the same on macOS, Linux and Windows. `sh -c` stays supported on macOS and Linux, and on Windows through WSL (below). |
| `env` | Optional table of extra environment variables for the program, for example `env = { NVIM_LOG_FILE = "$LESSON_DIR/log" }`. Values may use the same three variables. Keys are capitals, digits and underscores, not starting with a digit. `validate` refuses a key the framework sets itself: `HOME`, `USER`, `LOGNAME`, `LANG`, `LC_*`, `TMPDIR`, `TERM`, `PATH`, `WSLENV`, `MODULE_DIR`, `LESSON_DIR`, `WORK_DIR`, the Neovim sandbox's `XDG_*` variables, and the variables Windows programs need (`SYSTEMROOT`, `TEMP`, `USERPROFILE` and the like). `NVIM_LOG_FILE` may be set. |
| `timeout_secs` | Defaults to `5`. The check is killed after this many seconds and fails with `the check took longer than N s — is there an infinite loop?`, where N is this value. In `criteria`, the goals also share a 20 s budget (section 5.6). |

It runs with:

- **working directory:** the learner's working copy (in `validate`, a temporary copy);
- **environment:** `MODULE_DIR` (the module folder), `LESSON_DIR` (the lesson folder, where the check script lives) and `WORK_DIR` (the working copy), all absolute paths. The rest of the environment is an allowlist, not the app's own: `HOME`, `USER`, `LOGNAME`, `LANG`, `LC_*` and `TMPDIR` are kept, `PATH` is the app's own `PATH` unchanged, and `TERM` is `dumb`. Everything else is dropped, so `PYTHONPATH` can't shadow the standard library, `CDPATH` can't change a `cd`, and a module never sees the app's tokens. In a `nvim_config = "lesson"` lesson the check also gets the Neovim sandbox's six XDG variables, and no other `XDG_*` (section 8.2); in every other lesson it gets `NVIM_LOG_FILE=/dev/null`, so a `nvim --clean` that a check or **Run** starts writes no log into the learner's home folder;
- **on Windows:** `python3` runs as `py -3` (or `python` when the `py` launcher isn't on `PATH`) with the folders as ordinary Windows paths. `sh` runs inside the learner's WSL distribution, as `wsl.exe -d <name> --exec sh ...` (so `wsl.exe` passes the arguments to `sh` as they are, with no second shell splitting them); then `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` are expanded to their `/mnt/c/...` forms (in `run` and in `env` values), each absolute Windows path argument is translated the same way, and the three variables, plus every key in `env`, are set in WSL through `WSLENV` already in that form. So `sh -c 'exec sh "$LESSON_DIR/check.sh"'` and a script's `. "$MODULE_DIR/_lib/x.sh"` work. A path you build inside the script from another variable isn't translated, and the other framework variables (`TERM`, `NVIM_LOG_FILE`, the Neovim `XDG_*` folders) are not passed into WSL. Without a usable WSL distribution, `sh` is not routed to WSL (a Git for Windows `sh.exe` on `PATH` may then run it), and the folders are ordinary Windows paths;
- **stdin:** empty. Each of stdout and stderr keeps at most 1 MiB; the rest is dropped, and a check whose output was cut short fails with `the check script printed more than 1 MiB, so its output was cut short — does it print in a loop?`, since a fail line may have been in what was dropped.

**The fail protocol.** The script prints one JSON line per problem on stdout:

```
{"fail": "total should be 29 but is 30"}
```

- Any `{"fail": "…"}` lines: the check fails, and each message is shown to the learner.
- No fail lines and exit code 0: the check passes (in a `nvim_config = "lesson"` lesson, only if stdout also has the done line `{"done": true}`: section 8.2). A **fail line** is any stdout line that starts with `{"fail"` (spaces before it are allowed); every other line is ignored, including learner output such as `{'a': 1}` or other JSON like `{"a": 1}`.
- No fail lines and a non-zero exit code: it fails with `the check script crashed: <last line of stderr>`. So a script should report problems as fail lines and exit 0, never crash on the learner's mistake.
- The program can't be started: `couldn't run <program> — is it installed?`.
- Its output can't be read to the end (a process it started left its process group with `setsid` and still holds stdout open, or a reader failed): `the check script's output couldn't be read`, within the timeout plus 500 ms. A check never passes on output it didn't see.

**Background jobs end with the check.** On macOS and Linux the check runs in its own process group, and the whole group is killed when the check finishes: on timeout, and also after a normal exit. So a job the script left running (`sleep 60 &`, a server it started) is ended quietly, and a check that otherwise passed still passes. Output such a job would write after the script's main program exits is never read, because the job is ended then: print the verdict (the fail lines) from the main program, not from a background job. A process that escapes the group with `setsid` isn't ended, and fails the check as above if it holds stdout or stderr. The same goes for **Run** `cmd` and `python` in the local app (section 6). On Windows only the program itself is killed on timeout, and its background jobs keep running, so don't leave any.

**A fail line must be exactly `{"fail": "<string>"}`.** One that doesn't parse, whose `fail` isn't a string, or that has extra keys fails the check with `the check script printed a malformed fail line: <the line, cut to 120 characters>`. That stops a broken script from passing, but the learner then sees a confusing message, so get the escaping right. A misspelt key (`{"fial": …}`) isn't a fail line at all and is ignored, so spell `fail` exactly. The same goes for spacing: a line must start with `{"fail"` exactly, so `{ "fail": "…"}` (a space after the brace) or `{'fail': …}` isn't a fail line and is ignored. Write fail lines exactly as `{"fail": "…"}`, ideally with `print(json.dumps({"fail": msg}))`, which always produces that shape. So:

- one message per line, as `{"fail": "…"}` with `fail` spelt exactly;
- inside the message, write `"` as `\"` and `\` as `\\`, and no raw newlines or tabs;
- don't paste the learner's file contents into a message. Names you chose (file names, goal names) are fine once escaped.

Python: `checkkit.report` (section 10) uses `json.dumps`, which escapes everything. Shell: use this helper, which escapes `\` and `"` and flattens newlines and tabs:

```sh
fail() { printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t' '  ' | sed 's/\\/\\\\/g; s/"/\\"/g')"; }
```

The simpler `fail() { printf '{"fail": "%s"}\n' "$1"; }` in the bundled `check.sh` (section 12.4) is safe only because its messages are fixed text with no `"` or `\`.

A script mustn't change the working copy.

### 5.6 `criteria`: named goals, for projects

```toml
[check]
type = "criteria"

[[check.items]]
name = "extra lines deleted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" extra-lines"]

[[check.items]]
name = "file matches the target exactly"
[check.items.check]
type = "file_equals"
file = "practice.txt"
expected = "…"
```

Each `[[check.items]]` has a `name` (the goal the learner sees) and a `[check.items.check]` table holding any check above. All items run every time; the lesson passes when every required goal passes (see stretch goals below). The learner sees the goal names before the first Check and each one ticks off on its own; a failure shows as `<name>: <message>`. Projects use `criteria` (section 11).

**One time budget for all the goals.** A `criteria` check has 20 s in all, across every goal, in the local app and on a server (where it keeps the response well inside the tunnel's 100 s and frees the run's slot). Each goal still has its own `timeout_secs`. When the 20 s run out, the goal that is running is stopped (on a server; locally it ends at its own `timeout_secs`) and it and every goal after it fail with `the check took longer than 20 s — is there an infinite loop?`, without running. So a learner's infinite loop costs 20 s, not 15 s for every goal in turn. Keep a project's goals well inside the budget on a slow machine: a few seconds in all.

Name goals as outcomes, in a few words: "total calculated (not typed in)". Goal names are plain text (no Markdown); the app capitalises their first letter, so refer to them in messages exactly as named.

A common shape: one check script that takes the goal as its first argument, with one item per goal (section 12.4).

**Stretch goals.** Add `optional = true` to an item (next to its `name`, above `[check.items.check]`) to make it a stretch goal. The learner sees it marked *stretch*, with ✓ once it's met and ○ until then (never ✗). It never blocks a pass, and it's counted apart, from before the first Check: "4 of 4 · stretch 1 of 1". Its message still shows under it, but not in the top-level failures. At least one goal must be required (`validate` reports `every criteria goal is optional`). Use a stretch goal for an extra a keen learner can add, never for part of the task.

### 5.7 `answers`: several answer boxes, on any screen

```toml
work_area = "answer"
project = true

[check]
type = "answers"

[[check.items]]
label = "Total bill"
match = "number"
expected = "84.5"
hint = "add the three meals before the tip."

[[check.items]]
label = "Who paid"
match = "case_insensitive"
expected = "Priya"

[[check.items]]
label = "Stretch: the word for a tip"
expected = "gratuity"
optional = true
```

One labelled box per `[[check.items]]`, in order, in an `answer` lesson (`validate` reports `an answers check needs work_area = "answer"`). Each box is checked on its own and shows as a goal, ticking off like `criteria` (section 5.6). Use it when a task collects several answers: a project then works on a phone without an editor or a script (section 11, phones). It isn't only for projects: a non-project `answer` lesson may use it too when one task has several answers to check (Security practitioner's `sla-maths` does), and it earns the usual answer-lesson XP. For a question answered with a letter, use `choice` (section 5.8), not a letter regex in a box.

| Field | Required | Meaning |
| --- | --- | --- |
| `label` | yes | What the learner sees above the box and as the goal's name. Name the thing to type, in a few words: "Total bill". |
| `expected` | yes | The right answer, as in section 5.1. |
| `match` | no | As in section 5.1: `"exact"` (default), `"case_insensitive"`, `"regex"` or `"number"`. `mode` is accepted as another spelling. |
| `hint` | no | As in section 5.1, added after a wrong answer in this box. |
| `optional` | no | `true` makes the box a stretch goal (section 5.6): an empty or wrong answer never blocks a pass. An empty stretch box shows no message. |

Each box is trimmed and matched exactly as a single `answer`. An empty required box fails with "type an answer first"; if every box is empty, the UI says so and doesn't count it as an attempt. What the learner types is saved in their working copy as they type, one save at a time with the newest typing sent next, so a reload keeps it; **Reset** is a clean start: it clears the boxes, and nothing typed before it is saved after it. Write labels the learner can tell apart without the lesson text: the goals card repeats them.

`validate` also reports an answers check with no items, a box with an empty `label`, a `regex` box whose pattern doesn't compile, and an answers check inside `criteria` (it must be the lesson's own check).

Answers lessons need `solutions/<chapter>/<lesson>/answers.toml` holding one right answer per box, in order: `answers = ["84.50", "priya", "gratuity"]` (section 9). Stretch boxes may be left out at the end; **Show answer** skips a stretch box the solution leaves empty. `validate` reports a malformed file at its own line (`solutions/…/answers.toml:2: write `answers = ["…", "…"]`, one string per box (…)`), a missing one, and one with more answers than boxes.

### 5.8 `choice`: multiple-choice questions

```toml
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "A software fault in a hospital system changes some medication doses to ten times the prescribed amount. Which security property has failed MOST directly?"
hint = "the doses are wrong, not seen or missing."

[[check.items.options]]
text = "confidentiality"

[[check.items.options]]
text = "availability"

[[check.items.options]]
text = "integrity"
correct = true
why = "The doses were changed wrongly, so the information is no longer accurate: that's integrity."

[[check.items.options]]
text = "non-repudiation"
```

(From `security-basics-2/10-ready-for-the-exam/05-practice-round`, which has eight such items.) One question per `[[check.items]]`, in order, in an `answer` lesson (`validate` reports `a choice check needs work_area = "answer"`). Each question is checked on its own and shows as a goal, ticking off like `answers` (section 5.7). Use it for every question whose answer is a letter: the learner taps an option instead of typing, on any screen, and the lesson needs no letter regex and no solution file.

| Field | Where | Required | Meaning |
| --- | --- | --- | --- |
| `label` | item | yes | The goal's name, as in section 5.7: "Item 1", or "Your answer" for a lesson with one question. |
| `question` | item | yes | The question, in Markdown: paragraphs, lists and code are allowed, rendered and sanitised like the lesson body. It's shown above the options. |
| `hint` | item | no | As in section 5.7, added after a wrong answer to this question. |
| `optional` | item | no | `true` makes the question a stretch goal (section 5.6). An unanswered stretch question shows no message. |
| `options` | item | yes | `[[check.items.options]]`, 2 to 8 of them, lettered a, b, c… in the order written. |
| `text` | option | yes | The option, in inline Markdown. Don't write the letter: the page adds it. |
| `correct` | option | no | `true` puts the option in the correct set. Defaults to `false`. |
| `why` | option | no | One plain sentence, shown under the option once the question has passed. Give every correct option one; give a wrong option one when its trap is worth explaining. |

**One or several is derived, not declared.** A question with exactly one correct option shows round buttons. One with two or more shows tick boxes headed "Choose N", N being the number correct, as exam items say "Choose two". The page won't take more than N ticks: the extra one is refused, with "Choose N: untick one first." under the question.

**Checking.** A question passes on exactly the correct set, in any order. Nothing picked on a required question fails with "pick an answer first"; anything else fails with "that isn't right", plus the hint when there is one. The message never says which picks were wrong, so a learner can't pass by elimination. The lesson passes when every required question passes.

**Stored work.** The picks are saved in the working copy's `answers.toml` as they're made, one string of letters per question: `answers = ["c", "b,d", ""]` (an empty string is no pick). Saving and **Reset** work as for `answers` (section 5.7).

**No solution file.** The key is the options marked `correct`, so a choice lesson has nothing in `solutions/`. `validate`, import vetting and the tester build the correct picks from the key; a stray `solutions/<chapter>/<lesson>/answers.toml` is reported (`… isn't used: a choice lesson's key is in the lesson`), so the two can never disagree. **Show answer** lists each question with its letters, built from the key: `Item 1: c`, `Item 2: b, d`.

`validate` also reports a choice check with no items or only optional ones, an empty `label` or `question`, fewer than 2 or more than 8 options, no correct option or every option correct, the same option text twice in a question (trimmed, ignoring case), and a choice check inside `criteria`.

**Turning a letter lesson into `choice`.** Move each question and its options from `## Try it` into the items, keeping the same correct letter, and delete the solution file. In `## Try it`, "type one letter in each box" becomes "pick an answer for each item". Keep the hidden `## Check` table's item and home-lesson columns but drop the answers, so the front matter is the only key. Bump `revision` (section 4), to 2 from the default: old typed answers and passes then stop applying.

### 5.9 `python`: a Python check script

```toml
[check]
type = "python"
script = "check.py"
args = ["q1"]
```

| Field | Meaning |
| --- | --- |
| `script` | The check script, **relative to the lesson folder**, like a `sql_rows` seed. It must stay inside the module folder and outside `solutions/`: `"check.py"` for one in the lesson folder, `"../../_lib/casecheck.py"` for a shared engine. `validate` reports one that leaves the module, reaches into `solutions/` or names no file (`script check.py isn't a file in the module`), at its line. `..` may climb to the chapter or the module folder, never above it, and an absolute path is refused. |
| `args` | Optional. The script's arguments, e.g. the goal of a criteria item (`["q1"]`, `["rows", "counted-twice"]`). In the local app `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` in them are expanded as in section 5.5; in a server sandbox they are not. |
| `timeout_secs` | Defaults to `15`, room for Python's start-up and a script run. A slower check fails with `the check took longer than N s — is there an infinite loop?`, where N is this value (on a server, at most 15). In `criteria`, the goals also share a 20 s budget (section 5.6). |

It reads the script's output exactly as `command` does (section 5.5): the fail protocol, the crash line, the malformed-line rule and the 1 MiB caps are the same. In the local app it runs `python3 <script> <args…>` with the section 5.5 working directory and environment (`MODULE_DIR`, `LESSON_DIR`, `WORK_DIR`), so a script written for `run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]` works unchanged. On a server it runs inside the sandbox, the only way learner code runs there (section 10, *On the server*). Use it for every Python check script, including `checkkit` (section 10), `sqlcheck` and `casecheck`; keep `command` for shell and Neovim checks.

### 5.10 `tool`: is the program installed? (setup lessons)

Installing the course's tools is part of the course. A setup lesson teaches the install on Windows, macOS and Linux, then checks the version the learner has. It is an `answer` lesson with a `tool` check (`validate` reports `a tool check needs work_area = "answer"`):

```toml
key = "get-set-up"           # later lessons name this in needs_setup
work_area = "answer"

[check]
type = "tool"
name = "Neovim"                       # the program as the learner knows it
command = ["nvim", "--version"]       # what prints the version
version = 'NVIM v(\d+\.\d+\.\d+)'      # one capture group around the number
min_version = "0.10"                  # the oldest that passes
```

| Field | Required | Meaning |
| --- | --- | --- |
| `name` | yes | The program's name in the failure message: `found Neovim 0.9.5; this course needs 0.10 or later`. |
| `command` | yes | The program and its arguments, run without a shell. In the local app it is mapped for the OS as a `command` check's is (on Windows `python3` becomes `py -3`, and `sh` runs in WSL), so write the macOS and Linux spelling. The page and the failure messages show it as the learner types it: a word holding a space or a character a shell treats specially goes in single quotes, so `["sh", "-c", "uname -sr"]` shows as `sh -c 'uname -sr'`. |
| `version` | yes | A regular expression with **exactly one** capture group, around the version number. Write it in single quotes (a TOML literal string) so `\d` needs no doubling. The **first** match in the output decides. |
| `min_version` | yes | Dotted numbers, such as `"0.10"` or `"3.11.4"`. |
| `display` | no | What the learner types on an OS family where it isn't `command` as written, for the "Run … and paste" box and the **Check my computer** line: `display = { windows = "py --version" }`. Keys are `windows`, `macos` and `linux` (every Linux name); a missing one shows `command`. Only shown: the check reads the output the same way, and the direct run still runs `command`, mapped for the OS. `validate` reports another key or an empty value. |

How it checks, the same in every role:

- Carriage returns are dropped first, so output pasted from Windows reads the same.
- The first match's group is the version. It and `min_version` compare part by part as numbers, a missing part counting as 0: `0.10` is later than `0.9.5`, and `0.10` equals `0.10.0`. A part like `0rc1` reads as `0`.
- No match: `no version found in that output: run nvim --version and paste everything it prints`. Too old: `found Neovim 0.9.5; this course needs 0.10 or later`.

**Two ways to run it.** The page picks one from the learner's practice OS (detected from the browser; they can choose another) and where the course runs:

| Where the course runs | Practice machine | The page shows |
| --- | --- | --- |
| Local app | Same OS, and "different computer" not ticked | **Check my computer**: the app runs `command` itself, for at most 10 s, then checks what it printed |
| Local app | Different OS chosen, or "different computer" ticked | A box: "Run `nvim --version` on the computer you'll practise on and paste what it prints", then **Check** |
| Server or phone | Any | The same box |

The direct run uses the `command` check's environment (section 5.5) in the working copy and is recorded as an ordinary Check of its output, which is kept to its first 64 KiB (ending with a note when it was cut). In a module downloaded from a server it asks the learner to trust the module first, as **Run** does; pasted output never asks. A program that isn't installed fails with `couldn't run nvim — is it installed?`, one still going after 10 s is stopped with its whole process tree and fails with `nvim --version didn't finish within 10 s: run it yourself and paste what it prints`, and output that couldn't be read in full fails with `what nvim --version printed couldn't be read in full: …`; none of these counts as an attempt. On a server a tool lesson runs (section 8.3), always from pasted output: the server never runs it, and its `POST …/tool` route doesn't exist (404).

**The solution** is a sample of real output, in `solutions/<chapter>/<lesson>/answer.txt`: paste what the command printed on a machine with a version that passes. `validate` checks it passes, and reports a `tool` check with a missing or empty field, a `version` that doesn't compile or hasn't exactly one capture group, a `min_version` that isn't dotted numbers, and a `tool` check inside `criteria` (it must be the lesson's own check).

**Install steps per OS** go in OS blocks in the lesson body (section 7.1), so each learner sees their own. **Later lessons** that need the tool name the setup lesson with `needs_setup = "get-set-up"` (section 4): until it is passed they show "Finish **Get set up** first" with a link, and still open.

An annotated setup lesson (front matter as above):

```markdown
# Get set up

## Concept

This course uses Neovim, a text editor that runs in a terminal. You need
version 0.10 or later.

## Example

<!-- os: windows -->
Open **PowerShell** and run `winget install Neovim.Neovim`.
<!-- /os -->

<!-- os: macos -->
Open **Terminal** and run `brew install neovim`.
<!-- /os -->

<!-- os: linux-apt -->
Run `sudo apt install neovim`. Older releases ship an old Neovim: check
the version below.
<!-- /os -->

<!-- os: linux-dnf -->
Run `sudo dnf install neovim`.
<!-- /os -->

<!-- os: linux-pacman -->
Run `sudo pacman -S neovim`.
<!-- /os -->

<!-- os: linux-other -->
Install Neovim with your distribution's package manager, or follow the
install guide at https://neovim.io.
<!-- /os -->

## Try it

Install Neovim, then press **Check my computer**. Practising on another
computer? Run `nvim --version` there and paste what it prints.

## Check

`nvim --version` reports 0.10 or later.
```

- Each block holds the steps for one OS and sits inside a section: headings stay outside blocks.
- Text outside the blocks ("Older releases…" aside) is for everyone: the **Try it** text covers both ways of checking.
- The Linux learner on Fedora sees the `linux-dnf` block; one on a distribution the lesson doesn't name sees `linux-other`.

## 6. `[run]`: the Run button

`[run]` has exactly one of three forms:

```toml
[run]
python = "main.py"       # a Python file of the working copy
```

```toml
[run]
sql = "query.sql"        # a SQL file of the working copy…
seed = "../../_data/cafe.sql"   # …run after this, relative to the lesson folder
echo = true              # optional: show each statement before its result
```

```toml
[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]   # any program: local app only
timeout_secs = 5
```

- **Editor lessons only.** `[run]` on any other work area is a validation error, and so is a table with none of `python`, `sql` and `cmd`, or more than one. `sql` needs `seed`; `seed` and `echo` are only for `sql`. `timeout_secs` defaults to `5`.
- **`python`** runs the file with `python3` in the learner's working copy, with the same environment as a `command` check (the section 5.5 allowlist plus `MODULE_DIR`, `LESSON_DIR` and `WORK_DIR`; empty stdin; 1 MiB per stream). On a server with the sandbox it runs there, with `/work` only, for at most `timeout_secs` capped at 10 s (section 10, *On the server*).
- **`sql`** loads `seed` (read from the module, never the working copy; the same rule as a `sql_rows` seed: inside the module, outside `solutions/`) into a fresh in-memory SQLite database, then runs the learner's file and prints each result as `sqlite3 -header -column -nullvalue NULL` prints it: a column as wide as its widest value or header, numbers right-aligned, text and `NULL` left-aligned, headers centred, columns two spaces apart, the header underlined with dashes. A statement with no rows prints nothing, and results follow each other with no blank line. With `echo = true`, each statement is printed before its result, as `.echo on` does (with comments and blank lines, as written). It needs no `sqlite3` program, and it can run on a server. The SQL is hardened as `sql_rows` is (section 5.4): no `ATTACH`, values up to 1 MiB, a statement's result capped at 10,000 rows, at most 256 KiB of SQL text (the seed file as a whole, and the learner's file), and `timeout_secs` as a deadline that covers loading the seed (a seed that runs into it shows `the lesson's data took longer than N s to load`).
  - Successful output is the same, byte for byte, as the `sqlite3` 3.54 CLI's: `tests/sql_run_format.rs` compares every bundled SQL Run with it.
  - Errors are the trainer's own: the first error prints `Error in statement N: <SQLite's message>` (for example `Error in statement 2: near "SELEC": syntax error`) and stops, where the CLI prints `Parse error near line N: …` and carries on with the next statement. A CLI dot-command such as `.tables` is an error too: Run takes SQL only.
  - Known difference: a real number that 15 significant digits don't capture exactly (`1.0/3`) shows with 15 digits locally (`0.333333333333333`), where the 3.54 CLI shows 17 (`0.33333333333333332`). Round shown values (`ROUND`, `printf`), as the bundled lessons do.
  - On a server the SQL runs in the sandbox's SQLite 3.54.1 (section 5.4) for at most `timeout_secs`, capped at 10 s, and its output is laid out by the same code. A real the SQL returns is shown as the local app shows it (15 digits), because the server formats it with the local app's SQLite; SQL that makes the text itself (`CAST(1.0/3 AS TEXT)`) shows the 17 digits of 3.54 there, the one difference in successful output. `tests/sandbox_sql.rs` compares every bundled SQL Run (starter, solution and mistakes) with the local app's.
- **`cmd`** runs the program and its arguments directly (not through a shell), in the working copy with the `command` environment; `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` in the arguments are expanded as in section 5.5. It never runs on a server, and it keeps the **whole lesson** in the local app there (section 8.3), so use it only where `python` and `sql` can't serve (the Neovim config lesson's `nvim --clean -l main.lua`).
- **On a server** the Run button shows only when the lesson runs there and its Run is `python` or `sql` (the lesson's JSON says so as `run_here`); otherwise `POST …/run` answers 409 "Do this in the local app".
- Run saves the file first. Its output is shown to the learner; if it can't be read to the end, Run says "The program's output couldn't be read." instead of showing nothing. Absolute paths to the working copy are shortened, so a traceback says `File "main.py"`.
- Run is practice: it records no progress.
- Give every editor lesson a Run when the code produces output, and tell the learner to press **Run** in the Example section.

## 7. `lesson.md`: the body

```markdown
# Arithmetic in Python

## Concept

## Example

## Try it

## Hint

## Check
```

| Heading | Required | Learner sees it? | What goes in it |
| --- | --- | --- | --- |
| `# <Title>` | yes | yes | The lesson's name. The first `# ` heading becomes the title. |
| `## Concept` | yes | yes | The one new idea (section 11). |
| `## Example` | yes | yes | A worked example, close to the task but not its answer. |
| `## Try it` | yes | yes | The task, and how to know it's finished. |
| `## Hint` | no | behind a **Hint** button | One nudge for the most likely mistake. |
| `## Check` | yes | **never** | What the check tests, in plain words, for authors and reviewers. |

- Headings must be written exactly like this: level 2 (`##`), this spelling and case. `## Example` is not `## Examples`. A missing one is a validation error (`lesson.md:11: missing `## Example` heading`). Headings inside code fences don't count.
- A section runs from its heading to the next `#` or `##` heading. `###` sub-headings stay inside their section, so a `### …` under `## Check` stays hidden too.
- The **Hint** button appears only when `## Hint` has text. Opening it is recorded and halves the lesson's XP. After a failed **Check**, a **Show answer** button appears; it asks first, then shows the solution read-only (section 9), and the pass then earns no XP.
- Any other `##` section (say `## Going further`) is shown to the learner as written.

### 7.1 OS blocks: text for one OS

Part of a body can belong to one OS: the install steps of a setup lesson (section 5.10), or a shortcut that differs between Windows and macOS. A line `<!-- os: windows -->` opens a block and a line `<!-- /os -->` closes it, each on its own line. They are HTML comments, so on GitHub the body reads as every variant in turn.

```markdown
<!-- os: windows -->
Press **Ctrl+Shift+P**.
<!-- /os -->

<!-- os: macos -->
Press **Cmd+Shift+P**.
<!-- /os -->

<!-- os: linux-other -->
Press **Ctrl+Shift+P**.
<!-- /os -->
```

- **Names:** `windows`, `macos`, `linux-apt` (Ubuntu, Debian, Mint), `linux-dnf` (Fedora), `linux-pacman` (Arch) and `linux-other` (any other distribution, or one the browser can't name).
- **Who sees what:** the learner sees the block for the OS they practise on (detected from the browser, or the one they chose) and every line outside the blocks. A Linux learner with no block for their variant sees `linux-other`; with neither, only the unmarked text. A browser can't tell Linux distributions apart, so a detected Linux is `linux-other` until the learner chooses.
- **Cover every OS:** a body with any block needs `windows`, `macos`, and either `linux-other` or all three of `linux-apt`, `linux-dnf` and `linux-pacman`.
- **No nesting, no headings:** a block can't open inside another or hold a heading of any level; put the heading above the blocks. Markers inside a code fence, or indented four spaces or more (an indented code block), are text.
- `validate` reports, at its line, an unknown name, a nested block, one that isn't closed, a `<!-- /os -->` with no open block, a heading inside a block, and a body that doesn't cover every OS.
- Blocks work in any section, the `## Hint` included. Each block is rendered on its own, so a list can't run across a block's edge.

**Markdown.** CommonMark with tables and strikethrough. Lesson HTML is escaped: raw HTML tags are shown as literal text, never run. Links work only when they start with `http:`, `https:` or `mailto:`; any other link, including a relative one such as `notes.html`, shows as plain text. That includes in-page links such as `[see the totals](#totals)`: the app routes on the `#` part of the address, so they would open "Page not found", and lesson headings have no ids to jump to. Point to another section in words instead ("see **Example** above"). `validate`, and an import's vetting (section 14.2), also refuse a link with any other scheme (`javascript:`, `data:`, `vbscript:`, `file:` and the like, however it's spelt: `JavaScript:` and `java\tscript:` count too), at its line: ``link `javascript:alert(1)` uses the `javascript:` scheme, which a lesson can't: only https:, http: and mailto: links work``. A link with no scheme isn't refused: it only shows as plain text. Of the module folder, only images in `assets/` are served to the browser (below).

**Images.** Use one when a picture explains something faster than words: a diagram of modes, a screenshot of what the learner should see, a piece of evidence in a case. Don't use one for decoration.

```markdown
![Normal mode and Insert mode: i goes to Insert, Esc comes back](assets/vim-modes.png)
```

The rules, all checked by `trainer validate` at the image's `lesson.md:<line>`:

| Rule | Detail |
|---|---|
| Location | The file sits directly in `assets/` at the module root (next to `module.toml`), and the lesson writes `assets/<file>`, whichever chapter it's in. No subfolders, no `./`, no `../`. |
| File names | Letters, digits, `.`, `-` and `_`; not starting with `.`. No spaces. The reference must match the file's name exactly, case included (`assets/Dog.png` for `dog.png` is an error even on a Mac, because Linux treats them as different files). |
| Formats | PNG, WebP or JPEG (`.png`, `.webp`, `.jpg`, `.jpeg`). The bytes are checked, not just the name, and must match the extension. SVG and GIF aren't allowed. |
| Size | At most 1 MB per file. A screenshot that's too big usually fits as WebP or JPEG. |
| Alt text | Required, in plain words. `![](assets/x.png)` is an error, and so is an image inside another image's brackets. |
| No remote URLs | `https://…`, `//…` and `data:` images are errors: lessons work offline. |

An image that breaks a rule is never shown as an image, even when `validate` isn't run: the learner sees its alt text as plain text instead. Images can go in any section, including `## Hint`. On screen an image is never wider than the lesson text; tapping it opens it full size, and **Esc** or the close button closes it. An image inside a link (`[![alt](assets/x.png)](https://…)`) stays a plain link and doesn't open full size.

*Writing alt text.* The alt text is what a screen reader says instead of the picture, and what shows if the picture can't load. Write what the picture *tells* the learner, not what it looks like: "Normal mode and Insert mode: `i` goes to Insert, `Esc` comes back" beats "a diagram with two boxes". One sentence, usually under 120 characters. Don't start with "Image of"; the screen reader already says it's an image. If the lesson text right next to it already says everything the image shows, a short label is enough ("Diagram of the two modes"). Alt text is plain text: Markdown inside the brackets loses its formatting.

*Small text in screenshots.* Evidence screenshots (an email, a catalogue page, a slide footer) often carry text that is small on a phone. When an image holds a detail the learner needs, the lesson says "Tap the image to enlarge it" and repeats the key content in the text next to it, so nobody has to squint to solve the task.

*Working in dark and light themes.* The app has dark and light themes, and the same image shows on both. Give every image its own solid background, light or dark, rather than a transparent one: black lines on a transparent background vanish on a dark theme, and white lines vanish on a light one. Use strong contrast between lines and background, text at least as large as the lesson text when shown at the width it's drawn at, and don't rely on colour alone to tell parts apart (label them). The app adds a thin border and rounded corners, so don't draw your own frame.

**Writing.** Australian English, plain, friendly and short. Explain each new term the first time it appears. Never say "on the right" or "on the left": on phones and tablets the lesson and the work area are two tabs, **Lesson** and **Work** (answer lessons instead show the lesson text with the answer boxes below it, in one scrolling column). Say "the editor", "the terminal" or "the Neovim panel". **Button names are always bold**, spelt as on screen: **Run**, **Check**, **Reset**, **Reopen**, **Hint**, **Show answer**. **Name a chapter by its title in bold** (**Your config file**), never by its number ("chapter 1", "ch1"), in lesson text, goal names and starter comments alike: the folder number is for authors, and a learner may meet the chapters out of order. A chapter title inside a goal name is plain text, since goal names have no Markdown.

**Keep inline code short.** Inline code doesn't wrap well on a phone: keep an inline span under about 35 characters. A longer command or path goes in its own fenced block, which scrolls inside itself.

## 8. Work areas

One per lesson.

| `work_area` | The learner sees | Use for | Check with |
| --- | --- | --- | --- |
| `answer` | A text box; Enter or **Check** submits. With an `answers` check, one labelled box per answer; Enter moves to the next box. With a `choice` check, each question with its lettered options to tap. With a `tool` check, a box for pasted output or **Check my computer** (section 5.10). On phones the boxes sit below the lesson text in one column, with no tabs, so the learner can scroll up to the data while answering. | Concept lessons: predict the result. Projects that collect several answers. Setup lessons. | `answer`, `answers` (section 5.7), `choice` (section 5.8) or `tool` (section 5.10) |
| `editor` | A code editor on `editable[0]`, saved on Ctrl/Cmd-S and before every Run and Check. **Run** if the lesson has `[run]`. | Writing code. | `command` (with checkkit for Python), `file_equals`, `file_contains`, `sql_rows` |
| `terminal` | A real shell, the clean **course shell** (section 8.1), whose working directory is the working copy. | Shell commands. | Checks that look at files in the working copy |
| `story` | A choose-your-own-adventure: scenes with two to four choices each, a notebook of facts found, and, after a good ending, a final question. | An adventure (section 15). | `answer` only: the final question |
| `neovim` | `nvim --clean -n -- <editable[0]>` in a terminal (with `nvim_config = "lesson"`, `nvim -n` in a sandbox: section 8.2). **Reopen** after quitting. | Vim motions and editing; Neovim configuration (section 8.2). | `file_equals`, or `criteria` for projects. Lesson mode: `command` with the section 8.2 recipe |

- **Editor highlighting** comes from the file extension: `.py`, `.sql`, `.rs`, `.lua`, `.toml`, `.md`. Anything else is plain text.
- **Neovim** starts with `--clean` (the learner's own config never loads) and `-n` (no swap file). The learner saves with `:w` or `:wq`, then presses **Check**. A lesson with `nvim_config = "lesson"` drops `--clean` and loads the working copy's config instead; the learner saves with `:wq` and presses **Reopen** to start Neovim again with the change, then **Check**. Its checks start a headless Neovim through the section 8.2 recipe; try them with `trainer check`.
- Terminal and Neovim open on phones with a notice that they work best on a computer with a keyboard.

### 8.1 Terminal lessons

**Checks see only the working copy, not what was typed.** A task must leave its result in the working folder: a file created, moved or edited, or output saved to a file with `>`. The working copy keeps whatever the learner made until **Reset**.

**Fixture files go in `editable`.** Only files listed in `editable` are copied into the working copy, so every file and folder the task needs to exist at the start (say `garden/notes.txt` and `garden/plants.txt`) must be listed there, even though the learner isn't meant to edit them.

- An empty folder can't be a starter. Give each folder at least one file; `editable = ["docs/notes.txt"]` creates `docs/`.
- State that isn't plain files (a Git repository, an empty folder, a link) comes from a `[setup]` command instead (section 8.1.1).
- Order doesn't matter: the terminal opens in the working copy whatever the list says.
- `editable` can be left out; the working copy then starts empty, and **Show answer** shows only the files the solution creates, marked "(new)" (section 9). With none, it has nothing to show (the solution endpoint returns 404), so the Hint must carry the weight.
- The terminal UI doesn't show the list. The learner finds the files with the commands you teach.
- Files the learner creates don't need to be listed: **Show answer** lists every file the solution adds, marked "(new)" (section 9). If you do list one (with a starter, such as an empty placeholder), Show answer shows the solution's version of it in the starter's place. The placeholder must still fail the check.
- **Show answer shows every `editable` file**, fixtures included, then the solution's new files. Keep both short (two or three files each) so the answer stays readable. A project may list more when every file is one line (the shell `tidy-the-downloads` project lists six of each).
- **No dotfiles in a solution** other than `.removed`: a module download carries no other dotfile, so a `.keep` placeholder would vanish. Hold an empty folder open with a plain file instead (`recipes/soups/keep.txt`).
- **A `chmod` task** sets its modes in `solutions/<chapter>/<lesson>.modes`, beside the solution folder, not in it (section 9). The learner's own working copy starts with the modes the starter files have on disk (a downloaded module's are usually `rw-r--r--`, depending on the installer's umask), so a starter must not already have the mode the task asks for.

**The course shell.** Terminal lessons never run the learner's own `$SHELL` or its startup files. Every learner gets the same clean shell:

- **Program:** `/bin/zsh -f` on macOS; elsewhere `bash --noprofile --norc` if bash is installed, else `/bin/sh`. None of them reads a startup file (`~/.zshrc`, `~/.bashrc`, `~/.profile`, `$ENV`), so there are no aliases (`ls` is the system's own `ls`: no icons, no colours), no custom key bindings and no plugins. It's not a login shell. zsh still reads `/etc/zshenv` if the machine's administrator created one (stock macOS has none), so a managed Mac may differ.
- **Environment:** built from an allowlist, not inherited: `HOME`, `USER`, `LOGNAME`, `LANG`, `LC_*` and `TMPDIR` are kept. `TERM` is `xterm-256color`, `COLORTERM` is `truecolor` (the terminal draws 24-bit colour), `SHELL` names the course shell, and `PATH` is `/usr/local/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin` followed by the app's own `PATH` without its relative entries (`.`, `bin`). Everything else is dropped, including `EDITOR` and `VISUAL` (which would put zsh in vi mode), `CDPATH` (which would change where `cd` goes), `PROMPT_COMMAND` and `CLICOLOR_FORCE`. `INPUTRC` is `/dev/null`, macOS bash's "default shell is now zsh" notice is silenced, and `HISTFILE` is `/dev/null`, so the learner's real history is never written.
- **Prompt:** the working folder's name then `$ ` (`apples $ `) in zsh and bash; just `$ ` in sh.
- **Neovim lessons** get the same allowlist (plus the app's `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME` and `XDG_CACHE_HOME`), on top of `--clean`. `XDG_CONFIG_DIRS` and `XDG_DATA_DIRS` point at `<working copy>/.xdg-none`, a folder that's never made, so no plugin from `/etc/xdg`, Homebrew's `share/nvim/site` or a terminal's own folder loads, and `NVIM_LOG_FILE` is `/dev/null`, so Neovim writes no log. With `nvim_config = "lesson"`, none of the app's `XDG_*` is kept: the sandbox's own six are set instead (section 8.2). Neovim's `'shell'` is the course shell too (`/bin/zsh -f` on macOS), so `:!ls` and `:terminal` don't read the learner's startup files either.

So:

- the shell itself is predictable, but the system tools differ (macOS's BSD `ls` versus GNU `ls` on Linux): write checks that compare names, not layout. For saved `ls` output, compare the set of words, ignoring order, spacing, columns, colour codes and long-listing details where you can;
- in each terminal Example, add a line such as "Your prompt and paths will look different." Show the prompt in examples as `$ `.

**Tasks whose result is an absolute path (`pwd`).** The working copy is somewhere different for each learner, and in `validate` it's a random temporary folder. The validator copies solution files byte for byte: it doesn't run commands and doesn't substitute `$WORK_DIR`. So a solution can never hold the real absolute path, and a check that compares a saved path with `$WORK_DIR` fails the solution. Use one of these instead:

1. **Ask a prediction, in an `answer` lesson.** "You're in `/home/sam` and type `cd music`. What does `pwd` print now?" with `expected = '/home/sam/music/?'` and `match = "regex"`. This tests the idea exactly and needs no real path.
2. **Check relative facts in a terminal lesson.** Have the learner run `pwd > here.txt` inside the target folder. The check then tests that `here.txt` exists **in that folder** (proof the learner went there), that it holds one line, that the line starts with `/`, and that it ends with the path relative to the working copy (`/garden/roses`). The solution's `here.txt` holds any made-up path with that ending, such as `/home/learner/work/garden/roses`.

Option 2 accepts a typed-in path with the right ending. That's the limit of what can be checked, so put the real evidence in where the file is, not what it says, and say so in `## Check`.

### 8.1.1 Setup: a working copy that isn't only files

Some tasks start from state no starter file can carry: a Git repository with its history, say, which lives in a `.git` folder, and a module download carries no dotfiles. A terminal lesson can declare a setup command that builds that state in the working copy:

```toml
+++
key = "first-commit"
work_area = "terminal"
editable = ["pancakes.md"]

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]
timeout_secs = 10

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
+++
```

| Field | Meaning |
| --- | --- |
| `run` | The program and its arguments, exactly as a `command` check's `run` (section 5.5): run directly, not through a shell, with `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` expanded, in the working copy, with the same environment allowlist, and on Windows with `sh` run inside WSL, where the terminal runs. |
| `timeout_secs` | Defaults to `10`; 1 to 60. A setup still running then is stopped and fails. |

- **When it runs.** Once, in a fresh working copy, after the starter files are copied: in the local app just before the lesson's terminal first opens, so the learner never sees the folder without it. **Reset** deletes the working copy, and the terminal, which opens again after a reset, runs the setup again. Nothing else runs it: making a working copy for sync or for reading a file only copies the starters, and **Check** before the terminal has ever opened checks the starters alone (so it fails, as a starter does).
- **It always starts fresh, so it needn't be safe to run twice.** The app keeps a marker beside the working copy (never inside it, so `ls -a` and `git status` don't show it) until the setup succeeds. If the app quits mid-setup, the next open deletes the half-made copy and starts again.
- **Exit 0 succeeds.** Anything else, a timeout or a program that can't start removes the working copy, and the terminal panel says `This lesson's setup didn't work: <reason>`, the reason being the last line the setup printed (to stderr, else stdout), with **Reopen** to try again. Print a clear last line when a script stops on purpose: `echo "git isn't installed" >&2; exit 1`.
- **Trust.** A downloaded module's setup is its code, so the first open of such a lesson's terminal asks the learner to trust the module, as a lesson-mode Neovim does.
- **Where it runs.** Terminal lessons are local-app only (section 8.3), so a setup never runs on a server, and a lesson with one is a **Computer** lesson on a phone. `validate --sandbox` skips it, named.
- **`validate` runs it too** (section 9), before the starter's check, before the solution is laid over the starter, and before each should-fail answer. Since a setup's result isn't files, the solution is usually its commands: `<lesson>.steps.sh` (section 9).
- **`trainer start <module> <key> --work DIR`** makes a working copy as the app does (the starters, then the setup) in a new or empty folder, so you can try the check on it with `trainer check` (section 8.2). It exits 0 when it's ready, 1 when the setup fails (the folder is left as the setup left it, to look at) and 2 on a usage or load error.
- **Changing a lesson in use.** Learners who opened the lesson before it had a setup keep their working copy: bump its `revision`, and say in the module's notes that they should press **Reset**.
- **Older apps.** An app before the setup hook doesn't know `[setup]` and refuses the whole module when it loads it (`unknown key `setup``), so it never shows a lesson without its repository. Import a module that uses it only on a server, and to learners whose apps, carry the hook (CHANGELOG).

**Git lessons.** The Git course's setups share `modules/git/_lib/`. Set the commit identity in the repository only (`git config user.name …`, never `--global`), run with `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1` so the learner's own Git settings can't change the history you make, and use fixed `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE`, so a seeded commit has the same hash on every computer. A remote is a bare repository inside the working copy, reached by a relative path, so nothing leaves the lesson's folder.

### 8.2 Neovim config lessons (`nvim_config = "lesson"`)

**When to use it.** For lessons about Neovim's own config and plugins: options, keymaps, autocommands, `require`, packages. Motion and editing lessons stay `"clean"` (leave `nvim_config` out), so no config can change what they teach.

The F-numbers in this section (F2, F12, …) name facts measured on Neovim 0.12.6. Each one is explained under **Verified Neovim behaviours** below, so this section reads on its own.

**The sandbox.** Neovim runs as `nvim -n` (no `--clean`), with its XDG folders pointing into the lesson's working copy, so it loads the lesson's `init.lua` and never the learner's own `~/.config/nvim`:

| Variable | Folder in the working copy | Holds |
| --- | --- | --- |
| `XDG_CONFIG_HOME` | `config/` | `config/nvim/init.lua` (the learner's config), `config/nvim/lua/*.lua`, and optionally `config/nvim/pack/…` |
| `XDG_DATA_HOME` | `data/` | `data/nvim/site/pack/<group>/{start,opt}/<plugin>/…` (plugins the lesson ships) |
| `XDG_STATE_HOME` | `state/` | Neovim's own shada and log. Never a starter or solution file. |
| `XDG_CACHE_HOME` | `cache/` | Neovim's own cache. Never a starter or solution file. |
| `XDG_CONFIG_DIRS`, `XDG_DATA_DIRS` | `.xdg-none` (never created) | Nothing: no system or Homebrew folder joins the runtime path, so every machine sees the same one. |

**Starters are `editable` files at those paths, and only `editable` files reach the sandbox.** The working copy is made by copying the files listed in `editable` (section 9), and nothing else in the lesson folder, so every file Neovim must find at start is listed, plugin files included:

```toml
editable = [
  "config/nvim/init.lua",
  "data/nvim/site/pack/course/opt/greet/lua/greet/init.lua",
  "data/nvim/site/pack/course/opt/greet/plugin/greet.lua",
]
```

- `config/nvim/init.lua` comes **first**: Neovim opens `editable[0]`.
- A plugin the lesson ships goes under `data/nvim/site/pack/<group>/start/<name>/` (loads at start) or `…/opt/<name>/` (waits for `:packadd`). `config/nvim/pack/<group>/{start,opt}/<name>/` works the same (F11, F23). List each of its files. A file left out of `editable` is never copied, and the plugin is simply missing.
- `state/` and `cache/` are never listed, and nothing in a solution goes there.
- **Show answer** lists every `editable` file, shipped plugins included, so keep a shipped plugin to two or three short files.

**What the learner sees.** The Neovim panel opens `editable[0]` with the lesson's config already loaded. A change takes effect only when Neovim starts again: after `:wq`, press **Reopen**. Every Try it says so. Opening the panel runs the module's starter config and plugins, so a module downloaded from a server asks the learner to trust it first, as **Run** does. **Reset** deletes the working copy, which clears `state/` and `cache/` too. The panel's own colours are set after `init.lua`, so a colour scheme in the lesson's config is overridden: don't write a lesson about colour schemes.

- **Neovim's current folder is the working copy**, so paths in a Try it are relative to it: `:e config/nvim/lua/settings.lua`, `:e data/nvim/site/pack/mine/start/hello/plugin/hello.lua`.
- **A Try it that opens a second file says how to come back**: `:e config/nvim/init.lua`, or `:wq` then **Reopen** (which opens `editable[0]` again). Never leave the learner in the second file with no way back stated.
- **A starter that errors at start says so.** When a lesson's starter is meant to fail (a `setup` before its `:packadd`), the Try it says that Neovim shows the error at the bottom and waits for `Enter` before the file opens.
- **Replay the Try it's try-it-out steps too, on the solution.** A step such as "go to the empty line at the bottom" must still be true after the task is done, use only allowed keys, and leave the config passing. Prefer a scratch file (`:e test.txt`) to editing `init.lua` for a test drive. A test drive before pack-start (the home of `:e`) runs in `init.lua` on a comment line; "prefer `:e test.txt`" applies once `:e` has its home.

**The check recipe.** A check gets the same six variables, so an `nvim` it runs loads the lesson's config, never the learner's. (A check in any other lesson sees no `XDG_*` at all.) Neovim exits 0 even when `init.lua` or the check script fails (F12), so the recipe ends in `cquit 3`: the check script quits Neovim itself when it's done, and if it crashes, or is missing, Neovim reaches `cquit 3` and exits 3, which fails as "the check script crashed: …" (F20). `-n -i NONE` and `NVIM_LOG_FILE=/dev/null` stop the check writing a swap file, shada or log into the working copy. In a lesson-mode lesson, a `command` check also **passes only when its output includes the done line** `{"done": true}`, which the helper's `done()` prints last. Neovim exits 0 when the learner's config quits it, at start-up (`vim.cmd("qall!")`, `os.exit(0)`, `cquit 0`, an autocommand that quits) or during the check (a mapping that runs `os.exit()`), so without the done line those would pass. They fail as "the check didn't finish — does your init.lua quit or exit?". Any other script a lesson-mode check runs must print that line last too. Copy the recipe exactly:

**The check, in `lesson.md`:**

```toml
[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
```

A project gives each goal the same command with `GOAL=<name>` in front, and one `check.lua` reads `os.getenv("GOAL")`:

**A goal's check, in a project's `lesson.md`:**

```toml
[[check.items]]
name = "line numbers show in a file"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=numbers NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
```

Every check script uses the helper `_lib/nvimcheck.lua`. Copy this file into your module's `_lib/` **unchanged** (decision 14: one copy per module; `cargo test` fails if a module's copy differs from this one). A module may keep its own Lua helpers in `_lib/` beside `nvimcheck.lua`, which stays unchanged. Load `nvimcheck.lua` once per check. Each `dofile` adds its own `VimLeavePre` autocommand, so a helper that needs it takes it from the caller or exports its copy. It provides:

- `fail(msg)`: prints one fail line, through `vim.json.encode`, so any message is safely escaped;
- `start_error()`: the error that stopped the config at start-up, as `init.lua:2: <Neovim's message>` (the path trimmed to the file and line), or `nil` (F12). Only an error with a file and line counts, so a `silent!` command that failed (which still sets `v:errmsg`) isn't reported;
- `press(keys)`: types keys as the learner would, mappings included, `<Space>`, `<CR>` and `<Esc>` written as in a mapping, and waits until they're done (F15);
- `scratch(lines, ext)`: opens a new file outside the working copy (from `vim.fn.tempname()`) holding `lines`, and returns its path; `ext` defaults to `"txt"`;
- `done()`: prints the done line, then ends the check with `vim.cmd("qall!")`. Always the last line (F20). Without it the check fails.

When a mapping or command in the learner's config quits Neovim during the check (`<cmd>q!<cr>`, `cquit 0`), the helper also prints a plainer fail line: "Neovim quit before the check finished: something in your config quits Neovim". It can't see `os.exit()`, which skips autocommands; that one fails as "the check didn't finish".

**`_lib/nvimcheck.lua`:**

```lua
-- nvimcheck: helpers for the check.lua of a nvim_config = "lesson" lesson.
-- Load it with dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua").
-- Every fail line goes through vim.json.encode, so any message is safe.
local M = {}

local finished = false

-- A check passes only once done() has printed the done line, so anything
-- that ends Neovim early fails. When a mapping or command quits Neovim
-- during the check, say so more plainly. A crash (the recipe's cquit 3)
-- exits non-zero and stays a crash. os.exit() skips this; the missing done
-- line still fails it.
vim.api.nvim_create_autocmd("VimLeavePre", {
  callback = function()
    if not finished and vim.v.exiting == 0 then
      M.fail("Neovim quit before the check finished: something in your config quits Neovim")
    end
  end,
})

-- One problem for the learner.
function M.fail(msg)
  io.stdout:write(vim.json.encode({ fail = msg }), "\n")
end

-- The error that stopped the config at start-up, as "init.lua:2: <message>",
-- or nil. Neovim still starts after one, so always look here first. Only an
-- error with a file and line counts: a silent! command also sets
-- v:errmsg, but the config carried on.
function M.start_error()
  local text = (vim.v.errmsg or ""):gsub("\r", "")
  -- Neovim 0.10 says "E5112: Error while creating lua chunk: ", later ones
  -- "E5112: Lua chunk: ". The file name ends at / or, on Windows, \.
  local first = text:match("[^\n]*"):gsub("^E%d+: [%a ]-[Ll]ua chunk: ", "")
  local at, what = first:match("^%S-([^/\\%s]+%.lua:%d+): (.*)$")
  if at then
    return at .. ": " .. (what:gsub(":$", ""))
  end
  -- A vim.cmd() error starts in Neovim's own code; the config's line is in
  -- the stack traceback.
  at = text:match("\n%s*%S-([^/\\%s]+%.lua:%d+): in ")
  what = first:match("Vim%b():E%d+:.*$") or first:match("Vim:E%d+:.*$") or first
  return at and (at .. ": " .. what) or nil
end

-- Presses keys as if typed, mappings included, and waits until they're done.
-- Insert mode is always ended afterwards, so test what the keys did.
function M.press(keys)
  vim.api.nvim_feedkeys(vim.api.nvim_replace_termcodes(keys, true, false, true), "tx", false)
end

-- Opens a new file outside the working copy holding lines (a list of text)
-- and returns its path. ext is the file's extension, "txt" by default.
function M.scratch(lines, ext)
  local path = vim.fn.tempname() .. "." .. (ext or "txt")
  vim.fn.writefile(lines, path)
  vim.cmd.edit(vim.fn.fnameescape(path))
  return path
end

-- Ends the check: prints the done line, without which the check fails,
-- then quits. Always the last line.
function M.done()
  finished = true
  io.stdout:write(vim.json.encode({ done = true }), "\n")
  vim.cmd("qall!")
end

return M
```

A lesson's `check.lua` sits in the lesson folder (never in `editable`) and loads the helper by `MODULE_DIR`:

**A lesson's `check.lua`:**

```lua
-- Checks the options lesson: line numbers on, and tabs 4 columns wide.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")

local err = nc.start_error()
if err then
  local file, line, what = err:match("^(.-):(%d+): (.*)$")
  nc.fail("Neovim stopped reading " .. file .. " at line " .. line .. ": " .. what)
  return nc.done()
end
if vim.o.number ~= true then
  nc.fail("line numbers are still off: set number to true, without quotes")
end
if vim.o.tabstop ~= 4 then
  nc.fail("tabs aren't the width the task asks for: give tabstop a number, without quotes")
end
nc.done()
```

`return nc.done()` stops the script there, so nothing after it runs on a config that didn't load. A script that ends without `done()` fails as "the check script crashed: it ended without calling done()". A crashing one fails as "the check script crashed: <the Lua error>", the line before the stack traceback; to see the whole traceback, run the recipe's `nvim …` command in the sandbox form with the working copy as the current folder.

**Try every check with `trainer check`.** It runs one lesson's check on a folder exactly as **Check** does (the same `MODULE_DIR`, `LESSON_DIR`, `WORK_DIR` and sandbox), prints `{"passed": …, "failures": […], "criteria": …}`, and exits 0 on a pass, 1 on a fail and 2 on a usage or load error. It never touches the app's data folder or progress, and it doesn't copy starters: `--work` must be a folder you made. For a lesson with `[setup]` (section 8.1.1), make it with `trainer start modules/<id> <key> --work "$W"`, which copies the starters and runs the setup as the app does. `trainer check` needs no special environment: it sets the sandbox itself (a fake `HOME` is still wise for any other `nvim` you run). The routine, from the repository (`cargo run -q -- check` if `trainer` isn't installed), is two lines: copy the starter, then apply your variant and check it. List the lesson's `editable` paths after `in`, exactly as `lesson.md` has them: like the app, the routine copies only those, so a plugin file missing from `editable` is missing here too:

```sh
L=modules/<id>/<chapter>/<lesson>; W=/tmp/nvim-try; rm -rf "$W"; for f in config/nvim/init.lua data/nvim/site/pack/course/opt/greet/plugin/greet.lua; do mkdir -p "$W/$(dirname "$f")" && cp "$L/$f" "$W/$f"; done
printf 'vim.o.number = true\nvim.o.tabstop = "4"\n' > "$W/config/nvim/init.lua" && trainer check modules/<id> <key> --work "$W"
```

**Keep `--work` folders outside the module folder**: `/tmp/nvim-try` as above, or the scratch folder you were given. Never make them inside `modules/<id>/`, where they would ship with the module (or be read as a chapter). The same goes for key-replay copies and probe files.

For the solution, lay it over the starter instead of the `printf`: `cp -R modules/<id>/solutions/<chapter>/<lesson>/. "$W/"`. An answer lesson takes `--answer "<text>"` and any empty folder. A downloaded module's code-running checks are refused (the app asks for trust; `trainer check` can't), and so is every code-running check in a build without `local`. `validate` treats a downloaded module (a folder `<data>/modules/<id>@<version>`) the same way: it runs the static checks and the checks that run nothing, then says which checks it didn't run and why, and exits 2. A module folder anywhere else is an author's, and runs as before.

**Rules.**

- **Report the start-up error first.** Neovim keeps going after an error in `init.lua`, with the rest of the file skipped (F12), so every check, and every goal of a project, starts with `start_error()` and stops there if there is one. In a project, the goal "starts without errors" shows Neovim's message; every other goal fails with one line pointing to that goal ("fix the start-up error first: see starts without errors"), so the message appears once. `start_error()` can name a file other than `init.lua` (`settings.lua:4`, a plugin's file): word the lead-in from the file name. Word the start-up lead-in as "Neovim stopped reading <file> at line N: <message>" (F12), as the sample `check.lua` above does. For an error inside a required file, name the innermost file and line.
- **A goal tests its own part, alone.** When a project goal says *where* something lives (a file, a plugin, a function), prove the thing comes from there: reset what it sets, then run that part again (`package.loaded.settings = nil; require("settings")`, with the options first set back to Neovim's defaults). A goal that only reads the final state passes when the same lines sit somewhere else, so "settings in lua/settings.lua" would pass with an empty `settings.lua` and the options still in `init.lua`. For a `plugin/` file, clear what it sets and re-run the start scripts listed by `vim.fn.getscriptinfo()`. Try the variant "the part is empty, and the effect comes from elsewhere": it must fail that goal. "A goal tests its own part, alone" applies to a lesson's single check as well as to project goals.
- **A running project tests a carried-over goal the same way in every chapter.** After any reset, judge the result with the earlier chapter's own goal check (the same helper), not a new value comparison, so work that passed before still passes.
- **A follow-on failure names its cause.** When a goal fails only because another goal failed (`<leader>w` does nothing because the leader isn't Space), say so and name that goal ("the leader isn't Space yet: see the leader goal"), rather than suggest a fix the learner already made.
- **A check may read the learner's files to choose its wording, never to pass.** Reading `init.lua` to tell "text needs quotes" from "not the value the task gives" is fine; a pass always comes from what Neovim did.
- **Test behaviour, not spelling.** Press the keys and look at what happened; write a scratch file and read it back from disk. Never compare a mapping's right-hand side with the text you expect: `<cmd>w<cr>`, `:w<CR>`, `:write<cr>` and a Lua function all save.
- **Never write into the working copy** (F17). Use `scratch()` for files, keep the recipe's flags, and never use `vim.loader` in a starter or a solution (it writes `cache/nvim/luac/*`). The one exception is Neovim's own: at start it creates the empty folder `data/nvim/` if it's missing, in the panel and in a check alike; it never writes a file there.
- **Accept every form that works.** `vim.opt.tabstop = 4` and `vim.cmd("set ts=4")` as well as `vim.o.tabstop = 4` (F13); `vim.cmd.packadd("x")` and `vim.cmd("packadd x")` (F8); a plugin under `data/nvim/site/pack` or `config/nvim/pack` (F11, F23).
- **No fail message gives the value away** or pastes the learner's file. Neovim's own error text in `start_error()` is fine.
- **Never run a bare `nvim`.** With no XDG variables, Neovim reads your own `~/.config/nvim` (F3). Use `nvim --clean …`, the sandbox form (`env -i HOME=<fake home> PATH="$PATH" XDG_CONFIG_HOME=<dir>/config XDG_DATA_HOME=<dir>/data XDG_STATE_HOME=<dir>/state XDG_CACHE_HOME=<dir>/cache XDG_CONFIG_DIRS=<dir>/.xdg-none XDG_DATA_DIRS=<dir>/.xdg-none nvim …`), or `trainer check`.

**Verified Neovim behaviours an author will trip over** (Neovim 0.12):

The other F-numbers cited in this section, in a line each:

| Fact | What was measured |
| --- | --- |
| F2 | `nvim --clean` ignores the lesson's `init.lua` even with the XDG variables set, so lesson mode drops `--clean`. |
| F3 | With no XDG variables set, Neovim reads `$HOME/.config/nvim/init.lua`: the learner's own config. |
| F8 | `:packadd greet` finds `pack/*/opt/greet` under the sandbox's data folder; `vim.cmd.packadd("greet")` and `vim.cmd("packadd greet")` both work. |
| F11 | `pack/*/opt/<name>` under `config/nvim/pack` works with `:packadd` too. |
| F15 | Checks can test behaviour headless: `nvim_feedkeys(…, "tx")` runs mappings (`<Space>h` sets a flag; `jk` leaves Insert mode), and a `BufWritePre` trim on a temp file is on disk after `:write`. |
| F17 | A probe run with `-n -i NONE` and `NVIM_LOG_FILE=/dev/null`, and no `vim.loader`, writes nothing into the working copy; `vim.loader.enable()` writes `cache/nvim/luac/*`. |
| F20 | `-c "luafile X" -c "cquit 3"`, where X ends with `qall!`: a good X exits 0; a crashing or missing X exits 3. |
| F23 | A start package under `config/nvim/pack/<group>/start/` loads at start too. |
| F24 | `vim.g.mapleader = "<Space>"` is the literal text `<Space>`, so `<leader>n` isn't Space then `n`; `Q` mapped to `":w"` without `<cr>` never writes the file. |

- **F6, the runtime path.** A start package is **not** in the `'runtimepath'` option string, but **is** in `vim.api.nvim_list_runtime_paths()`. After `:packadd`, the opt plugin is in the option too. Teach "the folders Neovim searches" with `nvim_list_runtime_paths()`, never by reading the option.
- **F9, a `:packadd` typo.** Inside `init.lua`, `vim.cmd.packadd("gret")` raises `E919: Directory not found in 'packpath'`. The same typo after start-up is silent. A Hint must not claim a typo is always reported.
- **F12, errors still exit 0.** A syntax error stops the whole file; a runtime error stops the rest of it (`number` set, then `tabstop = "four"` fails, and the lines after it never run). The message is on stderr and in `vim.v.errmsg`, which is what `start_error()` reads. Neovim still opens, so a learner may not notice: the check must say so.
- **F13, text needs quotes.** `vim.o.signcolumn = yes` (no quotes) is **silently** ignored: `yes` is an unset Lua name, so the value is `nil`, and `signcolumn` stays `auto`. Give that its own message ("signcolumn is still auto: text needs quotes"), but only when the option is still its default (`auto`) and the config names it. A quoted but different value (`"no"`) gets "signcolumn isn't the value the task gives", without the value. Where the task is a behaviour ("always shown"), accept every value that does it (`yes` and `yes:<n>`). `vim.o.number = "true"` errors (`expected boolean, got string`), and so does `vim.o.Number` (`Unknown option 'Number'`). The same holds for any text value, an option or a plugin choice: when the value is still the default and the learner's file names the choice, say "text needs quotes" rather than "not set" (`setup({ name = Sam })` leaves greet's default name, because `Sam` is an unset Lua name).
- **F14, leader order.** `vim.g.mapleader` must be set **before** the mappings that use `<leader>`: a mapping made earlier uses `\`, and Space then the key does nothing. Name that in the message. `vim.g.mapleader = "<Space>"` is the literal text `<Space>`, not a space (F24).
- **F16, `print` under `-l`.** `nvim -l main.lua` writes `print` output to **stderr**, not stdout, and without `--clean` it can `require` the learner's own installed plugins.
- **`press()` always ends Insert mode.** It types with `feedkeys(…, "tx")`, which leaves Insert mode once the keys run out, so the mode afterwards is always Normal, mapping or not. Test what the keys did instead: after `press("ihello jkdd")`, a working `jk` mapping leaves an empty line (`dd` ran in Normal mode), and a missing one leaves `hello jkdd`.
- **F28, `press()` with `<Tab>` writes a file.** In Neovim 0.12, `<Tab>` in Insert mode loads the snippet and LSP code, which creates `state/nvim/lsp.log` in the working copy, even with the recipe's flags. Test tab width with `vim.fn.strdisplaywidth("\t")` (8 by default, 4 after `tabstop = 4`) and indents with `>>`, never by pressing `<Tab>`.
- **`vim.fn.readfile` throws on a missing file.** A `BufWritePre` autocommand that errors aborts the write, so the scratch file never reaches the disk. Read it back with `pcall(vim.fn.readfile, path)` or check `filereadable` first, and give the failure its own message ("writing a file gave an error: check your autocommand"). A check must survive an aborted write: it fails with that message, never with "the check script crashed".
- **F15, the trim test.** Put the trim test's lines into a new buffer (`nvim_buf_set_lines`), not a file that is then `:edit`ed, or a `BufReadPost` autocommand would pass.
- **Enter after a `--` comment line continues the comment in Lua files** (`formatoptions` is `jcroql`: Enter on `-- c`, then typing `abc`, gives `-- abc`). Starters give empty lines under comments, and a Try it that has the learner press Enter says to type only code lines.
- **Neovim 0.12 has default mappings** (`:help default-mappings`, e.g. Visual-mode `Q`). When asking "is it mapped in another mode?", ignore Visual modes or compare with a starter baseline.
- **A headless replay never shows the start-up "Press ENTER" prompt**, so drop that `Enter` from the replay.
- **In a replay, type a literal `<` as `<lt>`**, and pass `do_lt = true` (`nvim_replace_termcodes(keys, true, true, true)`): `<lt>cmd>w<lt>cr>` then types `<cmd>w<cr>`. With `do_lt = false` it types `<lt>` itself, and a bare `<cmd>` becomes the key, not the text. (A `call feedkeys("…", "tx")` replay types `<cmd>` as plain text and needs neither.) `press()` uses `do_lt = false`, so a check can't type a literal `<…>` with it.
- **`silent!` still sets `v:errmsg`.** `vim.cmd("silent! colorscheme nosuch")` leaves an error in `v:errmsg` although the config carried on. `start_error()` ignores a message with no file and line, but don't use `silent!` in a starter or a solution: hide a failure with `pcall` instead.

**Editor Lua lessons.** A plain-Lua lesson (no Neovim panel) is an `editor` lesson on `main.lua` with `[run] cmd = ["nvim", "--clean", "-l", "main.lua"]`: never plain `-l`, which can load the learner's plugins (F16). `print` output arrives on **stderr**, which **Run** shows and the check must read. The check is a Lua script run the same way, with `NVIM_LOG_FILE=/dev/null` so Neovim writes no log into the learner's home folder. It runs the learner's file with `vim.system`, reads its stderr, and writes fail lines to stdout with `io.stdout:write` (its own `print` would go to stderr). An editor lesson isn't lesson mode, so it needs no done line: a crash under `-l` exits 1 and fails as a crash.

**The check, in an editor Lua lesson's `lesson.md`:**

```toml
[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --clean -l \"$LESSON_DIR/check.lua\""]
timeout_secs = 10
```

**An editor Lua lesson's `check.lua`:**

```lua
-- Checks the print lesson: main.lua prints "Tabs are <width> columns wide",
-- worked out from width. Runs as nvim --clean -l, where print goes to
-- stderr, so fail lines are written to stdout with io.stdout:write.
local function fail(msg)
  io.stdout:write(vim.json.encode({ fail = msg }), "\n")
end

-- Runs a Lua file the way Run does, and returns what it printed (stderr)
-- and its exit code. NVIM_LOG_FILE keeps Neovim's log out of the home folder.
local function run(path, cwd)
  local r = vim.system({ "nvim", "--clean", "-l", path }, {
    cwd = cwd,
    env = { NVIM_LOG_FILE = "/dev/null" },
  }):wait()
  return r.stderr or "", r.code
end

local function has_line(text, want)
  for line in text:gmatch("[^\n]+") do
    if vim.trim(line) == want then
      return true
    end
  end
  return false
end

local work = os.getenv("WORK_DIR")
local printed, code = run("main.lua", work)
if code ~= 0 then
  fail("main.lua stopped with an error: " .. (printed:match("[^\r\n]*"):gsub("^E%d+: [%a ]-[Ll]ua chunk: ", "")))
elseif not has_line(printed, "Tabs are 4 columns wide") then
  fail("main.lua doesn't print the sentence yet: check the spaces around width")
else
  -- The same file with another width must print the new number.
  local text = table.concat(vim.fn.readfile(work .. "/main.lua"), "\n")
  local changed, n = text:gsub("(local%s+width%s*=%s*)%d+", "%16", 1)
  if n == 0 then
    fail("keep the line local width = 4 at the top of main.lua")
  else
    local copy = vim.fn.tempname() .. ".lua"
    vim.fn.writefile(vim.split(changed, "\n"), copy)
    if not has_line(run(copy, work), "Tabs are 6 columns wide") then
      fail("join width into the sentence with .., don't type the number in")
    end
  end
end
```

It also changes `width` in a temporary copy and runs that, so a typed-in `4` fails. Test every value the task says to compute that way.

**Plugins: first-party only.** A plugin the lesson ships is written for the course, with a one-line header comment saying so (`-- greet: a tiny plugin written for this course.`). A third-party plugin needs the maintainer's approval first, and a vendored one carries its LICENSE file inside its own folder (`data/nvim/site/pack/vendor/opt/<name>/LICENSE`, listed in `editable` like its other files). No plugin manager: the course is offline.

**Key replays in lesson mode** (section 13). Replay the keys inside the sandbox form, never with `--clean`, because `--clean` skips the config being tested (F2):

```sh
W=/tmp/nvim-replay; env -i HOME="$W/home" PATH="$PATH" XDG_CONFIG_HOME="$W/config" XDG_DATA_HOME="$W/data" XDG_STATE_HOME="$W/state" XDG_CACHE_HOME="$W/cache" XDG_CONFIG_DIRS="$W/.xdg-none" XDG_DATA_DIRS="$W/.xdg-none" nvim --headless -n -i NONE -c 'call feedkeys("ihello jk:wq\r", "tx")' "$W/notes.txt"
```

with the starter copied into `$W` first, as above. A replay that types a mapping's `<cmd>…<cr>` writes each literal `<` as `<lt>`, with `do_lt = true`:

```sh
… nvim --headless -n -i NONE -c 'lua vim.api.nvim_feedkeys(vim.api.nvim_replace_termcodes([[3ji<lt>cmd>w<lt>cr><Esc>:wq<CR>]], true, true, true), "tx", false)' "$W/config/nvim/init.lua"
```

### 8.3 Where lessons run

The local app runs every lesson. On a server each lesson decides from its work area, its check and its `[run]`, and from whether the server was started with the sandbox (`trainer serve --sandbox-runtime …`, section 10 *On the server*). The module's `requires` doesn't enter into it.

| Work area | Check | `[run]` | Server with the sandbox | Server without it |
| --- | --- | --- | --- | --- |
| `answer` | `answer`, `answers`, `choice`, `tool` (pasted output), or `criteria` made only of `answer` checks | (none) | Runs | Runs |
| `answer` | anything else | (none) | Local app only | Local app only |
| `editor` | `python`, `sql_rows`, or `criteria` made only of `python`, `sql_rows` and `answer` checks | none, `python` or `sql` | Runs, Run included | Local app only |
| `editor` | `command`, `file_equals`, `file_contains`, or `criteria` holding one | any | Local app only | Local app only |
| `editor` | any | `cmd` | Local app only | Local app only |
| `terminal`, `neovim` | any | (none) | Local app only | Local app only |

- **Runs** means every acting route works: check, save files and boxes, hint, reveal, reset and, for an editor lesson with a `python` or `sql` Run, **Run**. Learner code runs only inside the sandbox (sections 5.4, 5.9, 6, 10).
- **A `command` check or a `[run] cmd` keeps the whole lesson local**: they start a program on the computer, which a server never does. So write Python checks as `python` checks and Python or SQL Runs as `[run] python` or `[run] sql`; keep `command` and `cmd` for shell and Neovim lessons.
- **A local-only lesson** opens on the server with its text and a note to do it in the local app; every acting route on it (check, save, hint, reveal, reset, Run, the terminal) answers 409 "Do this in the local app". `preview-check` and the terminal are 409 on a server for every lesson.
- **On a phone**, a terminal or Neovim lesson says it works best on a computer with a keyboard. A Python or SQL editor lesson on a server with the sandbox shows its editor, **Run** and **Check** with no such note.
- **A module card** can be started when any of its lessons runs there. When some don't, it carries a **Best on a computer** tag and says how many run here ("12 of 52 lessons here; the rest in the local app"). A module none of whose lessons run there shows **Local app**.
- So on a server with the sandbox the foundations, Python, SQL and case modules run whole. In `vim`, `shell` and `neovim-config` (`requires = ["local"]`) only their `answer` lessons run there, on any server, sandbox or not; their terminal, Neovim and `command` lessons stay in the local app, so their cards say **Best on a computer**, not **Local app**. Without the sandbox every module works on a phone for its `answer` lessons only: Python's concept lessons alongside its editor ones, say, or a case module's no-SQL chapters. `tests/server_role.rs` (`bundled_placement`, `server_route_matrix`) pins both.

### 8.3.1 On a phone: what works offline

You write nothing for this. The platform decides, per lesson, from the work area, the check and the `[run]` that section 8.3 already uses. The installed phone app (an iPhone's **Add to your home screen**) sorts every lesson into one of three tiers:

| Tier | Which lessons | What the learner sees |
| --- | --- | --- |
| Offline | Work area `answer`, with a check of `answer`, `answers`, `choice`, or `criteria` made only of `answer` checks, and every `regex` pattern in it inside the subset below | Checked on the phone itself, with no signal; synced later |
| Online | Everything else that section 8.3 says runs on the server: Python and SQL editor lessons, `tool` (pasted output) lessons, and `answer` lessons whose regex is outside the subset | **Needs signal**: done on the phone, checked by the server |
| Computer | Whatever stays local-only on a server: terminal, Neovim and `command` lessons | **Do this one on your computer** |

`story` and `tool` lessons are never offline. A module whose lessons are all offline works for a whole trip with no signal; a mixed one works up to its first lesson that needs signal.

**The phone window.** A phone opens a lesson if it comes before the first lesson in its route that the learner hasn't passed and the phone can't do, or if it is already passed (finished work stays open for review). Online, the stopper is a Computer lesson; offline, it is any lesson that isn't Offline. A module with `[certificate] complete_when` has routes: each chapter before the one holding a `complete_when` lesson is windowed on its own, after any `intro` chapters (section 3), which lead every route; that chapter and the ones after it open only once some route, its intro included, has every lesson passed. Each route's own stopper shows its card (**Do this one on your computer**, or offline **Needs signal**), not only the first route's. A module whose first lesson is a Computer lesson shows **Start on your computer**. The server works the window out per learner; authors don't set it.

**The regex subset.** The phone checks a `regex` answer in the browser, so a pattern is Offline only if the Rust server and a browser's JavaScript read it the same way (`offline_regex_ok`, `src/offline/tier.rs`). Inside the subset: literal characters and escaped punctuation (`^ $ \ . * + ? ( ) [ ] { } | /`, and `-` inside a class); `\d \D \w \W \s \S \b \B` and `.`; bracket classes without `[:`, `&&`, `--` or `~~`; `( )` and `(?: )` groups; `|`; the quantifiers `* + ? {n} {n,} {n,m}`, each with a lazy form; `^` and `$`; and one leading `(?i)`. Anything else (named groups, lookaround, backreferences, `\p{..}`, `(?x)` flags, a bare `}` or `]`) makes that lesson Online: it still works, with signal. The server runs a pattern as `^(?:p)[.!?]*$`, and the phone does the same, with `\d \w \s \b .` given Rust's Unicode meanings, so both give the same verdict; `tests/offline_parity.rs` pins that over a fixture of patterns and answers. If you want a lesson to work offline, keep its patterns plain. `validate` names each such lesson and the first construct outside the subset as a note, not a problem: ``note: <module>: <key>: needs signal on a phone: its regex uses the escape `\p`, which the phone can't check the same way``.

**Checked against the version it was given in.** An answer a phone gave offline is checked against the course version the phone had, not the server's newest, and the server records it under that version. If that version has since been deleted, the answers are kept and an admin sees "N answers from N people are saved for <id> <version>, which was deleted" as a notice on the course list under **Admin**, then **Courses**, with **I've permanently deleted it**, which purges them (`GET /api/manage/courses/offline-saved`, admins and facilitators of that course).

## 9. Starters and solutions

**Starters** are the files named in `editable`, kept in the lesson folder. They're copied into the learner's working copy the first time the lesson opens, and copied again on **Reset** (which first deletes the working copy). Only `editable` files are copied; check scripts stay in the lesson folder and are reached through `$LESSON_DIR`.

**Solutions** live under `solutions/`, mirroring the **folder names** (not keys): `solutions/02-calculations/02-arithmetic/`. Every lesson needs one, answer lessons included, except a `choice` lesson (section 5.8), whose key is in its front matter; a missing one is the error `no solution in solutions/<chapter>/<lesson>/`.

- **Answer lessons:** `solutions/<chapter>/<lesson>/answer.txt` holding one right answer (spaces round it are trimmed). Leave `editable` out: the app writes the learner's answer itself.
- **Answers lessons** (section 5.7): `solutions/<chapter>/<lesson>/answers.toml` with `answers = ["…", "…"]`, one string per box in order. The learner's boxes are kept in the same file in their working copy.
- **Choice lessons** (section 5.8): none. `validate` builds the correct picks from the options marked `correct`, and reports a stray `answers.toml`.
- **Other lessons:** the files of a finished working copy. They're laid over a copy of the starter, so a file you don't include stays as the starter. Files that aren't in `editable` may be included too, e.g. a file a terminal task creates.
- **Removed starter files: `.removed`.** The overlay can only add or replace files, so when the task deletes, moves or renames a starter file (`rm junk.txt`, `mv letter.txt archive/`), list what is gone in `solutions/<chapter>/<lesson>/.removed`, one path per line, relative to the working copy. A folder removes everything in it. `#` comments and blank lines are allowed:

  ```
  # mv letter.txt archive/ leaves no letter.txt at the top
  letter.txt
  ```

  `validate` and preview delete these paths after laying the solution over the starter, then set the file modes (below), then run the check. `.removed` itself is never copied into the working copy. `validate` reports, at the line in `.removed`, a path that leaves the working copy (`../x`, `/x`), one that isn't in the starter (it must be an `editable` file or a folder holding one), and `.removed` listing itself, and a path the solution also holds (the deletion would remove the solution's own file, or the files in its folder). `.removed` is the one dotfile a module download carries, at exactly `solutions/<chapter>/<lesson>/.removed`; install checks it the same way. A moved file needs both: its new place in the solution (`archive/letter.txt`) and its old place in `.removed`.
- **File modes: `<lesson>.modes`.** The overlay copies bytes only, so when the task is `chmod` (`chmod u+x kit/report.sh`, `chmod 600 kit/secrets.env`, `chmod 750 kit/backup.sh`), list the modes the finished work has in `solutions/<chapter>/<lesson>.modes`: **beside** the lesson's solution folder, named after the lesson's folder, one `<mode> <path>` per line, the mode as three octal digits and the path relative to the working copy. `#` comments and blank lines are allowed:

  ```
  # solutions/06-permissions/03-lock-it-down.modes
  744 kit/report.sh
  600 kit/secrets.env
  750 kit/backup.sh
  ```

  A task that only changes modes needs no solution folder at all: the list is its whole solution, laid over the starter. `validate` and preview set these modes on their scratch copy after the overlay and after `.removed`, then run the check; a learner's own working copy is never touched. The tester (`tools/tester`) only reads the list: it can't chmod through the browser, so it reports such a lesson as not played (`needs a file mode set`). A list belongs to a terminal lesson only, where the learner runs `chmod`; `validate` refuses one for any other work area, or for an `answers` or `choice` lesson. `validate` reports, at the line in the list, a mode that isn't three octal digits (a fourth leading `0` is allowed; setuid, setgid and sticky bits are not), a path that leaves the working copy (`../x`, `/x`) or uses `\`, a path that isn't in the finished work (a starter file, or a file or folder the solution holds, after `.removed`), a path `.removed` deletes, a path listed twice, and a folder whose mode doesn't start with `7` (its owner must keep `rwx`, or the check and the clean-up can't get in). It also reports a `<name>.modes` with no lesson folder `<name>` in that chapter (a typo), and a `.modes` file inside a solution folder. Links are never followed. Install checks each lesson's list the same way (the typo check is `validate`'s only).

  **Why beside, not in, the solution folder.** It has no leading dot, so it travels in a module download, a course package and a server's bundle as an ordinary file. Apps before 0.15.0 carry it and ignore it: their install takes any plain path, and their loader and overlay never read a file there. A dotfile in the solution folder would make their install refuse the whole module (`names a dotfile`), and a 0.14.0 server would drop it from the download. On those older apps, preview and `validate` of a lesson that needs its modes fail (the solution lacks them); a learner's checks are unaffected, since they look at the learner's own files. On 0.12.0 to 0.14.0, Show answer for a modes-only lesson (no solution folder) is empty. `trainer pack` on those older apps refuses a module with such a lesson, since pack runs `validate` first, so packages that carry modes lists are built with 0.15.0 or later (older servers and apps still carry and install them).

  **On Windows** there are no Unix modes: setting them does nothing, the list is still checked, and `validate` adds a note for each lesson whose modes it couldn't set (`<key>: file modes not set: …`), since a check that tests them can fail there. Shell lessons on Windows run in WSL, where files under `/mnt/c` show modes only if the drive is mounted with `metadata`; give a `chmod` lesson's check a way to fail clearly there.

- **Solution steps: `<lesson>.steps.sh`.** A terminal task whose result isn't files (commits in a Git repository made by `[setup]`, section 8.1.1) can't be shown by an overlay, so its solution is the commands that finish it: a shell script in `solutions/<chapter>/<lesson>.steps.sh`, **beside** the solution folder like a modes list. `validate` and preview run its text with `sh -c` (so `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` in it are expanded as in a `command` check) in their scratch copy, in the working copy's folder, after the setup, the overlay, `.removed` and the modes list, then run the check. It gets the check's environment (section 5.5) and at most 20 s; a non-zero exit is reported as `solution steps solutions/<chapter>/<lesson>.steps.sh: the steps failed (exit code N): <last line>`. Steps alone are a whole solution: the lesson needs no solution folder. **Show answer** shows the file as it is, as **Commands**, so write it for the learner: the commands in order, one short `#` comment above each step. A learner's own working copy never runs it. `validate` reports steps on a lesson that isn't a terminal lesson, and a `<name>.steps.sh` with no lesson folder `<name>` in that chapter. Apps before the setup hook carry the file and ignore it.
- **Should-fail answers: `<lesson>.should-fail.toml`.** A solution shows the check accepts a right answer; a should-fail list shows it refuses wrong ones. It's optional. List the mistakes a learner is likely to make in `solutions/<chapter>/<lesson>.should-fail.toml`, **beside** the lesson's solution folder like a modes list, one `[[fail]]` entry per wrong answer, and `validate` runs each one through the lesson's real check, which must fail:

  ```toml
  # solutions/02-calculations/04-division.should-fail.toml
  [[fail]]
  why = "one slash: boxes is 7.25"
  [fail.files]
  "main.py" = """
  eggs = 29
  box_size = 4

  boxes = eggs / box_size
  left_over = eggs % box_size
  """

  # solutions/02-calculations/01-what-is-arithmetic.should-fail.toml
  [[fail]]
  why = "worked left to right, ignoring precedence"
  answer = "20"
  message = "multiply before you add"
  ```

  | Field | Required | Meaning |
  | --- | --- | --- |
  | `why` | yes | The mistake it stands for, in a few words. It names the entry in `validate`'s report, so each one's must differ (ignoring case). |
  | `answer` | one of these three | An answer lesson's typed answer (work area `answer` or `story`). |
  | `answers` | one of these three | An `answers` lesson's boxes in order, or a `choice` lesson's picks as stored (`["c", "b,d"]`, section 5.8). |
  | `files` | one of these three | Any other lesson: files laid over a fresh copy of the starter, as a solution folder is, as a table of relative path to whole file text. TOML's `"""` strings keep a file readable. |
  | `steps` | terminal lessons | Commands run with `sh` in the copy after `files` (or with no `files`, on the set-up starter alone), as solution steps are: the wrong commands a learner might type. A terminal entry needs `files`, `steps` or both. The steps must exit 0 (end a command that fails on purpose with `|| true`): an entry whose steps fail is reported as not run. |
  | `message` | no | Text one of the failure messages must contain (a goal's message also counts as `<goal>: <message>`). Use it when a wrong answer could fail for the wrong reason, such as a typo in the entry itself. |

  Each entry runs on its own scratch copy of the starter (set up first, if the lesson has a `[setup]`), never on a learner's working copy, with the same runner as the solution: natively, or in the sandbox with `validate --sandbox`. A lesson whose check isn't run there (section 8.3) has its entries skipped with it. `validate` reports, at the entry's `[[fail]]` line, `should-fail answer "<why>" passes — the check accepts it`, and, with `message`, `should-fail answer "<why>" fails, but no failure says "<message>"`. In the sandbox, an entry the busy sandbox turned away is reported as not run, never as a fail: `error: <id>: N should-fail answers not run: the sandbox was busy — run validate again`, and `validate` exits 2, as for checks it refused. It also reports a file that isn't valid TOML or has a key not in the table above, a file with no entries, more than 50 entries, an entry with no `why` or a repeated one, an entry with none or more than one of `answer`, `answers` and `files`, or the wrong one for its lesson, a `files` path that leaves the working copy (`../x`, `/x`), uses `\` or is named twice (`a.txt` and `./a.txt`), a `<name>.should-fail.toml` with no lesson folder `<name>` in that chapter, and one inside a solution folder. `validate`'s ok line counts them: `ok: python — 114 lessons, 5 should-fail answers`.

  Only `validate` reads the list, and so `trainer pack`, which runs `validate` first: a should-fail answer that passes is a bug in the check, so the module won't pack until it's fixed. Install and the import's vetting don't read it, so it never changes what a server accepts. **Why beside, not in, the solution folder:** as with a modes list, it's a plain file that travels in a download, a package and a server's bundle, and apps up to 0.18.0 carry it and ignore it (their loader skips `solutions/`, their overlay reads only the lesson's own folder, and their stray-list check looks only for `.modes`). A should-fail entry can't use `.removed` or a modes list.

**Show answer** shows `answer.txt` for answer lessons, each box's label with its answer for answers lessons, or each `editable` file from the solution (else the starter) for the others. An `editable` file covered by `.removed` is listed as "(deleted)", with no content. After the `editable` files come the solution's other files, in path order, each marked "(new)" with its path, so a move shows where the file went (`letter.txt (deleted)`, then `archive/letter.txt (new)`). A new file that isn't UTF-8 text is marked "(new, not text)", with no content. Then a terminal lesson with solution steps gets one entry, **Commands**, holding the steps file as written. Last, a lesson with a modes list gets one entry, **File modes**, listing each path with its mode as `ls -l` shows it (`kit/backup.sh: 750 (rwxr-x---)`, a folder with a trailing `/`). `answer.txt`, `answers.toml`, the modes list itself, `__pycache__` folders and names starting with `.` are never listed (see section 8.1 for terminal lessons).

**What `validate` runs, for every lesson:**

1. The lesson loads: front matter, keys, headings, `builds_on` and the rest. Load errors are reported first, and the checks below don't run until they're fixed.
2. Every `editable` file has a starter (`editable file "main.py" has no starter file in the lesson folder`).
3. **The starter must fail.** The check runs on a fresh copy of the starter (then its `[setup]`, if it has one: a setup that fails is reported as `setup fails: <reason>`), with an empty answer (every box empty, for an answers lesson). If it passes: `starter already passes — the check can't tell done from not done`.
4. **The solution must pass.** The check runs on the set-up starter with the solution laid over it (then `.removed`, the modes list and the steps applied), and with `answer.txt` as the answer (or `answers.toml` as the boxes). If it fails: `solution fails: <first failure>`.
5. **Each should-fail answer must fail**, when the lesson has a should-fail list (above). If one passes: `should-fail answer "<why>" passes — the check accepts it`.
6. **The last lesson of each chapter is a project** (`the last lesson in a chapter must be a project (set `project = true`)`).

It prints `file:line: reason` for each problem and `N problems`, or `ok: <id> — N lessons` when the module is clean (`ok: <id> — N lessons, M should-fail answers` when it has any).

**Offline lessons and the parity fixture.** When you change the check, solution or an option's `why` of a lesson the phone checks offline, run `UPDATE_PARITY=1 cargo test --test offline_parity` and commit the new `tests/js/fixtures/offline_parity.json`, or `cargo test` reports it stale.

**In the sandbox:** `trainer validate --sandbox --sandbox-runtime DIR <modules…>` runs steps 3, 4 and 5 of every lesson whose check runs code inside the server's sandbox (section 10, On the server), as the server runs them: the learner's editable files as bytes, with the lesson folder standing in as the working copy. A lesson whose check runs code but can't be done on a server (a `command` check, a terminal or Neovim lesson, a `[run] cmd`: section 8.3) is skipped and named, `note: <id>: <key> skipped in the sandbox: <reason>`. It needs no `local` build, so it's the one `validate` the server image has, and it keeps its scratch files in a temporary folder of its own. `tests/sandbox_parity.rs` checks that every bundled `python` and `sql_rows` lesson gives the same verdict there as in the local app, on its starter, its solution and its mistake variants.

### 9.1 Checking a whole course: `validate-course.mjs`

One command runs every mechanical check there is on a course and reports it in one block. From a checkout, with Rust, Node 22.13 or later, the sandbox runtime and the course tester's packages installed (`tools/tester/README.md`):

```sh
node tools/tester/validate-course.mjs --course python            # one course; repeat --course for more
node tools/tester/validate-course.mjs                            # every module in modules/
node tools/tester/validate-course.mjs --course python --no-tester  # no browser here
```

It runs, in order, and every stage runs even when an earlier one finds problems:

1. **build:** `cargo build --locked --bin trainer`, unless `TRAINER_BIN` names a binary to use.
2. **validate:** `trainer validate` on each course's folder: the structure, the starter fails, the solution passes, each should-fail answer fails (steps 1 to 6 above).
3. **validate in the sandbox:** the same with `--sandbox`, as the server runs the checks.
4. **import and tester:** the course tester in quick mode (`node run.mjs --mode quick`). It imports each course into a scratch server, whose import vetting runs each lesson's check against its solution and starter in the sandbox, then plays every lesson in a browser, once with the right answer (clean) and once making mistakes first (messy).

Then it prints, for example:

```
course check
  build                    ok             /path/to/target/debug/trainer
  validate                 ok             python — 114 lessons, 5 should-fail answers
  validate in the sandbox  ok             python — 114 lessons, 5 should-fail answers
  import and tester        ok             1 course imported and played clean and messy
  import vetting           python: 114 of 114 lessons run against their solution
  tester report            ~/.local/share/trainer-tester/runs/<run>/report.html
result: ok (exit 0)
```

Exit 0: every stage ran and found nothing. 1: problems found; each stage's own output above the block says where. 2: a stage could not run (the build failed, no sandbox runtime or one that won't start, checks `validate` refused or the busy sandbox turned away, the tester's harness failed) or bad arguments, including a `--modules` folder with no modules in it. A stage that could not run never counts as a pass. `--no-tester` leaves stage 4 out on purpose, for a machine without the tester's browser, and the block says `skipped`. Other flags: `--modules DIR` (another modules folder), `--seed N` (the messy pass's seed, to replay it), `--results DIR` (where the tester's run folder goes).

It checks that the checks work: that right answers pass and the listed wrong ones fail. It doesn't check that the content is right (facts, explanations, whether the expected answer really is right); that needs a person.

## 10. Shared helpers in `_lib/`; `checkkit.py`

Put code that several check scripts share in the module's `_lib/` folder, in any language: a Python library, a shell file of functions, and so on. The loader skips `_lib/` (section 1), and every `python` and `command` check gets `MODULE_DIR`, so a script finds the helper by that path:

- shell: `. "$MODULE_DIR/_lib/pathcheck.sh"`
- Python: `sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")`, then `import checkkit`

`_lib/` is never copied into the working copy, and the learner never sees it. A helper's own `test_*.py` lives beside it (stdlib `unittest`) and a Rust test under `tests/` runs it as part of `cargo test`.

### checkkit.py

`modules/python/_lib/checkkit.py` is the Python module's check library: standard library only. A new Python-based module copies it into its own `_lib/`. Every check script starts the same way:

```python
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
```

and is run as a `python` check (section 5.9): `type = "python"` and `script = "check.py"`.

| Function | Returns | Use it when |
| --- | --- | --- |
| `report(failures)` | nothing; prints one `{"fail": …}` line per message | Last line of every check: `checkkit.report(fails)`. An empty list means pass. |
| `load_module(path)` | the learner's file, imported (its prints and stderr are swallowed) | You need the values of variables. A missing file, syntax error, `exit()` or exception becomes one readable fail line and the script stops there (`main.py failed when it was loaded: ValueError: bad`, just `…: ValueError` when the error has no message). Like `call`, it catches `Exception` and `exit()`, not a `KeyboardInterrupt`. |
| `run_script(path, timeout=5)` | what the file printed (stdout) | You check printed output. A crash or a run over `timeout` seconds becomes a fail line and stops the script (`your script stopped with an error: ValueError: boom`, the last line of the traceback). On a server it runs the file inside the check's own process instead (see *On the server*, below). |
| `expect_equal(actual, expected, label, exact_type=True)` | a message, or `None` | Comparing one value. The **type** must match too: `3` is not `3.0`, and `"3"` is not `3`. With `exact_type=False` an int and a float compare by value (`7.0` passes for `7`), but a `bool` never stands in for a number. The message never shows the expected value: a wrong type says `boxes should be a whole number (int), but it's 7.0 (float)` (or `a decimal (float)`, `text (str)`), and a wrong value says `boxes is 8, which isn't right`, plus ` — check spelling, capitals and spaces` for text. Keep the type exact where the type is the lesson (`numbers`, `division`, `arithmetic`); pass `exact_type=False` where the task only asks for the value. |
| `expect_values(module, expected, exact_type=True)` | a list of messages | Several variables, `{"name": value, …}`. Reports missing names and wrong values or types; `exact_type` as for `expect_equal`. |
| `expect_computed(module, path, expected, exact_type=True)` | a list of messages | Like `expect_values`, and each variable must also be calculated (its top-level assignment isn't a bare number or string), so a typed-in `total = 29` fails with "typed in by hand". Use it whenever the lesson says "let Python work it out". |
| `computed_names(path)` | a set of names | Names assigned from an expression at the top level. `expect_computed` uses it. |
| `prints_name(path, name)` | `True`/`False` | The file has a `print(...)` call that uses the variable `name`. |
| `load_with(path, values, label=None)` | the learner's file, imported with some values swapped in (its prints and stderr are swallowed) | You need to try the learner's code on several inputs. `values` is `{"age": 18}`: the file's first top-level `age = …` line gets 18 instead, and the rest runs as written. A value can also be a list, tuple or dict of numbers, strings, `True`/`False` and `None`, nested if you like: `{"prices": [4, 7, 9]}`. A crash becomes one fail line starting `with age = 18, …` (or `label`), and the script stops; it catches what `load_module` catches. If the line is missing: "main.py should set age near the top" (for a list, "…the list prices…"). |
| `run_with(path, values, label=None)` | what the file printed, with those values swapped in | You check printed output on several inputs, e.g. both sides of an `if`. Runs in the check's own process, so it never touches the working copy. |
| `has_node(path, "For")` | `True`/`False` | The file has that kind of statement anywhere: `"For"`, `"While"`, `"Break"`, `"Continue"`, `"FunctionDef"` (a `def`, at any depth) or `"Return"` (or the class, `ast.For`). A list comprehension is not a `for` statement. Pairs with list swaps: swap in a new list to test the values, and require `For` so the learner can't hard-code the sum. |
| `expect_output(printed, expected_lines, label)` | a message, or `None` | Comparing printed output with a list of lines. Spaces at line ends and blank lines at the end are ignored. The message reads `with age = 15, main.py should print "A" then "B" but it printed nothing`. |
| `call(module, name, args=(), kwargs=None, label=None)` | `(value, printed)` | You call the learner's function with your own arguments, on a module from `load_module` or `load_with`. Its prints are captured and returned, never shown; anything it writes to stderr is dropped. Each problem is one fail line, and the script stops: `main.py has no function called share — check the spelling after def`; `share is a value, not a function`; `share(5445) doesn't fit share's parameters: it takes to_pay, friends` (the learner's own parameter names, never an answer); `share(5445, 3) crashed: ZeroDivisionError: division by zero` (just `crashed: ValueError` when the error has no message). It catches the learner's errors (`Exception`) and `exit()`, not a `KeyboardInterrupt`. `label` replaces the call text at the start of those lines (`with 5445 and 3, share crashed: …`). **No per-call timeout**, as with `load_with`: an infinite loop inside the function is stopped only by the check's `timeout_secs`. |
| `function_params(path, name)` | a list of `(parameter, default)` pairs, or `None` | You check a function's shape rather than its result: `[("to_pay", checkkit.NO_DEFAULT), ("friends", 4)]`. `NO_DEFAULT` marks a parameter with no default; `NOT_CONSTANT` marks a default that isn't a plain constant (`len(x)`). Positional-only, ordinary and keyword-only parameters are listed, not `*args`/`**kwargs`. `None` means there is no top-level `def` of that name (a `def` inside another `def` or a class doesn't count). Reads the AST, so it never runs the learner's code, and is fail-closed like `has_node`. |
| `docstring_of(path, name)` | the docstring text, or `None` | You ask for a docstring on a top-level `def`. `None` if there is no docstring or no such `def`. Fail-closed like `has_node`. |
| `calls_name(path, name)` | `True`/`False` | The file calls `name(...)` somewhere outside its own top-level `def name`, to prove the main code uses the function the learner wrote. A recursive call inside the `def` doesn't count; a call inside any other `def` does, and so does one in that `def`'s own decorators or default values, which run with the main code. Only a plain `name(...)` counts, not `obj.name(...)`. |

Every helper that reads the learner's code is fail-closed: a missing file or a syntax error stops the script with the same readable line (`main.py has a syntax error on line 2: '(' was never closed`), so the order you call `has_node`, `function_params`, `docstring_of`, `calls_name`, `prints_name`, `computed_names`, `load_module` and `load_with` in never changes the message. Only `run_script` reports a syntax error in its own words, as Python's last traceback line.

Typical checks:

```python
# printed output
out = checkkit.run_script(path)
msg = checkkit.expect_equal(out.strip(), "Hello, world", "printed output")
checkkit.report([msg] if msg else [])

# calculated values
m = checkkit.load_module(path)
checkkit.report(checkkit.expect_computed(m, path, {"total": 29, "average": 29 / 3}))

# a function lesson: structure, then behaviour on new arguments
fails = []
params = checkkit.function_params(path, "share")
if params is None:
    fails.append("define share with def, at the top of main.py")
elif [name for name, _ in params] != ["to_pay", "friends"]:
    fails.append("share should take two parameters: to_pay, then friends")
else:
    m = checkkit.load_module(path)
    for to_pay, friends in [(5445, 3), (100, 4), (0, 2)]:
        value, printed = checkkit.call(m, "share", (to_pay, friends))
        msg = checkkit.expect_equal(value, to_pay // friends, f"share({to_pay}, {friends})", exact_type=False)
        if msg:
            fails = [msg]
            break
    if not fails and not checkkit.calls_name(path, "share"):
        fails.append("use share in the main part of main.py, not only define it")
checkkit.report(fails)
```

**Decisions need several runs.** One run of an `if` only tests one path. Give the starter an input variable at the top (`money = 20`) and have the check try values on both sides of every boundary, including the boundary itself, so `>` written for `>=` fails:

```python
fails = []
for money in [9, 14, 15, 20]:
    want = ["You can buy a ticket"] if money >= 15 else []
    msg = checkkit.expect_output(checkkit.run_with(path, {"money": money}), want, f"with money = {money}")
    if msg:
        fails = [msg]
        break
checkkit.report(fails)
```

Report the first failing value only, and say which value it was, so the learner can try it with **Run**.

Limits of `load_with` and `run_with`:

- **Only constants can be swapped in**: numbers, strings, `True`/`False`, `None`, and lists, tuples and dicts of them. Sets and objects raise a `TypeError` in the check, so test them before you ship. Each run gets a fresh copy, so a learner's `prices.append(...)` never changes the list in your check.
- **Only plain `name = value` lines are swapped**: the first top-level assignment with a single name on the left. `age: int = 15`, `age = height = 15`, `a, age = 1, 15` and assignments inside an `if` or a function aren't, and a missing line fails with "main.py should set age near the top". Keep each input as its own plain line at the top of the starter.
- **The learner's code runs as `__name__ == "learner_code"`**, as with `load_module`, so an `if __name__ == "__main__":` block doesn't run. Use `run_script` if a lesson teaches that idiom.
- **There's no per-run timeout.** The code runs inside the check's own process, so an infinite loop is stopped only by the check's `timeout_secs` (the learner sees "the check took longer than 15 s"). Several runs share that budget; keep each check to a handful of runs. In a `while` lesson, call `run_script(path, timeout=3)` once before the swaps (after `has_node`, which has already stopped on a syntax error): a loop that never ends then fails in 3 s with "your script ran for more than 3 s — is there an infinite loop?", instead of the whole check timing out, which in a project would cost the first goal its 15 s and the rest of the 20 s budget (section 5.6). A loop that ends for the starter's values but not for a swapped one still falls back on `timeout_secs`.

Swapping a list works the same way, and `has_node` makes the learner use a loop while the values still come from the swap:

```python
fails = []
if not checkkit.has_node(path, "For"):
    fails.append("add a for loop that adds up the prices")
else:
    for prices in [[], [5], [2, 3, 4]]:
        m = checkkit.load_with(path, {"prices": prices})
        msg = checkkit.expect_equal(m.total, sum(prices), f"with prices = {prices!r}, total")
        if msg:
            fails = [msg]
            break
checkkit.report(fails)
```

Write the expected values as plain values or simple expressions in the check script (`29 / 3`), never by importing the solution.

Only a bare number or string counts as "typed in" (`total = -29` counts as calculated, because `-29` is an expression). checkkit's fail messages also hardcode the name `main.py`. If you copy it into another module, keep the learner's file called `main.py` or change the messages.

### On the server

On a server started with the sandbox (`trainer serve --sandbox-runtime DIR --sandbox-scratch DIR`), a `python` check runs inside it, a WebAssembly build of the same CPython version, and sees only what it needs. A server started without it runs no learner code at all: its Python and SQL lessons stay in the local app (section 8.3), and `/healthz` says `"sandbox": "off"`. With it, `/healthz` says `"sandbox": "ok"` only while the sandbox's self-test (Python and an in-memory `sqlite3` query, at start-up and every 5 minutes) passes. The check sees:

- `/work`: the learner's editable files, as last saved, or their starters for files they never touched. A file they deleted isn't there, as in a working copy, until a reset brings its starter back. The script runs there, and `WORK_DIR` is `/work`.
- `/module`, read-only: the module's `_lib/` and `_data/`, the plain files of the lesson's chapter folder (`_chapter.md`) and the lesson's own folder. `MODULE_DIR` is `/module` and `LESSON_DIR` is `/module/<chapter>/<lesson>`. Nothing else of the module is there: no `solutions/`, no `assets/`, no other lesson and no file at the module root. Hidden names and `__pycache__` are left out, a symbolic link anywhere in those folders fails the check, and the module part may be at most 4 MiB and the run's files at most 256 in all.
- `/tmp`, empty and writable (`tempfile` works), and the standard library. No network, no other process and none of the server's environment.

The deadline is `timeout_secs`, at most 15 s for a check and 10 s for a **Run** (section 6, which sees `/work` only). A run whose files (its inputs included) come to more than 16 MiB fails with `the check script crashed: the program wrote too much: …`.

**There are no processes in the sandbox.** `subprocess`, `os.system` and the like raise `OSError: wasi does not support processes`, so a check script must do its work in-process. `checkkit` already does: on WASI (`sys.platform == "wasi"`) `run_script` runs the file with `runpy.run_path(path, run_name="__main__")` in the check's own process, with empty stdin, stdout and stderr captured, and `sys.argv` (`[path]`), `sys.path` (the file's folder first), `sys.modules["__main__"]` and the modules the file imported put back afterwards. `SystemExit` gives its exit code as the interpreter would, and an exception gives code 1 with `traceback.format_exception_only` as the last stderr line, so `your script stopped with an error: <last line>` reads exactly as it does locally. One message differs: there is **no per-call timeout** in-process, so a loop that never ends is stopped by the check's own deadline, and the learner sees `the check took longer than 15 s — is there an infinite loop?` instead of `your script ran for more than 3 s — …`. The verdict, a fail, is the same. Every other platform runs `run_script` as before, in a child process.

**The learner's code shares the check's interpreter** wherever it runs in-process: `run_script` on WASI, and `load_module`, `load_with`, `run_with` and `call` everywhere. So each of these runs it isolated:

- `os._exit` and `os.abort` end only the learner's run, never the check: in `run_script` they give their exit code (and lose stdout not yet flushed, as a real process's pipe would); in the loaders they read as `exit()`;
- `checkkit`, the check script's folder and `_lib/` leave `sys.path` and `sys.modules` while it runs, so `import checkkit` fails as it does in a child process;
- afterwards `sys.modules`, `sys.path`, `sys.argv`, the standard streams, the import hooks, the trace and recursion settings, `builtins` and `checkkit`'s own names are put back; `atexit` functions it registers run at the end of a `run_script` run (and are dropped by the loaders), and `sys.addaudithook` does nothing;
- `report` writes the fail lines without `json` or `print`, which the learner's code could rebind, and if the check's stdout was closed or replaced (`os.close(1)`, `os.dup2`, `sys.__stdout__.close()`) the check crashes with `checkkit.OutputTampered: main.py closed or replaced the check's output`, so it fails rather than pass on output nobody saw. Rebinding `sys.stdout` is simply undone.

Deliberate tampering beyond that (frames, `gc`, the internals of shared standard-library modules) is out of reach of an in-process run. These lessons are **self-paced practice only; scored events need isolated runs.**

The timeout message names the deadline the check actually got: on a server, `timeout_secs` capped at 15 s.

The sandbox's Python is our own WASI build of CPython 3.15.0 with `sqlite3` (SQLite 3.54.1), so `sqlcheck` and `casecheck` lessons run there. **Some standard-library modules are missing from it:** `zlib`, `bz2` and `lzma` (their C libraries aren't built for WASI), so `gzip`, `zipfile` with compression, `tarfile` with compression and the like fail with `ModuleNotFoundError`; and `_decimal`, so `decimal` falls back to the pure-Python `_pydecimal`, which gives the same results, only slower. Lesson code (checks, starters, solutions) and the code a lesson asks learners to write must not need `zlib`, `bz2` or `lzma`. Check scripts run in this sandbox in the local app too, so a check that imports them fails everywhere; learner code that needs them works under **Run** in the local app (the learner's own Python) but fails when the server checks it. `tests/sandbox_checks.rs` (`missing_modules_in_sandbox`) pins this list.

### sqlcheck.py

`modules/sql/_lib/sqlcheck.py` grades a **project file that holds several queries**, each under a `-- Question N` comment line (the café report is the model). Most single-query lessons don't need it: `sql_rows` (section 5.4) already has `columns`, `column_order`, ordered rows and `where_hint`. Use `main_query` (below) for one that needs a text test (`require`, `forbid`), keyed nudges for typical wrong results, or `from_data`, as a single-value result does: one number is easy to type in, so it needs `from_data`, and its typical wrong numbers deserve their own nudges. Standard library only, one copy in the SQL module's `_lib/` (the case modules carry their own engine, `casecheck.py`: see below).

A project's `check.py` is the question table plus one call:

```python
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

QUESTIONS = {"1": {"rows": [...], "columns": ("name", "price"), "sources": (...), ...}}
sqlcheck.main("report.sql", "cafe.sql", QUESTIONS)
```

It is run once per question, as a `python` check with `script = "check.py"` and `args = ["q1"]` (then `["q2"]`, …), and the seed is read from `$MODULE_DIR/_data/<seed file>`. Question numbers are single digits.

| Key | Meaning |
| --- | --- |
| `rows` | The expected rows. Cells are compared as text: write a NULL as `None`; `16.0` matches `16`, and text that is plainly a decimal (`'15.0'`, from `printf`) or of digits (`'20'`) matches the number, as in `sql_rows`. As there, the text `'NULL'` isn't a NULL (it shows as `('NULL')`), and when a wrong row holds it where the answer has a `None`, `sqlcheck.TEXT_NULL` ("that's the text 'NULL', not a missing value: …") replaces `wrong_rows`. In `sql_rows` a blob is compared by its bytes, as a typed value. Here cells are text, so a blob becomes the tag `x'<hex>'` (`b"\x01"` in `rows`; it shows as `(x'01')`), and text that would read as a tag (the text `NULL`, or text that starts with `'` or `x'`) is quoted with its quotes doubled, so text never matches a blob or a NULL. In a `nudges` key, `"NULL"` still means a NULL, and it also fires when the learner spells that NULL as the text `'NULL'`; a `sources` column that can hold a NULL accepts the text `'NULL'` too, so a `COALESCE(x, 'NULL')` answer gets the row advice (with `TEXT_NULL`), not "check which columns you chose". The case modules' `casecheck.py` compares cells the same way, except that it matches any number-shaped text (`-?digits` or `-?digits.digits`) to its number, leading zeros included: `'0800'` matches `800` there, where `sql_rows` and `sqlcheck` keep `'0800'` as text. |
| `columns` | The expected column names, used only in the message "should show name and price". |
| `sources` | One `SELECT` per column. The learner's column must draw its values from it, in any column order, so an alias never fails correct work. Use `None` for a column that can hold anything, such as a count. |
| `ordered` | `True` if the row order is part of the answer. Right rows in the wrong order then say `order` (for example "cheapest first"). |
| `too_many`, `too_few` | The nudge after "returned 7 rows, expected 6". Say what to look at, never the answer. |
| `wrong_rows` | Optional. Added after "shows the row (…), which isn't part of the answer". |
| `aliases` | Optional. Column names the query must use, in any case and order. Only mentioned once the rows are right. Whether or not it's set, a header that matches one of `columns` must label that column: `SUM(quantity) AS orders, COUNT(*) AS units` fails with "the column named orders holds units' values — check which column each AS names". |
| `require` | Optional. `[(regex, message)]`: the query text, with comments removed, must match each, for example `(r"\bfrom\b", "count from the data, don't type the number in")`. A function that takes the text and returns `True` for a match can stand in for the regex, for a test a regex can't say alone (table-aliases blanks string literals first, so an alias inside `'…'` never counts). |
| `forbid` | Optional. The mirror of `require`: `[(regex, message)]` (or a function, as there), and the query text, with comments removed, must match none, for example `(r"\bnow\b", "your answer depends on today's date: use the fixed date the question gives")`. Checked after `require`. |
| `nudges` | Optional. `{row: message}`, keyed on a row of the learner's result, for example `{("0.15",): "that's a rate; the question asks for a count", "85": "...", ("14", "9"): "..."}` (a bare cell keys a one-cell row). Cells may be text or numbers and are matched like result cells, so `"85.0"`, `85.0` and `85` are the same key; other text must match exactly. A key matches its row in any column order, so key each wrong row once. When the rows are wrong and the result holds that row, the failure is "shows the row (0.15), which isn't part of the answer: <message>", with the message in place of `wrong_rows`. It applies only once the column and row counts are right; before that, `too_many` and `too_few` speak. It can tell `3` from `0.15` where one `wrong_rows` can't. |
| `from_data` | Optional. `True`: once the answer is right, the query is run again on a thinned copy of the seed (every second row of every table deleted, by rowid), and it fails if its result doesn't change. The failure suits the answer: "count from the data, don't type the numbers in" when every expected cell is a number, and "query the data, don't type the rows in" when any cell is text or NULL (ids with postcodes, labels, names). Add `"from_data_message": "…"` to the question dict to use your own line instead. A real count or rate changes; a typed-in one doesn't, `FROM` or not (`SELECT 15 FROM t LIMIT 1`, `SELECT 15 AS "from"`), so use this rather than a `\bfrom\b` `require` in every lesson whose answer is a count. `{"thin": "<condition>", "each_row": True}` deletes the rows matching the condition instead (`DELETE … WHERE <condition>` in every table) and fails if **any** row of the result is unchanged, comparing row by row in result order, so one typed-in row among counted ones fails too (stack-results uses `rowid > 12`). Pick a thinning that changes every right figure, and check it: a right answer that the thinning leaves unchanged would fail. With `labels` it also applies, per label, with the default thinning and the number wording (or `from_data_message`). |
| `scaled` | Optional. `{"change": "<SQL>", "column": i, "message": "…"}`: once the answer is right (after `from_data`), the query is run again on the seed with `change` applied, and it fails with `message` unless the question's column `i` still holds the same values as in `rows` (as a set, in whichever column the learner put it). Use it for a filter on a figure the data gives, such as "above the average": a threshold worked out in the query moves with the data, and a typed-in one doesn't, while a number elsewhere in the query (`o.quantity > 0`) is never judged. monthly-pack Q2 uses `"UPDATE items SET price = price * 10"` on the suburb column. Pick a change that keeps the right rows the same, and check it with the solution. Not for `labels`. |

**`main_query`: a file that is one query.** For a lesson whose file holds a single query, with no `-- Question N` line, call `sqlcheck.main_query(query_file, seed, q)` with one question dict. It grades the whole file as that query, with the same dict and messages (`require`, `forbid`, `nudges`, aliases and so on), and says "your query" where a project says "Question 1" (a failed query reads "your query failed: …", not "your query: your query failed: …"). An empty file fails with "write a query first", as `sql_rows` does. The goal is `q1`:

```python
QUESTION = {"rows": [(15,)], "columns": ("the count",), "sources": (None,), "ordered": False,
            "too_many": "count one thing, not each row", "too_few": "...",
            "require": [(r"\bdistinct\b", "count the distinct values")]}
sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
```

**`labels`: one query, one goal per row.** For a scorecard that is one `UNION ALL` query of `(label, number)` rows, give `main_query` a dict with `labels` (and no `rows`): `{"labels": {"completeness": ("1", "count the rows that have a value"), "uniqueness": ("0.5", "divide by the total")}}`. Each label is the first cell of its row, exact and case-sensitive; the number is the second cell, compared as text (`1.0` matches `1`, `85.0` matches `85`, and nothing looser: an unrounded `0.6666…` does not match `0.67`, so the Try it must say how to round). `require` and `forbid` don't apply to `labels` and raise an error if set. A labels-only dict has no `rows`, so the goal `q1` alone is an unknown goal. The goals, one `python` check each, are:

- `q1:<label>` (for example `q1:completeness`): the query is run once and the row whose first cell is exactly that label is found. Fails: "no row labelled 'completeness': each row's first column is its label, spelt exactly", "more than one row is labelled 'completeness': …", or "the completeness row should be a different number — <the nudge>". The figure is never printed.
- `q1:shape`: two columns, each label exactly once, and no other label. Values are not looked at.

A project file with `-- Question N` sections can grade one section as a labelled query: cut it out with `sqlcheck.sections(text, marker)` and call `sqlcheck.label_goal(q, which, section, seed_sql, no_query, many)`, passing that question's own messages for an empty section and for more than one statement (dq-scorecard's `check.py` is the model).

`script = "check.py"`, `args = ["q1:completeness"]`.

Limits: it reads the **first** query under each marker and fails if there are two; a `--` inside a string literal is treated as a comment by `require` (not by the query itself); and it grades the result of one `SELECT`, not the effect of statements that change the database. Fail lines go through `json.dumps`, so quotes in a message are safe.

**`main_state`: statements that change the database.** A lesson about `CREATE TABLE`, constraints, `INSERT`, `UPDATE`, `DELETE`, views or indexes can't be graded by the rows of one `SELECT`: what matters is the database the learner's statements leave. `sqlcheck.main_state(script_file, seed, goals)` runs the learner's whole file, statement by statement in autocommit mode (as **Run** does), on a fresh copy of the seed, then runs the author's tests on what's left. `goals` is `{goal name: goal}`, and the check's argument names the goal (`q1`, or a project's own names). A goal is `{"tests": [...], "also": [...], "errors": [(regex, nudge)]}`; the tests run in order and the first that fails gives the fail line. Each test has a `fail` line and one of:

| Key | Holds when |
|---|---|
| `rows` (with `want`, optional `ordered`) | a query on the final database returns those rows |
| `rejects` / `accepts` | a statement fails / works, inside a savepoint that's undone (a constraint at work) |
| `plan` (with `match`) | the `EXPLAIN QUERY PLAN` detail for a query matches the regex (an index in use) |
| `text` | the learner's file, comments removed, matches the regex (any case) |
| `shown` | a cell of the learner's own results matches the regex |

`negate = true` turns a test round (for text the file must not hold). A `rows` or `plan` probe that fails to run, a missing table say, fails the test whether negated or not. A variant in `also`, `{"before": "<SQL>", "tests": [...], "fail": "..."}`, runs the file again with `before` applied to the seed first (a new customer, a changed price): rows worked out from the data follow it, rows typed in don't. `errors` adds a nudge to "statement N failed: ..." when SQLite's message matches. Fixed messages: "write your statements first" (no statements), "a transaction is still open at the end of the file: ..." (a `BEGIN` with no `COMMIT`), ATTACH, DETACH and VACUUM refused, and a 5-second limit for the learner's statements and another for the tests' own queries ("checking what your statements made took too long: ...", for a view that never stops). The changing-data, modelling and loyalty-table lessons (SQL chapters 9 and 11) are the models.

- **Probe with values no learner will type.** A learner often leaves a test `INSERT` in the file. A probe row that reuses the lesson's example values (id 1, the example email) then clashes with it, and correct rules fail with the wrong diagnosis: use ids such as 91 and emails at `example.invalid`.
- **A project checked step by step:** word each goal's tests so they hold as soon as their step is written. A later step that removes rows mustn't make an earlier goal fail: test only the rows that step keeps.
- **No `EXPLAIN QUERY PLAN` in a starter or solution with a `[run]`:** the sqlite3 CLI draws a plan as a tree while Run prints a table, and the ids differ between SQLite versions, so its golden file can't match. Grade plans with a `plan` test instead.

### casecheck.py (case modules)

Each case module (`kind = "case"`) carries the case check engine, `_lib/casecheck.py`, adapted from the same code as `sqlcheck.py`. It runs as a `python` check with `script = "../../_lib/casecheck.py"`, and has two modes: `casecheck.py rows <clue>` (`args = ["rows", "<clue>"]`) checks a clue's `query.sql` (rows in any order, columns in any order, found by their values), and `casecheck.py accuse <goal>` checks one goal of `accusation.sql` (the `-- label:` lines, the corrected count under `-- Corrected count`, a stretch query under `-- Stretch`). Like `sqlcheck.py`, a header that names one of the clue's columns must label that column, so swapped aliases fail.

The engine is the **same file in every case module**: `tests/lib_copies.rs` fails if the copies differ, so change them all at once (decision 14: one copy per module, kept identical by a test). Everything that differs per case lives next to it in `_lib/clues.py`: `SEED` (the seed's name in `_data/`), `CLUES` (a table per clue, or a function), `LABELS` (each label's accepted pattern and nudges) and `GOALS` (goals that run a query). The engine's docstring and `rows_clue` list the keys. `tests/casecheck_helper.rs` runs each case's variants and wrong turns.

### Cases in event mode

A case module can be played as a scored team event on the server ([REFERENCE.md](REFERENCE.md), "Event mode") without any change to the module. The event reads what is already there:
- **The accusation** is the play chapter's `project = true` lesson. Keep one per chapter that can be played.
- **The hint** is the lesson's `## Hint` section. In an event it unlocks for a table only after N wrong answers on that lesson (the facilitator's setting, default 2), and an `answer` check's `hint` text is held back until then. Write hints that help without giving the answer away.
- **The debrief** is, by default, the module's last chapter, locked until the facilitator triggers the reveal.
- **Keep reveal text in the lesson body, not in `assets/`.** `/module-assets/*` is public, so an image or file there can be fetched by URL before the reveal. A lesson's body is served only through the lesson routes, which the event gate locks.
- **No editable `.py` files** in a lesson meant for events. Events refuse any lesson that runs the learner's Python inside its check. Answers and SQL (`answer`, `answers`, `choice`, `sql_rows`, and `casecheck.py` on a `query.sql`) are fine.

## 11. The lesson standard

The rules every lesson follows. The loader enforces the headings and `validate` enforces projects; the rest is for you and the reviewer.

- **One new idea per lesson.** If it needs two Concept sections, split it.
- **Assume no knowledge beyond earlier lessons.** Explain each new term the first time it appears. Anything an earlier lesson taught is assumed and not taught again. A lesson may use only ideas from earlier lessons in the module, or ideas its own Concept explains.
- **Each idea has one home lesson.** It's taught in exactly one place, so later lessons can point back to it.
- **Syntax counts as an idea.** A symbol the learner must type, such as the shell's `>` (save output to a file) or `..` (the folder above), needs a home lesson before any task uses it. Either give it its own lesson, or teach it in the Concept of the lesson whose idea it belongs to (`..` in the `cd` lesson). After that, any later lesson may use it, in any work area, without explaining it again. A Try it never needs syntax that no earlier lesson and not its own Concept has taught.
- **Concept lessons come first.** An idea that isn't specific to the tool (what a variable is, what a mode is, what a folder is) gets its own `answer` lesson first, checked by **predicting the result**: "after `x = 3` then `x = x + 2`, what is `x`?". The applied lesson after it spends its Concept only on the tool's syntax.
- **Concept snippets never use the Try it's names or data.** A code line in the Concept (`for card in deck:`) uses neutral names and values, as the Example does. If the Concept's snippet reads `while saved < goal:` and the Try it asks for exactly that loop over `saved` and `goal`, the Concept is the answer.
- **The Example is close to the task but not its answer.** Show exactly what the learner will see: code and its output, keys and the resulting file, a command and what it prints. In a concept (predict-the-result) lesson the Example's result must **differ** from the Try it's answer, and the Example must not be the Try it with the names swapped. Change a number so the result differs (`apples` gives 10 where `x` gives 5, section 12.1), or show the contrasting case (`start/` where the Try it asks about `opt/`; one file where the Try it has two). If the learner could answer by copying the Example's bold result, or by swapping the names in it, rewrite it.
- **A concept lesson's Try it isn't a later lesson's answer.** Its snippet shouldn't be the next applied lesson's answer with one key changed (`jj` in the concept, `jk` in the task): pick a visibly different case (`<F2>`), so the concept tests the idea and doesn't hand over the task.
- **Try it says where, what, and how to know it's done** (press **Run**, save with `:wq`, then press **Check**) and mentions **Reset**.
- **Hint:** one nudge for the most likely mistake, without giving the answer away.
- **Check:** says in plain words what is tested. A project's Check also names the lessons it draws on, by title.
- **Say the number's form.** Whenever an answer or a query result is a number the learner works out, the Try it (or the answers box's label) says what form is expected, as a slight hint: "a whole number", "to one decimal place", "as a percentage to one decimal place", "in minutes". It matters most where integer and float differ: SQLite's `7/2` gives `3`, and `AVG` gives a float. Never give the value, and choose a form that doesn't rule out the likely mistake: for an `AVG` that might be 6 or 3.6, say "to one decimal place", not "a whole number". A stored value shown unchanged (a column of prices) needs no hint. Checks still accept the equivalent forms where they can (`85` = `85.0`): `match = "number"`, `sql_rows` and `sqlcheck` already do, and so does a Python check with `exact_type=False`. A Python check that keeps the type exact (because the type is the lesson) does not, so there the hint must match what it tests. The hint is there so a learner who did the right thing is never failed for a form nobody asked for.
- **Checks never fail correct work.** Accept every reasonable right answer (spacing, quotes, `10` versus `10.0`, any order the task doesn't fix) and reject the typical mistakes. Before handing over, try your check against several correct variants and several typical mistakes, and record what you tried.
- **Every chapter ends in a project.** (Story lessons are exempt: an adventure is a lesson of its own, not a project, and a chapter of adventures needs no project at its end. A story pass earns project XP, 150, because the final question is only reachable by playing the story through.) The chapter's last lesson has `project = true`, a `criteria` check with named goals (or an `answers` check, section 5.7, or a `choice` check, section 5.8, when the project collects answers), and `builds_on` listing the earlier lessons it uses. It combines the chapter's main ideas where they fit naturally. Less scaffolding: a short brief, a mostly empty starter (comments outlining the steps are fine), and no worked example of the answer; its Concept says it brings no new idea.
  - **The project's Example shows one step of the pattern on different data, never the whole flow.** The vim project shows one of each kind of fix on a different, smaller file; the Python project shows the receipt for a single different item, not the three items and the split. If copying the Example and changing the names would finish the task, it shows too much.
  - Goals should cover the whole task. A final "matches exactly" goal (as in the vim project) is good when the result is one exact file, but isn't required. It uses only ideas from its own and earlier chapters.
- **A running project (recommended).** Each chapter's project extends the previous one where it can, so the module builds one useful thing; where it can't, keep the theme and say so honestly. In the Python module, Values to Calculations is a theme link: "Like the café order, this stores each item as a name, quantity and price in cents…" (the receipt is a new program). Calculations to Decisions is a true extension: the bill-discount project starts from the split-the-bill receipt and adds to it, and later chapters grow it into a full bill splitter.
- **Course length.** Short enough to finish in one sitting, long enough to feel like progress. `validate` doesn't check these yet; you and the reviewer do.

  | Unit | Target | Hard limit | Notes |
  | --- | --- | --- | --- |
  | Lesson | 3–8 minutes | none | Concept of 150 words or fewer, counting prose and code alike. One idea. A concept (answer) lesson takes about 2–3 minutes |
  | Chapter | 6–10 lessons including the project, about 45–60 minutes | 12 lessons | Over 12, split at an idea boundary. Each chapter still ends in a project |
  | Chapter project | 15–30 minutes | none | Combines the chapter's main ideas |
  | Module | 3–8 chapters | none | A module is a course you can name, such as "Python basics". A longer subject becomes a second module |
  | Concept lessons | about 1 in 3 lessons | none | A guide, not a quota |
  | Event case | 40 minutes as a breakout; 2–3 hours as a full-day case | none | |
- **Phones: same requirements as desktop.** Every lesson and project must be completable on a phone. The exceptions are Vim/Neovim lessons and terminal lessons, which need keyboard shortcuts, Ctrl, Tab and arrow keys. So a project must not need an editor plus a script just to collect several answers: use an `answers` check (section 5.7). Check each lesson at phone width before handing over (section 13).
- **Language: product courses use the product's terms; general courses stay neutral.** A course about a specific product uses that product's own words, exactly as its interface names them. A general course uses neutral terms (for example "data catalogue", "steward", "trust flag") and does not name any vendor's product.
- **Keys:** written explicitly, no number prefix, unique in the module, `revision = 1` for new lessons. Never rename an existing key.
- **Vim and Neovim tasks** must be solvable with the motions taught so far. Prove it with a headless key replay (section 13).
- **A module may build on another module's chapters.** It names them in `summary` and in its first lesson's Concept, and its lessons may then use those chapters' keys and ideas without teaching them again. Anything else still needs a home lesson in this module.
- **Cases (`kind = "case"`) may hand learners scaffolded SQL.** A case is an applied event, not a course, and its audience may never have written SQL. So a clue's starter may use syntax no lesson has taught (a `JOIN`, `GROUP BY`, `COUNT(DISTINCT …)`), provided the clue's Concept explains in plain words what the query does ("Reading the query"). The edit the learner is asked to make must use only skills from SQL chapter 1 (`SELECT`, `WHERE`, comparisons, `AND`/`OR`, `ORDER BY`, `LIMIT`) or syntax spelled out in that case's own Concept. A case may also offer a no-SQL route: a sibling chapter of `answer` lessons over printed query output, which works on a phone.

## 12. Annotated examples

Four complete lessons from the bundled modules, one per kind. Each file is shown as it is in the repository; the notes follow.

### 12.1 Concept lesson (`answer`): `python/01-values/03-what-is-a-variable/lesson.md`

````markdown
+++
key = "what-is-a-variable"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "work out the right-hand side first, then store it."
+++
# What a variable is

## Concept

A **variable** is a name that holds a value, like a labelled box. You put a value in the box, and later you use the name to get the value back.

Programs write this with `=`:

```
x = 3
```

Read `=` as "store", not "equals". This line means "store 3 in the box called `x`".

A box holds one value at a time. Storing a new value replaces the old one.

The right-hand side of `=` is always worked out first, and then the result is stored. So `n = n + 1` makes sense: take what's in `n`, add 1, and put the result back in `n`.

## Example

```
apples = 4
apples = apples + 6
```

Line 1 stores 4 in `apples`. On line 2, the right-hand side is worked out first: `apples + 6` is 4 + 6 = 10. Then 10 is stored in `apples`, replacing the 4.

At the end, `apples` holds **10**.

## Try it

Predict the result. After these two lines run, what number is in `x`?

```
x = 3
x = x + 2
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 5.
````

`solutions/01-values/03-what-is-a-variable/answer.txt`:

```
5
```

Notes:

- No `editable`: answer lessons don't have starter files.
- `match = "number"` accepts `5`, `5.0` and ` 5 `.
- The idea (a variable) isn't Python-specific, so it comes before the Python lesson that uses it. The task is "predict the result", testing understanding, not recall.
- The Example uses `apples` and `+ 6`; the task uses `x` and `+ 2`: the same pattern, a different answer (10, not 5), as section 11 requires. Swapping the names alone would not do.
- The Concept's snippet uses `n`, never the Try it's `x` (section 11).
- No `## Hint` here, so no **Hint** button. The check's `hint` still appears in the failure message.

### 12.2 Editor lesson with Run (`editor` + `python`): `python/02-calculations/02-arithmetic/`

`lesson.md`:

````markdown
+++
key = "arithmetic"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Arithmetic in Python

## Concept

Python uses the same four operators, `+ - * /`, with the same order: `*` and `/` before `+` and `-`, brackets first.

You can use variables in a calculation, and store the result in another variable. Python looks up each variable's value, works out the sum, then stores the answer.

In Python, `/` always gives a `float`, even when the division comes out even: `6 / 2` is `3.0`, not `3`.

## Example

```python
width = 4
height = 3
area = width * height
half = area / 2
print(area)
print(half)
```

Output:

```
12
6.0
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Three prices are set at the top of `main.py`. Below them, make two variables:

- `total`: the three prices added together
- `average`: `total` divided by 3, as a decimal (don't round it)

Let Python do the sums: use the variable names, not numbers you've worked out yourself.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`average` needs `total` to exist already, so make `total` first. Python runs from the top down.

## Check

`total` must be 29 and `average` must be 29 / 3 (a float). Both must be calculated, not typed in.
````

`main.py` (the starter):

```python
price_a = 7
price_b = 12
price_c = 10

# total: the three prices added together

# average: total divided by 3

print(total)
print(average)
```

`check.py`:

```python
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
m = checkkit.load_module(path)
checkkit.report(checkkit.expect_computed(m, path, {"total": 29, "average": 29 / 3}))
```

`solutions/02-calculations/02-arithmetic/main.py`:

```python
price_a = 7
price_b = 12
price_c = 10

total = price_a + price_b + price_c
average = total / 3

print(total)
print(average)
```

Notes:

- `script` is relative to the lesson folder, where `check.py` sits; the check finds the learner's file through `WORK_DIR` and the helper through `MODULE_DIR`.
- The starter fails: `total` isn't defined, so `load_module` reports the error as a fail line.
- `expect_computed` rejects `total = 29` typed in by hand, and checks that `average` is a `float`.
- The "what is arithmetic" concept lesson comes just before this one, so the Concept here covers only Python's syntax and the `float` result of `/`.

### 12.3 Neovim lesson (`neovim` + `file_equals`): `vim/01-moving/05-delete-lines/`

`lesson.md`:

````markdown
+++
key = "delete-lines"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "shopping list\nmilk\nbread\ntea\n"
+++
# Deleting lines

## Concept

Pressing an operator twice makes it act on the whole line the cursor is on. So `dd` deletes the current line, wherever the cursor is on it, and the lines below move up to fill the gap.

It's the quickest way to delete one line: `dj` would take the line below as well.

## Example

A file holds three colours, and the cursor is on line 1:

```
red
green
blue
```

You press `j` to move to `green`, then `dd`. The file becomes:

```
red
blue
```

## Try it

Delete the `eggs` line from `practice.txt`. Move to it, delete it with `dd`, then save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

**Want more practice?** `:Tutor` lesson 2 is all about deleting. Leave it with `:q!`, then press **Reopen**.

## Hint

If you deleted the wrong line, press `:q!` and `Enter` to quit without saving, then **Reopen** and try again.

## Check

`practice.txt` must be unchanged apart from the `eggs` line being gone.
````

`practice.txt` (the starter):

```
shopping list
milk
eggs
bread
tea
```

`solutions/01-moving/05-delete-lines/practice.txt` is the file with `eggs` removed.

Notes:

- Neovim opens `editable[0]`, so the practice file is listed first.
- `file_equals` ignores spaces at line ends and trailing blank lines, so an extra empty line left behind doesn't fail.
- The task needs only `j` (taught earlier) and `dd` (this lesson). Its key replay: `jjdd:wq` (section 13).

### 12.4 Project (`criteria`): `vim/01-moving/12-tidy-the-file/`

`lesson.md`:

````markdown
+++
key = "tidy-the-file"
work_area = "neovim"
editable = ["practice.txt"]
project = true
builds_on = ["save-and-quit", "delete-lines", "words", "file-ends", "line-ends", "find", "counts"]

[check]
type = "criteria"

[[check.items]]
name = "extra lines deleted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" extra-lines"]

[[check.items]]
name = "doubled and stray words trimmed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" trimmed"]

[[check.items]]
name = "typo fixed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" typo"]

[[check.items]]
name = "file matches the target exactly"
[check.items.check]
type = "file_equals"
file = "practice.txt"
expected = """
Packing list for the beach
- towel
- sunscreen
- hat
- book
- snacks
- water bottle
- umbrella
- phone charger
"""
+++
# Project: tidy the file

## Concept

This is the chapter's project. There's no new idea in it. Instead, you'll use what this chapter taught, all together, to tidy up a messy file.

`practice.txt` is a packing list that someone left half-finished. It has lines that shouldn't be there, words doubled up, notes tacked on the end of lines, and a spelling mistake. Choosing the quickest motion for each fix is the skill you're practising.

## Example

A smaller messy file, with the cursor on line 1:

```
REMOVE ME
- apples apples
- pears (ripe ones)
```

| You press | What happens |
|---|---|
| `dd` | `REMOVE ME` is gone |
| `w` `w` then `D` | `- apples ` is left; Check ignores spaces at the end of a line |
| `j` `0` `f(` `h` `D` | `- pears` is left |

The file afterwards:

```
- apples
- pears
```

There's more than one way to make each fix. Any keys are fine, as long as the file ends up right.

## Try it

Tidy `practice.txt` so that it reads exactly this:

```
Packing list for the beach
- towel
- sunscreen
- hat
- book
- snacks
- water bottle
- umbrella
- phone charger
```

That means:

- delete the first and last lines, the second `- hat` and the three `junk line` lines;
- trim `- sunscreen sunscreen`, `- book (the one …)` and `DRAFT DRAFT - water bottle` down to the words above;
- fix the spelling of `umbrela`.

Save and quit with `:wq`, then press **Check**. Each goal ticks off on its own, so you can check part-way: save with `:w`, press **Check**, and carry on. Press **Reset** to start again.

## Hint

Three lines in a row can go with one count and `dd`. For `DRAFT DRAFT - water bottle`, find the `-` and delete back to the start of the line.

## Check

Four named goals, each checked on its own:

- **extra lines deleted:** no `XXX`, `junk line` or `end of draft` lines are left, and `- hat` appears once.
- **doubled and stray words trimmed:** there are lines reading exactly `- sunscreen`, `- book` and `- water bottle`.
- **typo fixed:** there's a line reading exactly `- umbrella`.
- **file matches the target exactly:** `practice.txt` is the nine lines above. Spaces at the end of a line are ignored.

It draws on: Typing, saving and quitting; Moving with h, j, k and l; Motions and operators; Deleting lines; Moving by word; Jumping to the top and bottom; Jumping along a line; Finding a character on a line; and Counts.
````

`check.sh`:

```sh
# Checks one goal of the tidy-the-file project, named by the first argument.
# Prints one {"fail": "..."} line per problem; no fail lines means the goal is met.
# Trailing spaces at the end of a line are allowed, as in a file_equals check.

file=practice.txt
fail() { printf '{"fail": "%s"}\n' "$1"; }

if [ ! -f "$file" ]; then
    fail "$file doesn't exist yet"
    exit 0
fi

# Exactly one line matching the regular expression $1 (spaces allowed at the end).
one_line() {
    n=$(grep -c -e "^$1 *\$" "$file")
    [ "$n" -eq 1 ]
}

case "$1" in
extra-lines)
    grep -q -e 'XXX' "$file" && fail "the 'XXX delete this line XXX' line is still there"
    grep -q -e 'junk line' "$file" && fail "the 'junk line' lines are still there"
    grep -q -e 'end of draft' "$file" && fail "the '---- end of draft ----' line is still there"
    one_line '- hat' || fail "there should be exactly one '- hat' line"
    ;;
trimmed)
    one_line '- sunscreen' || fail "no line reads exactly '- sunscreen'"
    one_line '- book' || fail "no line reads exactly '- book'"
    one_line '- water bottle' || fail "no line reads exactly '- water bottle'"
    ;;
typo)
    one_line '- umbrella' || fail "no line reads exactly '- umbrella'"
    ;;
*)
    fail "unknown goal '$1'"
    ;;
esac
exit 0
```

The starter `practice.txt` is the messy packing list; `solutions/01-moving/12-tidy-the-file/practice.txt` is the nine target lines.

Notes:

- It's the chapter's last lesson, so `project = true`. All top-level keys, including `builds_on`, sit above `[check]`.
- `builds_on` lists keys of earlier lessons; the lesson screen shows their titles under "You'll use", and `## Check` names them in words.
- One script serves every goal, picked by its first argument. It runs in the working copy, so `practice.txt` needs no path. It always exits 0 and reports problems as fail lines.
- The goals are partial steps towards the last, exact one, so the learner sees progress part-way through.
- The Example tidies a different file, so it shows the moves without giving the answer.
- The Python module's project (`python/02-calculations/08-split-the-bill/`) has the same shape with a `check.py` that takes the goal name, uses checkkit, and adds `[run]` because it's an editor lesson.

## 13. Before you hand it over

Work through this list for each module.

- [ ] `module.toml` has `id`, `version`, `title`, `kind` and `summary`, plus `requires = ["local"]` when any lesson needs a terminal or Neovim, or runs a `command` check or a `[run] cmd` (section 2, a hint only: section 8.3); `glyph` and `accent` if you want them.
- [ ] A module with alternative routes (a case with and without SQL) has `[certificate] complete_when` naming the lesson every route ends on, so finishing one route completes it (section 2).
- [ ] Every chapter folder has `_chapter.md` with a `# ` title, and its last lesson is a project with `project = true`, a `criteria` (or `answers` or `choice`) check and `builds_on`.
- [ ] Chapters have 12 lessons or fewer; every lesson and project except Vim/Neovim and terminal ones can be finished on a phone.
- [ ] Every lesson has an explicit `key` (no number prefix, unique) and `revision = 1` or no `revision`; top-level keys sit above `[check]`; `[run]` is only on editor lessons.
- [ ] Every lesson has `# Title`, `## Concept`, `## Example`, `## Try it` and `## Check`, and follows section 11: one idea, nothing used before it's taught, the Example isn't the answer, Try it mentions **Reset**, every button name is bold.
- [ ] No "on the right" or "on the left"; Australian English. `grep -rn -i "on the right\|on the left" <module folder>` prints nothing (use the path to your module, wherever it is).
- [ ] Chapters are named by title, never by number: `grep -rn -i "chapter [0-9]\|\bch[0-9]" <module folder>` prints nothing (section 7).
- [ ] Top-level keys sit above `[check]`, and `[run]` comes last (`validate` reports an unknown or misplaced key; fix the file, don't rename the key to make it go away).
- [ ] Every fail message is escaped (section 5.5). Run each check script by hand on a broken working copy: no failure may read "the check script printed a malformed fail line".
- [ ] Every image is in `assets/`, has alt text that says what it shows, and reads well on a dark and a light theme (solid background, no transparent one) (section 7).
- [ ] Every `editable` file has a starter; every lesson has a folder under `solutions/` (with `answer.txt` for answer lessons, `answers.toml` for answers lessons).
- [ ] Every operator or symbol in a Try it snippet (`*`, `..`, `#`) appears in this lesson's Concept or an earlier one; list them per lesson (section 11).
- [ ] No Concept snippet uses the Try it's names or data: compare the identifiers and numbers in each Concept's code with the Try it and the starter, and rename any overlap.
- [ ] Concept lessons: the Example's result is not the Try it's answer. Write the two values side by side for every concept lesson; if they're equal, or the Example is the Try it with names swapped, rewrite the Example (section 11).
- [ ] No concept lesson's Try it is a later lesson's answer with one key or name changed (section 11).
- [ ] For each project goal that names a file or a location, a variant with that file empty and the effect produced elsewhere fails that goal (section 8.2).
- [ ] Every numeric answer or result the learner works out names its form in the Try it or the box label ("a whole number", "to one decimal place", "in minutes"), without giving the value, and its check accepts the equivalent forms (`85` and `85.0`) (section 11).
- [ ] For every `regex` answer, try `It's <answer>`, the answer with a short reason after it (`config/nvim, because it comes first`), and each shorter or longer correct form (section 5.1).
- [ ] Each check was tried against several correct variants and several typical mistakes. Correct ones pass; mistakes fail with a helpful message. Record what you tried.
- [ ] Every check was tried with `trainer check` (section 8.2) against the correct variants and the mistakes, on a folder made from the starter.
- [ ] A lesson with `[setup]` was tried from a folder made by `trainer start` (section 8.1.1), and its solution is a `<lesson>.steps.sh` a learner could type.
- [ ] Lesson-mode checks (`nvim_config = "lesson"`) were run on a broken `init.lua`, once with a syntax error and once with a runtime error: each reports the start-up error first, and none reads "the check script printed a malformed fail line"; and once with an autocommand or mapping whose action errors (a function name in quotes): no check may crash.
- [ ] No bare `nvim` was run: only `nvim --clean`, the sandbox form or `trainer check` (section 8.2).
- [ ] Every edge a task states (inclusive dates, `>=` thresholds) has a row on it in the seed, or the check can't fail the off-by-one. Look each edge up in the data before you write the question.
- [ ] Neovim tasks: replay the expected keys headlessly on a copy of the starter, and compare the result with the solution:

  ```sh
  mkdir -p /tmp/replay && cp modules/vim/01-moving/05-delete-lines/practice.txt /tmp/replay/ && cd /tmp/replay && nvim --clean -n --headless -c 'call feedkeys("jjdd:wq\r", "tx")' practice.txt && diff practice.txt <repo>/modules/vim/solutions/01-moving/05-delete-lines/practice.txt
  ```

  Use only keys taught by that lesson or earlier ones. In a lesson-mode lesson, replay inside the sandbox form instead, never with `--clean` (section 8.2). Replay the Try it's test-drive steps too, starting from the solution (section 8.2). A replay may differ from the solution by blank lines only.
- [ ] Preview a lesson in the app: `cargo run -- local --modules <dir> --port 4800`, open a lesson and add `?preview=1` to its route (e.g. `#/l/<id>/<key>?preview=1`) for a button that runs the check against the solution. Check that it reads well at phone width too (390×844: no sideways scroll, controls at least 44 px tall), and `document.documentElement.scrollWidth` is 390 on every answer and editor lesson (check each one, not a sample). If you have no browser, say so when you hand the module over: the reviewer does this check.
- [ ] Adventures (section 15): `trainer validate` is clean, with no story line in its output.
- [ ] Adventures: every fatal ending's `better` reads well on its own, as advice to someone who has just lost, and says why the better move is better.
- [ ] Adventures: the story was played once to each ending, fatal and good, in the app (or the path replayed), and each fatal ending's "Go back" step is the one that really sealed it.
- [ ] Finally:

  ```sh
  trainer validate modules/<id>
  ```

  (or `cargo run -q -- validate modules/<id>` from the repository). It must print `ok: <id> — N lessons` and nothing else.

## 14. Starter module

The starter module, `example-course`, is a small complete course to copy: one chapter of three lessons, one of each common kind. Download it with the **Download starter module** button at the top of this page (`GET /api/help/starter.zip` gives `example-course.zip`), or copy the files below.

**The download is made from this section.** Each file below is the fenced block on the line straight after a `<!-- starter: <path> -->` comment (the comment doesn't show on GitHub or in the app), and the server zips those blocks as `example-course/<path>`, with one more file: `_lib/checkkit.py`, a copy of the Python module's check library (section 10), which the Python lesson's check uses. So the starter is always exactly what this reference shows, and `cargo test` (`tests/course_starter.rs`) checks that it passes `trainer validate`, `trainer validate --sandbox` and an import's dry run. A file block uses a longer fence than any fence inside it (four backticks around a `lesson.md`).

| Lesson | What it shows |
| --- | --- |
| `01-what-a-variable-holds` | A concept lesson: `answer`, `match = "number"`, predict the result (sections 5.1, 12.1) |
| `02-work-it-out` | An editor lesson: a `python` check with `[run] python`, so it runs on a server with the sandbox (sections 5.9, 6, 8.3) |
| `03-cafe-bill` | The chapter's project: an `answers` check with a stretch box, so it works on a phone (sections 5.7, 11) |

To start a course from it:

1. Unzip it and rename the folder to your course's id.
2. In `module.toml`, change `id` (the same as the folder), `title`, `summary` and `glyph`, and keep `version = "1.0.0"` until it is first imported.
3. Replace the lessons with yours, keeping each kind's shape, and rename or add chapters (sections 1, 3). Every lesson keeps a folder under `solutions/` (section 9).
4. Run `trainer validate <folder>` until it prints `ok: <id> — N lessons`, and work through section 13.
5. Pack the folder with `trainer pack <folder> --out <id>.zip` (section 14.2) and import it, with a dry run first.

### 14.1 The files

`module.toml`:

<!-- starter: module.toml -->
```toml
id = "example-course"
version = "1.0.0"
title = "Example course"
kind = "tech"
summary = "A three-lesson example to copy: a concept lesson, a Python lesson with Run, and a project."
glyph = "ex"
```

`01-first-steps/_chapter.md`:

<!-- starter: 01-first-steps/_chapter.md -->
```markdown
# First steps
```

`01-first-steps/01-what-a-variable-holds/lesson.md`:

<!-- starter: 01-first-steps/01-what-a-variable-holds/lesson.md -->
````markdown
+++
key = "variable-value"
work_area = "answer"

[check]
type = "answer"
expected = "10"
match = "number"
hint = "work out the right-hand side with the value n holds, then store it."
+++
# What a variable holds

## Concept

A **variable** is a name for a value. Programs store a value with `=`:

```
x = 3
```

Read `=` as "store": this line stores 3 under the name `x`. A variable holds one value at a time, so storing a new one replaces the old.

The right-hand side of `=` is worked out first, and then the result is stored. So `x = x + 1` takes the value `x` holds, adds 1 (`+` adds two numbers), and stores the result back in `x`.

## Example

```
apples = 4
apples = apples + 3
```

Line 1 stores 4 in `apples`. On line 2, `apples + 3` is worked out first: 4 + 3 = 7. Then 7 is stored in `apples`, replacing the 4.

At the end, `apples` holds **7**.

## Try it

Predict the result. After these two lines run, what number is in `n`?

```
n = 6
n = n + 4
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Line 2 starts from the value line 1 stored.

## Check

The answer must be the number 10.
````

`solutions/01-first-steps/01-what-a-variable-holds/answer.txt`:

<!-- starter: solutions/01-first-steps/01-what-a-variable-holds/answer.txt -->
```
10
```

`01-first-steps/02-work-it-out/lesson.md`:

<!-- starter: 01-first-steps/02-work-it-out/lesson.md -->
````markdown
+++
key = "work-it-out"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"

[run]
python = "main.py"
+++
# Work it out

## Concept

Python works out sums with `+` (add), `-` (take away), `*` (times) and `/` (divide). A sum can use variables: Python looks up each one's value, works out the answer, and `=` stores it.

`print(...)` shows a value in the output, so you can see what a variable holds.

## Example

```python
width = 5
height = 2
area = width * height
print(area)
```

Output:

```
10
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets a `price` and a `quantity`. Change the line `total = 0` so that Python works out the price times the quantity. Use the variable names, not a number you've worked out yourself.

Press **Run** to see the total, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`*` multiplies, and the right-hand side can use `price` and `quantity` by name.

## Check

`total` must be the price times the quantity (12), worked out from the variables rather than typed in, and printed.
````

`01-first-steps/02-work-it-out/main.py` (the starter):

<!-- starter: 01-first-steps/02-work-it-out/main.py -->
```python
price = 4
quantity = 3

# total: the price times the quantity
total = 0

print(total)
```

`01-first-steps/02-work-it-out/check.py`:

<!-- starter: 01-first-steps/02-work-it-out/check.py -->
```python
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
m = checkkit.load_module(path)
fails = checkkit.expect_computed(m, path, {"total": 12})
if not fails and "12" not in checkkit.run_script(path).split():
    fails = ["print total, so that Run shows it"]
checkkit.report(fails)
```

`solutions/01-first-steps/02-work-it-out/main.py`:

<!-- starter: solutions/01-first-steps/02-work-it-out/main.py -->
```python
price = 4
quantity = 3

# total: the price times the quantity
total = price * quantity

print(total)
```

`01-first-steps/03-cafe-bill/lesson.md`:

<!-- starter: 01-first-steps/03-cafe-bill/lesson.md -->
````markdown
+++
key = "cafe-bill"
work_area = "answer"
project = true
builds_on = ["variable-value", "work-it-out"]

[check]
type = "answers"

[[check.items]]
label = "bill at the end"
match = "number"
expected = "15"
hint = "bill was worked out on line 3, before cups changed."

[[check.items]]
label = "cups at the end"
match = "number"
expected = "6"

[[check.items]]
label = "Stretch: bill, worked out again at the end"
match = "number"
expected = "18"
optional = true
+++
# Project: the café bill

## Concept

This project brings no new idea. It puts **What a variable holds** and **Work it out** together: read a short program and say what each variable holds when it ends.

## Example

One step of the pattern, on different data:

```
pens = 2
pens = pens + 5
```

At the end, `pens` holds **7**.

## Try it

A café program runs these four lines:

```
cups = 5
cost = 3
bill = cups * cost
cups = cups + 1
```

Type what `bill` and `cups` hold at the end, each a whole number, then press **Check**. The last box is a stretch goal: what would `bill` be if line 3 ran again after line 4? Press **Reset** to clear your answers.

## Hint

A variable keeps its value until a line stores a new one in it. Line 4 stores a new value in `cups`, not in `bill`.

## Check

`bill` must be 15 and `cups` 6; the stretch box is 18. It draws on **What a variable holds** and **Work it out**.
````

`solutions/01-first-steps/03-cafe-bill/answers.toml`:

<!-- starter: solutions/01-first-steps/03-cafe-bill/answers.toml -->
```toml
answers = ["15", "6", "18"]
```

Notes:

- `_lib/checkkit.py` isn't shown here: it is `modules/python/_lib/checkkit.py`, copied into the download as section 10 says a new Python module should. Write every Python check with it, as this one does.
- **Don't run the learner's code yourself** with `runpy`, `exec` or `import`. It runs in the check's own process (the sandbox has no other processes, section 10, *On the server*), so a `main.py` that calls `os._exit(0)` or replaces `print` would end or silence the check and pass it. `load_module` and `run_script` run it isolated: `os._exit` ends only the learner's run, and `builtins`, the streams and `sys.modules` are put back before `report` writes the fail lines. `tests/course_starter.rs` checks that both tricks fail.
- The starter fails (`total = 0`) and the solution passes, as `validate` requires (section 9). `expect_computed` also fails a `total = 12` typed in by hand. The answer is never in a fail message, which is why the printed output is checked with `split()` rather than `expect_output` (whose message names the expected lines).
- On a server with the sandbox all three lessons run; without it, the two answer lessons still do (section 8.3).

### 14.2 Importing a course

A course comes to a server as a `.zip`: an upload on the course management screens, or a GitHub source's zipball (*GitHub sources*, below). Each course in it is vetted before anyone can see it, and nothing of it runs on the server itself. **A new server has no courses** (its Courses screen says "No courses yet"): every course on it, the repository's own `modules/` included, arrives this way.

**Making a package: `trainer pack`.** `trainer pack <module-dir>... --out <file.zip>` writes one or more module folders as one package in exactly the layout below, each course in a folder named by its id:

```sh
trainer pack modules/* --out library.zip
```

Each folder must pass `trainer validate` first, or nothing is written and the problems are printed. Dotfiles (`.DS_Store` and the like; a solution's `.removed` list is kept) and `__pycache__/` folders are left out, as an import would skip them; a lesson's `solutions/<chapter>/<lesson>.modes` list is not a dotfile, so it is packed like any other file; a symbolic link, or the same id twice, refuses the package. The zip is deterministic (the same files give the same bytes), and `pack` reads it back with the server's own package reader before writing it, so the caps below are checked too. It prints what it packed: `packed 8 courses (case-0 0.1.0, …) into library.zip: 906 files, … bytes`. Packing all of the repository's `modules/` gives one package within the caps, and `tests/no_bundled.rs` checks that it vets and installs every one of them.

**Layout.** One wrapper folder at the top is stripped (GitHub's `<owner>-<repo>-<sha>/`, or the folder Finder zips). A course is a folder holding `module.toml`, at the top, in a folder at the top, or in a folder under `modules/`. For a GitHub source with a folder set, the same rules apply under that folder, and everything outside it is skipped. One zip may carry several courses.

**Skipped, and listed in the import's report:** files outside every course folder (a repository's `README.md`, `LICENSE` and `.github/`), Finder's `__MACOSX/` and `.DS_Store`, and, inside a course folder, dotfiles and `__pycache__/` folders, except a solution's `.removed` (section 9). A lesson's modes list (`solutions/<chapter>/<lesson>.modes`, section 9) isn't a dotfile and is kept, by older servers too.

**Refused:**

- symbolic links and anything else that isn't a plain file or folder; encrypted entries, and compression other than stored or deflate;
- names that aren't plain relative paths: a leading `/` or `\`, any backslash or `:`, a `.` or `..` part, an empty part;
- any name in the zip, inside a course folder or not, holding a control character or an invisible formatting character (bidi overrides and isolates, zero-width characters);
- **a course file's path that isn't plain ASCII**: a Mac folds Unicode case and normalises accents when it compares names, so two different non-ASCII names could be one file there;
- two paths that differ only in case, and a file that is also a folder.

**Caps.**

| What | At most |
| --- | --- |
| The zip | 25 MB, with 32,000 entries (files and folders, skipped ones included) and names of 1,024 bytes |
| Each course's files | 2,000 files and 20 MB, the most a course can sync. Each file at most 5 MB, with a path of 255 bytes |
| The package's course files, all courses together | 8,000 files and 80 MB of course files (inside the 25 MB zip): a library zip or a GitHub repository holding several courses counts as one package |
| A deflated file | 100 times its compressed size (files up to 64 KiB are exempt) |
| A check's module inputs | 4 MiB and 256 files (section 10, *On the server*): the module's `_lib/` and `_data/`, the chapter folder's plain files and the lesson folder. A check over it fails on a server, so vetting with the sandbox refuses the course |

A package with a course over its own cap, or over the package's caps in all, is refused as a whole, before any course is vetted, and the message names the course or the package. Split a bigger library into separate uploads, or separate GitHub sources each naming its own folder.

**Versions.**

- The `id` follows section 2, and can't be `upload` (reserved: the manage screens' upload address is `/api/manage/courses/upload`). On a server started with `--modules` (a developer's or a test's; the deployed server has none, so this never applies there), the ids of the courses in that folder are reserved too.
- `version` must be `MAJOR.MINOR.PATCH` exactly (section 2).
- The same version with the same content changes nothing; the same version with different content is refused (bump the version); a version lower than one installed is refused (roll back to a kept version instead).
- **Any change to a course's files is a version bump, `_lib/` included.** A shared helper such as `_lib/sqlcheck.py` or `_lib/casecheck.py` grades every lesson that calls it, so changing it changes the course: bump the `PATCH` at least (sql, case-0 and case-1 went to `0.1.1` when R4 changed how their helpers compare NULLs and blobs), then re-import the course on each server that has it. A server keeps grading with the version it has until then.
- A course already imported from elsewhere (an upload, or another GitHub source) is refused: remove it there first, or pick another id. An id still held by a *removed* course from elsewhere is refused too, naming where it came from: restore it from there, or pick another id.

**Vetting.** The course is loaded and given every check of `validate` that runs nothing: load errors, starters, images, link schemes (section 7), check and seed paths (sections 5.4, 5.9) and answers files. On a server with the sandbox, every lesson whose check runs code then runs it there, as `trainer validate --sandbox` does: the solution must pass and the starter must fail. A lesson that can't run on a server (section 8.3) gets the static checks only and is listed as checked statically only. A dry run (`?dry_run=true` on the upload or on a GitHub import) does all of this and installs nothing.

**GitHub sources.** A source is a GitHub repository, `owner/name`, with an optional branch, tag or commit (the default branch without one) and an optional folder to look for courses in. Adding a source fetches nothing; an import does:

1. The server asks `api.github.com` which commit the branch, tag or commit names, then for that commit's zipball, and follows one redirect, only to `codeload.github.com`. It contacts no other host. The import records the commit, and the source shows its last check (when, which commit, and the result).
2. The zipball is read as an upload is (layout, refusals and caps above), then vetted. A new course installs and activates; an update follows the same version rules as an upload.

- **Private repositories** need a token: a fine-grained token with read-only *Contents* on that one repository. Paste it into the source's token field. It is write-only: no screen or route ever shows it again, only whether one is set, when and by whom. It is sent only to `api.github.com`, never to `codeload.github.com` or a redirect. Clearing it, or removing the source, deletes it.
- **One import at a time.** A GitHub import and an upload share one slot, taken before anything is fetched or read: a second one is refused with "Another import is running" (or, while the daily check runs, "The daily check is running; try again in a minute"). An upload's body must arrive within two minutes.
- **Errors** are short and fixed: "token rejected or repo not found" (a private repository without a working token looks the same as a missing one), "branch, tag or commit not found", "rate limited" (with when GitHub's limit resets), "GitHub unreachable", "the repository's archive is over the 25 MB package limit", "GitHub redirected to a host the server doesn't contact" (the zipball's redirect led somewhere other than `codeload.github.com`), and "GitHub answered unexpectedly" (any other answer).
- **The daily check.** Once a day (`--update-check-hours`), and on **Check now**, the server asks each source which commit it names now. An unchanged commit costs one request and nothing more. A new one is downloaded and vetted as an import is, and each newer version it finds is installed as ready, never switched on: learners keep the version they have until someone presses **Update** (one course) or **Update all**. A version that fails vetting installs nothing; the Updates screen lists it with its problems, as `file:line: reason`, until the repository changes again. A course a live event is using is never updated: Update skips it, naming the event, until the event closes. Bump `version` in `module.toml` for every change you push, or the check refuses the changed course ("bump the version").
- **A moved or renamed repository** is reported as moved, and the server doesn't follow it: remove the source and add it under its new name.
- **Removing a source** is refused while any course imported from it is still in the library: remove those courses first. Adding the same repository, branch and folder again brings the same source back, without its old token, and importing from it restores the courses removed with it. A different branch or folder is a separate source, which can't claim those course ids.
- **Who may use a source.** Under `--facilitator-course-scope own`, only the facilitator who added a source (or an admin) can set its token, import through it or remove it, because an import uses the source's token. Add your own source for the same repository instead.
- **Who sees an imported course.** A GitHub import takes no visibility rule: a new course from it is visible to everyone, as an upload without one is. Set who sees it on the course's page afterwards.

**Where errors show.** The import's report on the course management screens lists each refused course's problems as `file:line: reason`, naming files by their place in the course, as `validate` prints them, with the lessons checked statically only and the files skipped. A refused course leaves nothing installed, and its log keeps the outcome. Run `trainer validate` (and `trainer validate --sandbox` where you have the runtime) before importing: an import refuses what they report. On a server, the import's report is the check: a dry run vets every course in the server's own sandbox, so use **Validate only** to check a package there before installing it.

## 15. Adventures

An adventure is a choose-your-own-adventure lesson. The learner reads a scene, picks one of two to four choices, and learns facts as they go (a notebook called **What you know**). Wrong turns can end in a **fatal ending**: the story says what happened, names the decision that sealed it, and offers a better move. A **good ending** unlocks one final question, an ordinary `answer` check; a correct answer passes the lesson. Then a path review shows the learner's path against the best path.

An adventure is a lesson with `work_area = "story"`, so it has progress, a pass, sync, assignments and a library card like any other lesson. A module of adventures has `kind = "adventure"` (section 2); a story lesson may sit in a module of any kind. A story pass earns 150 XP, the same as a project (section 11).

### 15.1 The lesson folder

```
<module>/
  module.toml                         # kind = "adventure"
  01-adventures/
    _chapter.md
    01-the-number-that-doesnt-match/
      lesson.md                       # front matter, # Title, ## Brief, ## Final question, ## Hint
      facts.toml                      # the notebook's lines
      scenes/
        start.md                      # the first scene (required)
        inventory.md                  # one file per scene: <id>.md
        ...
  solutions/01-adventures/01-the-number-that-doesnt-match/
    answer.txt                        # the final question's answer
```

| File | Holds |
| --- | --- |
| `lesson.md` | Front matter: `key`, `work_area = "story"`, and a `[check]` that is an `answer` check (section 5.1) for the final question. No `editable`, no `[run]`. Body: `# Title`, then `## Brief` (the situation, shown before step 1), `## Final question` (shown only after a good ending) and `## Hint` (also held back until a good ending). The loader reports any of the three headings that is missing. |
| `facts.toml` | One `[[facts]]` table per notebook line, with `id` and `text`. |
| `scenes/<id>.md` | One scene per file: TOML front matter between `+++` lines, then the story text in Markdown. The `id` must match the file name. |
| `solutions/.../answer.txt` | The final question's answer, as for any `answer` lesson (section 9). The check must pass on it. |

Scene ids use letters, digits, `_` and `-` only (checked against the file name). Fact ids are not checked for characters or for duplicates, so keep each one short and unique within the lesson: a repeated id makes `reveals` and `needs` ambiguous. Story lessons have no starter files.

### 15.2 Scene keys

| Key | Required | Meaning |
| --- | --- | --- |
| `id` | yes | Matches the file name. `start` is the first scene. |
| `question` | no | The prompt above the choices ("What do you do first?"). Leave it out on an ending. |
| `reveals` | no | Fact ids added to the notebook on arriving at this scene. |
| `[[choices]]` | on every scene that isn't an ending | One table per choice: `text` (the button), `to` (a scene id), optional `needs` (fact ids) and optional `cost`. |
| `ending` | no | `"fatal"` or `"good"`. An ending has no choices. |
| `decisive` | on a fatal ending | The id of the scene whose choice sealed this ending. |
| `better` | on a fatal ending | The better move, in Markdown. |

Unknown keys are errors, in scenes, choices and `facts.toml`: `unknown key "foo"`. A missing required key (a scene without `id`, a choice without `to`, a fact without `text`) is reported with the TOML parser's own message.

A choice has four keys:

| Choice key | Meaning |
| --- | --- |
| `text` | The button's label. |
| `to` | The scene it leads to. Two choices in one scene can't lead to the same scene. |
| `needs` | Fact ids. The choice is **hidden**, not greyed out, until the learner knows all of them (section 15.3). |
| `cost` | One line shown in the path review when the learner took this choice and it was a detour from the best path. Say what it cost in time or trust. |

### 15.3 Hidden choices: `needs`

A choice with `needs = ["owner"]` doesn't show until the notebook holds the fact `owner`, which some earlier scene's `reveals` added. It is hidden so that it doesn't point the way. The notebook holds only what *this* learner has found, so two learners on different paths see different buttons.

A scene can be reached with several different notebooks, and each must leave at least one choice visible. Give every scene a choice with no `needs`, or make sure the facts it needs are certain to have been found on every route in.

### 15.4 Endings

- A **good** ending (`ending = "good"`) leads to the final question. Any good ending counts.
- A **fatal** ending (`ending = "fatal"`) must have `decisive` and `better`.
  - `decisive` is the scene whose choice made this ending certain, not just the last click. It must lie on **every** path to the ending, so that "the decision that sealed it" is always true.
  - `decisive` names a scene with choices: never the ending itself, and never another ending. It must name a scene the story has.
  - `better` says what the better move was, and why, in Markdown. The learner sees it next to **Go back to step N** (the decisive step) and **Start again**.
- A story needs at least one good ending.

### 15.5 The best path is computed

Never write the best path. The player computes it, through the story route; the validator only checks that a good ending can be reached. It is the shortest path from `start` to any good ending that respects `needs`, with ties broken by choice order (the earlier choice wins). So it can't drift from the story. The path review compares the learner's path with it and lists each choice the learner took that wasn't the best path's move at that step and has a `cost`.

### 15.6 Going back

Going back is allowed at any time and costs nothing. **Back one step** drops the last scene from the learner's path. On a fatal ending, **Go back to step N** returns to the `decisive` scene's last visit on that path. Either way the notebook is rebuilt from the path that remains, so the learner doesn't keep facts found on the path that failed. The learner's path is saved with their progress, so a reload or another device carries on from the same step.

### 15.7 The final question

The final question is an ordinary `answer` check in `lesson.md`, and any `match` mode of section 5.1 works. It, the hint and **Show answer** are refused until the learner's saved path ends at a good ending: the server answers `reach a good ending first`, and the lesson doesn't carry the question's text until then. Write the question so that it can only be answered well by a learner who found the facts the good endings rest on, and so that the facts the story gives (not outside knowledge) decide the answer. Keep `hint` in `[check]` and `## Hint` in the body, as for any lesson.

### 15.8 What `validate` checks

`trainer validate` checks the story as part of the module, so a downloaded module is checked too. Each problem is reported as `file:line: reason`. These are the reasons, exactly as printed (`<…>` stands for your ids and files).

Loading the files:

| Message | Meaning |
| --- | --- |
| `missing `## Brief` heading`, `missing `## Final question` heading`, `missing `## Hint` heading` | `lesson.md` lacks a required heading. |
| `a story lesson's final question needs an answer check` | The `[check]` isn't `type = "answer"`. |
| `cannot read facts.toml: <reason>` | `facts.toml` is missing or unreadable. |
| `cannot read scenes folder: <reason>` | There is no `scenes/` folder. |
| `cannot read scene: <reason>` | A scene file can't be read. |
| `scene id "<id>" must match the file name "<name>" (letters, digits, `_` and `-` only)` | The `id` key and the file name differ, or use other characters. |
| `unknown key "<name>"` | A key this format doesn't have. TOML syntax errors are reported with the parser's own message. |

The story's map:

| Message | Meaning |
| --- | --- |
| `a story lesson can't have editable files` | A story lesson has an `editable` list. |
| `a story needs scenes/start.md` | There is no `start` scene. |
| `reveals "<fact>", which facts.toml doesn't define` | A `reveals` names an unknown fact. |
| `needs "<fact>", which facts.toml doesn't define` | A `needs` names an unknown fact. |
| `choice leads to "<scene>", which has no scene` | A `to` names a scene with no file. |
| `two choices lead to "<scene>"; give each choice its own scene` | One scene has two choices with the same `to`. |
| `an ending scene can't have choices` | An `ending` scene also lists `[[choices]]`. |
| `a fatal ending needs decisive and better` | A fatal ending lacks `decisive` (or it is blank), or its `better` is empty. |
| `decisive "<scene>" names no scene` | `decisive` names a scene with no file. |
| `decisive "<scene>" is this ending itself, not the choice that sealed it` | A fatal ending's `decisive` names its own id. |
| `decisive "<scene>" is an ending, not the choice that sealed this one` | `decisive` names another ending scene, good or fatal. |
| `decisive scene "<scene>" isn't on every path to this ending` | There is a way to this ending that avoids the `decisive` scene. |
| `no path reaches this scene` | No route from `start`, with `needs` respected, arrives at the scene: an orphan. |
| `a learner can arrive here with no visible choice` | On some route the scene has no choice whose `needs` are all met. When the cause is hidden choices, it ends ` (needs: <facts>)`, naming the missing facts. |
| `from here no ending can be reached` | A trap: a state a learner can reach but never finish from. Loops are allowed; traps aren't. |
| `needs "<fact>", but no reachable scene reveals it first` | A choice that no learner can ever see, because nothing reveals the fact before that scene. |
| `no good ending can be reached` | Every ending a learner can reach is fatal. |
| `too many fact combinations to check (over <limit>)` | The story has too many (scene, facts known) combinations to certify. Reduce the facts that vary the map: reveal fewer, or merge scenes. |

The final question is validated like any `answer` lesson: its check must pass on `solutions/.../answer.txt` and fail on a wrong or empty answer (sections 5.1, 13).

### 15.9 Writing rules

These are the standard for every adventure. The loader and `validate` can't check them.

- **Brand-neutral.** No real companies or products. The story teaches what a data catalogue does (trusted sources, a glossary, lineage, owners, impact) without naming one.
- **Two to four choices a step.** One choice isn't a decision. More than four isn't readable on a phone.
- **Every wrong turn is plausible to a newcomer.** A fatal choice should be something a careful person new to the job might do for a good reason ("it's the one the CEO looks at every week"). Never make the bad option obviously silly.
- **Fatal endings are consequential but not absurd.** What happens is what would realistically happen, in story terms. No disasters out of proportion.
- **`better` teaches.** It says what to do instead and why, without scolding.
- **Every detour's `cost` says what it cost in time or trust.** "A day of chasing replies, with the board pack a day closer" says more than "slower".
- **6 to 15 steps on the best path.** Shorter is a quiz, longer loses the learner. A story is a few minutes' read, not a chapter.
- **The facts are the lesson.** Each fact is one plain sentence a learner could use later. The final question is answered from the facts the good endings rest on.
- **Hide choices with `needs` to reward looking.** A choice that follows from a fact the learner has found (an owner's name, a pipeline) is hidden until they've found it, so that nothing greyed out gives the answer away.
- Australian English, as everywhere else in a module.

### 15.10 Annotated example

From `modules/governance-adventures/01-adventures/01-the-number-that-doesnt-match/`: a learner is an analyst whose dashboard figure doesn't match Finance's.

The first scene, `scenes/start.md`. It reveals a fact on arrival and offers three choices, one of which is a plausible wrong turn that leads straight to a fatal ending, and one a detour with a `cost`:

````
+++
id = "start"
question = "What do you do first?"
reveals = ["builder"]

[[choices]]
text = "Search the data inventory for revenue"
to = "inventory"

[[choices]]
text = "Ask around the team who knows how the dashboard works"
to = "asked"
cost = "A day of chasing replies, with the board pack a day closer"

[[choices]]
text = "Use the dashboard's figure: it's the one the CEO looks at every week"
to = "dashboard-figure"
+++
It's Tuesday morning. The CEO's dashboard says September revenue was $4.82m. Finance's month-end report says $4.46m. That's an 8% gap, and the board pack locks on Thursday.

Jordan Ellis built the dashboard. He left last month, and none of what he built is described anywhere you've looked so far.
````

A scene with `needs`, `scenes/change-log.md`. The first choice appears only once the learner knows who owns the data (`owner`, revealed in the `glossary` scene); the third is a plausible fatal shortcut:

````
+++
id = "change-log"
question = "You know what changed. What do you do?"
reveals = ["change"]

[[choices]]
text = "Ask Priya to confirm the board figure and the cause"
to = "ask-priya"
needs = ["owner"]

[[choices]]
text = "Look up the data's owner in the business glossary"
to = "glossary"

[[choices]]
text = "Revert the pipeline change yourself, so the dashboard matches Finance tonight"
to = "reverted"
+++
The pipeline change log for orders_to_revenue has one entry in the last two months. Three weeks ago, Jordan changed the refunds step "to speed up the nightly run". Since that change, the refunds step is skipped: nothing that comes back from a customer is subtracted any more. The nightly run rebuilds the whole month, so all of September is now counted that way.

The refunds ledger shows $0.33m of refunds for September. That's most of the $0.36m gap between the two figures.
````

A fatal ending, `scenes/dashboard-figure.md`: no choices; `decisive = "start"`, because the choice at `start` sealed it; `better` explains the better move:

````
+++
id = "dashboard-figure"
ending = "fatal"
decisive = "start"
better = """
Search the data inventory first. The figure a senior person looks at isn't the same as the trusted one; the endorsed source, and its owner, tell you which number the business stands behind."""
+++
The board pack goes out with $4.82m. At the board meeting the CFO's own slide shows $4.46m, and the chair asks which one the board is meant to believe.

Nobody can explain the dashboard's figure, and the question lands on the analyst who put it in the pack.
````

An excerpt of `facts.toml`. Each fact is one plain sentence; `owner` is the one `change-log`'s hidden choice needs:

````
[[facts]]
id = "builder"
text = "Jordan Ellis built the CEO's dashboard and left last month. Nothing he built is described in the data inventory."

[[facts]]
id = "endorsed"
text = "The data inventory marks finance.revenue_monthly as endorsed. Its September figure is $4.46m."

[[facts]]
id = "owner"
text = "Priya Raman in Finance owns the revenue glossary term and finance.revenue_monthly."
````

## 16. Handing a course over

You don't need admin rights to write a course. Build and test it on your own computer, then give it to an admin outside the app: by email, a shared drive or a message.

1. Pack it. Run `trainer pack my-course --out my-course.zip`, or zip the folder yourself. Keep the folder inside the zip, so `example-course/module.toml` and not a bare `module.toml`.
2. Check it first. `trainer pack` runs `trainer validate` on the folder for you; if you zip it yourself, run `trainer validate my-course` first and fix every error.
3. Send the zip to an admin. They add it in the app under Admin, then Courses (upload a zip), or, if the course lives on GitHub, under Admin, then Sources.
4. The admin's upload runs the same checks as `validate` and shows any problems before the course goes in.

If you are an admin or facilitator yourself, skip the hand-over: upload the zip under Admin, then Courses.
