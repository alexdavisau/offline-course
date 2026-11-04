# Changelog

All notable changes to Trainersaurus are recorded here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Regex 0.1.0, chapter 1: a new course, **Regex**, starting with **Matching characters**, 9 lessons: what a pattern is, plain characters, the dot, escaping with a backslash, character classes (a concept lesson, then writing one), ranges such as `[0-9]` and `[A-Z]`, and negated classes such as `[^0-9]`. Its project is a pattern that accepts every valid Larkspur Freight product code (`AB-1234`) and nothing else, with a stretch goal of no `I` or `O`. In this chapter a pattern must match the whole sample. The two concept lessons are `choice` lessons; the seven others are editor lessons on `pattern.txt` with a `python` check and no **Run**, so the course runs on a server with the sandbox and on a phone. `requires = ["local"]` is there for the last chapter's two terminal lessons, still to come. Import it on each server once it is released.
- Regex 0.1.0, chapter 2: **Repetition and anchors**, 10 lessons: `*`, `+` and `?` (a concept lesson, then using them), counts with `{n}` and `{n,m}`, the shortcuts `\d`, `\w` and `\s` (and why `[0-9]` is safer when only 0 to 9 will do), the anchors `^` and `$`, `\b` for whole words, greedy and lazy repeats (a concept lesson, then taking the first quoted value with `".*?"` or `"[^"]*"`), and `(?i)` at the start of a pattern. Its project is a pattern for Larkspur Freight's delivery records, an ISO date, one space and a 4-digit postcode and nothing else (`2026-11-03 2000`), with months and days roughly in range and a stretch goal of only the digits 0 to 9. The first four lessons keep matching the whole sample; from `anchors` on, the pattern is searched for anywhere in the line, as grep does, and `lazy` compares the first match's text. The course grows from 9 to 19 lessons.
- Regex 0.1.0, chapter 3: **Groups**, 8 lessons: `|` for alternatives (and why `^GET|POST` is `^GET` or `POST` anywhere), `( )` to group part of a pattern for a repeat or a `|`, what a capture is (a concept lesson: `re.findall` returns the groups' texts, one string per match with one group and a tuple with several), pulling one field out of a line with one capturing group (the status code of an access-log line, `findall` mode), named groups with `(?P<name>…)` (the user and address of each `Accepted` sshd line, `groups` mode), non-capturing groups with `(?:…)` (file names from `GET` and `POST` requests, so findall stops giving pairs) and backreferences such as `\1` (a word typed twice). Its project is one pattern with the named groups `result`, `user`, `ip` and `port` for every `Failed` and `Accepted` line of Larkspur Freight's sshd log, invalid users included, and no match on any other line, over 30 shown and 20 hidden lines, with a stretch goal of the port as digits. The course grows from 19 to 27 lessons.
- `modules/regex/_lib/regexcheck.py`, the Regex course's one check script. It reads the lesson's `cases.toml` (`mode`, `file`, `[[match]]` and `[[reject]]` samples with optional `why`, `hidden`, `goal` and `want`) and the learner's pattern file: blank lines and `#` lines are skipped, the rest is trimmed, and exactly one pattern must be left (in `sub` mode, one or more `PATTERN -> REPLACEMENT` rules, one only in a file named `rule.txt`). Six modes: `whole` (`re.fullmatch`), `find` (`re.search`), `first` (the first match's text), `findall`, `groups` (named groups compared by name, extra groups allowed, or a list of numbered groups) and `sub` (each rule in order on each line). It reports up to three failing samples per Check, visible ones first, naming the sample and never the pattern (`your pattern matches "AB-12345", which it shouldn't: five digits`), with a `"` inside a sample written `\"`, a findall result's pairs shown as lists like the expected value, and a note when a pattern matches an empty piece of a sample it should reject; Python's own message for a pattern that doesn't compile, with a note when a trimmed trailing space has left a lone `\` at the end; only a real line break ends a line; and stops with an error, which `validate` reports, on a mistake in `cases.toml`. Standard library only; it runs in the sandbox's CPython 3.15 and in Python 3.11 or later. `test_regexcheck.py` (69 tests) runs from `tests/regexcheck_helper.rs`.
- `tests/regex_variants.rs` grades each Regex editor lesson's mistake variants (`tests/fixtures_regex_variants/<lesson>.toml`: the pattern, the verdict and a message substring; 70 for chapter 1, 128 for chapter 2 and 173 for chapter 3, each table-row mistake of the plan among them, plus at least one other correct pattern per lesson, both `".*?"` and `"[^"]*"` for `lazy`; in the projects, patterns that pass the required goals but fail the stretch goal: an I or O let through, or `\d` where only 0 to 9 will do; for `findall` and `groups` lessons the message pins the list findall gave or the named group's text) in the sandbox and natively, and checks that every sample the lesson doesn't hide is shown in its text. The tests now count Regex chapters 1 to 3 in migration_2c `AFTER_2C`, sandbox_parity (127 lessons, 85 with a `python` check; 648 variants and 1143 inputs with `PARITY_FULL=1`) and server_role (137 editor lessons) and the tester's catalogue test (13 courses); server_role's "every bundled code lesson has a Run" leaves out the Regex course.
- Where Regex chapters 1 to 3 depart from their course plan (`Shell_ch3-8_Regex_ch1-4`), and why (8 to 14 are chapter 2's, 15 onwards chapter 3's):
  1. `what-is-a-pattern`'s option (b) reads "`Bay` (capital B)": `validate` refuses two options in one question that differ only in case (AUTHORING section 5.8), so `bay` and `Bay` can't both be options as written.
  2. The lesson that says the shell's file-name patterns are a different language (`what-is-a-pattern`) also names the Shell course's **Pipes and filters** and **Text power tools** as what the last chapter builds on: AUTHORING section 11 asks for that in a module's first lesson, as well as in its summary.
  3. `literals`' trap note (a space at the end of a line needs `[ ]`) is taught in `character-classes`, where `[ ]` belongs; `literals` says the ends of the line are trimmed and points ahead to **Writing a class** for a space there.
  4. Hidden samples added beyond the plan's, so the typical mistakes fail: `dot` matches `R 7` and rejects `r17`; `character-classes` rejects `ST-,` and `ST- ` (a comma or a space put inside the class); `ranges` matches `B00` and `B99` and rejects `B0O`; `ranges` also rejects `C07`, so `[A-Z][0-9][0-9]` fails; `negated-classes` matches `12 5`, `07-3` and `98.6` and rejects `1.25`, `1295`, `1O.5` and `12.x`, so a list of separators, `[0-8]` or a dot where a digit belongs fails; the project's stretch goal also rejects `AI-1234` and `OA-1234`, so I and O are each caught in both positions; `literals` rejects `Out for delivery today`.
  5. The project's stretch goal is named "no I or O in the letters".
  6. `cases.toml` details the plan leaves open: a `why` may go on a `[[match]]` too; in `first`, `findall` and `groups` a `[[reject]]` means "no match at all"; `sub` has no `[[reject]]` (a line that must stay unchanged is a `[[match]]` whose `want` is the line); a `groups` `want` value of `false` means the group matched nothing; and a `findall` result of pairs where single texts are wanted adds "(findall gives one text per match only when the pattern has one capturing group)".
  7. `dot` says the dot matches any one character "(except a line break)": Python's `.` doesn't match a newline, though every sample is one line.
  8. "Add chapter 2 to `module.toml`" needed no change: `module.toml` lists no chapters (each chapter is a folder with `_chapter.md`), and the version stays 0.1.0.
  9. Hidden samples added beyond the plan's, so the typical mistakes fail: `repetition` matches `ORD0`, `ORD95Z` and `ORD31A` and rejects `ORD2048b`, `OR7`, `ORD20-48` and `ORD2048-` (so `.?`, `[A-Za-z]?`, `[B-Z]?`, `[^a-z]?`, `ORD?` and `[0-9-]+` fail); `counted-repetition` matches `ZZZZ-999999` and `ABC-000000` and rejects `pal-204816`, `PA7-204816`, `PAL 204816`, `PAL204816` (so `-?` fails) and `PAL-20481X`; `shorthand-classes` matches `user_id=42` and `user_id=JAdeyemi` and rejects `user_id=kmori tellery`, `user_id=kmori.` and `user_id=k^mori` (so `[A-z0-9_]+` fails); `anchors` matches `6000` and rejects `200`, `2O00` and `postcode 2000 NSW`; `word-boundaries` matches `login by root` and `(root)` and rejects `root_backup` (so `\broot[^a-z]`, `\broot\W` and a lookahead for letters fail); `ignore-case` matches `error` and `eRRoR 42` and rejects `errored at 03:00` and `Errors found`; the project matches `2026-09-29 4000`, `2026-10-20 3000`, `2025-06-30 7000` and `2026-12-10 2600` (so `[01][0-2]` or `[01][1-9]` for the month, or `[0-3][01]` or `[0-3][1-9]` for the day, fails) and rejects `2026-11-03 2000 `, `2026-11-03  2000` (two spaces) and `2026-11-03T2000` under "nothing before or after", the nearest goal, so ` +`, `\s+` and `.` between the date and the postcode fail (a single `\s` still passes).
  10. `lazy`'s four visible lines include `name="Ben Tasker" depot="SYD"`, a value with a space, so `"\w*"` fails; its hidden lines are an empty value (`name="" depot="BNE"`, so `".+?"` and `"[^"]+"` fail), a line where the quoted value isn't first, a value with digits and punctuation (`name="Unit 4, Botany" depot="SYD"`, so `"[A-Za-z ]*"` and `"[\w ]*"` fail), and a line with no quotes that must give no match.
  11. The project's stretch goal is named "only the digits 0 to 9". The plan's one sample, the whole record in Arabic-Indic digits, is already rejected by the rough-range classes `[01]` and `[0-3]` even in a pattern full of `\d`, so four hidden rejects put Arabic-Indic digits in only the year, only the month's last digit, only the day's last digit or only the postcode, and the goal also has the match `2026-11-03 2000`, so a pattern that rejects everything can't pass it.
  12. `anchors`, `shorthand-classes` and the project's required goals accept `\d` and `\w` as well as `[0-9]` and `[A-Za-z0-9_]`: rejecting other scripts' digits is the project's stretch goal, so it isn't required earlier.
  13. `what-is-repetition` says "later in the course a group of several characters can be repeated too" rather than naming **Groups**, a chapter not yet written. `repetition`'s trap (a pattern can't start with `#`) is said in its Try it, and `shorthand-classes` and `ignore-case` point forward to **Regex in real tools** for grep and sed.
  14. `regexcheck.py`'s note on an empty match now follows the sample's `why` (`…which it shouldn't: there's text before the postcode (it matches an empty piece of the text: …)`), so the reason stays next to the sample; and the note about trimmed blanks after a lone `\` is added only when the line really had a space or tab after it, and now reads "blanks at the end of the line are trimmed: write a space as [ ] or a tab as \t" (chapter 3 widens it to the start and end of the line, item 22).
  15. `alternation`'s Concept keeps the plan's `^GET|POST` as the trap but shows the fix as `^cat|^dog`, since a Concept snippet never uses the Try it's names. Its solution is `^GET\b|^DELETE\b`, because groups come in the next lesson. The plan's grouped answer with a space after the method can't be typed as such: the end of the line is trimmed, so `^(GET|DELETE) ` loses its space and passes `GETTER /`. The Check names `^(GET|DELETE)\b` and `^GET |^DELETE[ ]` as passing, the Hint says to write a space at the end as `[ ]`, and the check now says so too (item 22).
  16. Hidden samples added beyond the plan's, so the typical mistakes fail. `alternation` matches `GET /parcels?status=POST` and `DELETE /`, and rejects `xDELETE /`, `DELETED /parcels/7` and `POST /parcels/DELETE /7`, so an anchor on one side only (`^GET|DELETE`, `^GET\b|DELETE\b`), `\b` around each word without `^`, and no boundary after `DELETE` all fail. `groups` matches `00:00` and `23:59:59`, and rejects `09:3045`, `09:30:15:20`, `09:3O`, `at 09:30` and `09:30 `, so `(:?[0-9]{2})?` (the colon optional on its own), `(:[0-9]{2})*` or `+`, dots for digits, a missing `^` and `\s*$` all fail. `named-groups` matches logins for `lferraro` from `198.51.100.200` (so `\d{1,2}` for the last part fails) for `svc_backup` (so `[a-z]+` fails) and for `deploy2` (so `[a-z_]+` fails), and rejects a `Postponed publickey` line and a failed attempt for an invalid user. `non-capturing` matches `Pallet-Labels.PDF` (capitals) and `archive.tar.gz` (two dots), and rejects `HEAD` and `PUT` requests, `GET /files/ 404` (no name, so `\S*` and a lazy `(.*?) ` fail) and `GET /admin/config.php 200` (so a pattern without `/files/` fails). `backreferences` matches `Signed for by by Kenji`, `Sent to Sydney Sydney depot` (so `[a-z]+` fails) `Leave it at the depot depot` (so `\1\s` and `\1\W` fail) and `Kenji Kenji signed for the parcel` (so `\s(\w+) \1\b`, `[ ](\w+) \1\b` and a look-behind for a space fail), and rejects `Bathe the dog before pickup` (so `(\w+) \1\b` without a leading `\b` fails), `Drop a box at a bay` and `Out for delivery`.
  17. `capture-groups` uses Common Log Format lines with the course's ISO timestamp. Each line has one status, so each expected list holds one item. Its hidden lines are a `304` whose size is `-` and whose path holds `500` (so `(\d{3}) \d+` fails), a line in the combined format with two more quoted fields after the size (so a greedy `" (.*) ` and `" (\S+)` fail), a path holding `301`, and an `HTTP/2.0` request from `203.0.113.250` (so `(\d{3}) (?:\d+|-)`, `(\d{3}) [\d-]` and a lookahead for the size, which ignore the closing quote, catch the address's `250`, and `HTTP/1\.1" (\d{3})` misses the line; the Check names `HTTP/[0-9.]+" (\d{3})` instead). The first visible line's path holds `204`, so `(\d{3})`, `(\d{3}) ` and `\b(\d{3})\b` fail on it.
  18. `named-groups` counts failed attempts among the lines that aren't successful logins, so the result word, `Accepted`, must be in the pattern. `backreferences` asks for one space between the words, and `\s+` passes too. Its Try it is Lucia Ferraro's (`lferraro`).
  19. The project's lines are sshd's messages without the syslog prefix, as the plan's samples are. The 30 shown lines are 20 login lines and 10 others. The 20 hidden lines are 13 login lines and 7 others. Methods are `password`, `publickey`, `none` and `keyboard-interactive/pam` (so `\w+` or `(?:password|publickey)` for the method fails). One port has 4 digits (so `\d{5}` fails). One `Accepted publickey` line ends `ssh2: ED25519 SHA256:p2Xk9vLq` (so `ssh2$` fails). The invalid users include one really named `user`, one with digits (`test123`, so `[a-z_]+` fails) and one named `svc_backup`. The other lines include `Postponed` lines, `error: maximum authentication attempts exceeded for root from …` and `Accepted key ED25519 … found at …`, so a pattern that doesn't tie `Failed` or `Accepted` to a method and `for` at the start fails "other lines ignored". Each login line is a sample in every goal: under "every login line matches" with an empty `want` (only the match counts), and under each field's goal with that one name. The stretch goal is named "port captured as digits".
  20. Some wrong-looking patterns pass because no real sample can tell them apart, and are left to pass: an unescaped `.` in the address (`\d+.\d+.\d+.\d+`); `\d{3}` for the address's first part (every documentation range starts with three digits); a greedy `.*` before ` from ` or ` port` (a login line has one of each); `\S+` for the port; `[ ](\d{3})[ ]` and `\s(\d{3})\s` for the status (findall's matches don't overlap, so the size after the status has lost its leading space); and `(?i)` in `backreferences`.
  21. Two Examples (`alternation`, `non-capturing`) show their patterns in a code block, not in a table: a `|` inside a table cell splits the cell, even in backticks.
  22. `regexcheck.py`, for findall and groups on real samples. Pairs where single texts are wanted now get "(your pattern has 2 capturing groups, so findall gives pairs: keep one capturing group and make the others non-capturing with (?:…))", or "groups of 3", after the sample's `why`. A missing name reads `your pattern has no group named "user": write it as (?P<user>…)`, without a `why`. A message word for word the same as an earlier one is printed once, so a missing name isn't repeated three times. Python's "unknown extension ?<u" for another tool's `(?<name>…)` gets ": Python writes a named group as (?P<name>…)". When the pattern's line had blanks trimmed from either end and the check fails, a last line says `pattern.txt: blanks at the start and end of the line are trimmed: write a space there as [ ] or a tab as \t`. Each change has a unit test (64 to 69).
- Shell 0.4.0: three more chapters, **Permissions and environment** (owner, group and others, `ls -l`, `chmod` with letters and numbers, the umask, SUID, SGID and sticky, `find -perm`, environment variables, quotes, `.` and `PATH`), **Shell scripts** (the shebang, variables, `$(…)`, arguments, quoting, `if`, exit codes, `for`, `set -euo pipefail`, `tar`) and **Text power tools** (`^` and `$`, `tr`, `sed`, awk fields, conditions and totals, and when to use Python), 35 lessons, each chapter ending in a project for Tom's ops kit at Larkspur Freight. The course grows from 56 to 91 lessons, and its summary now ends "find files, set permissions, and write small scripts with grep, awk and sed". The four `chmod` lessons carry `.modes` lists, so validating and previewing them needs a 0.15.0 or later app (older apps install and run the course, and learners' checks work there). Re-import it on each server.
- Shell 0.4.0, chapter 6: **Permissions and environment**, 12 lessons: owner, group and others with read, write and execute; reading `ls -l`; `chmod` with letters and with numbers; the umask; SUID, SGID and the sticky bit; `find -perm -0002`; environment variables and `export`; single and double quotes; loading a settings file with `.`; and `PATH` with `command -v`. Its project puts Tom's ops kit on `PATH` with a settings file and locks its secrets down. The course grows from 56 to 68 lessons. The four lessons that end in a `chmod` (`chmod`, `chmod-octal`, `path`, `kit-on-path`) carry `solutions/06-permissions-and-environment/<lesson>.modes`, and `tests/validate_modes.rs` shows they fail `validate` without them. Their checks test the modes a file ends with, not a change, so a starter made 664 by the installer's umask passes the same answer as one made 644.
- The shell course's check helpers gain `perm_of` (a file's 10-character mode from `ls -ld`), `looks_like_drvfs` (every file shows `-rwxrwxrwx`) and `fail_drvfs`. On Windows, WSL ignores `chmod` on `/mnt/c` unless the drive is mounted with the `metadata` option, and every file then shows `-rwxrwxrwx`; the checks of `chmod`, `chmod-octal`, `find-by-permission`, `path` and the project spot that and point to a Windows block in `chmod`'s Example, which adds an `[automount]` section to `/etc/wsl.conf` with `sudo` (the course's one use of it; an existing `options` line gets the settings inside its quotes, never a second key), then `wsl --shutdown` from PowerShell. Not yet tried on a Windows machine: Alex will run it on the Surface before chapter 6 ships.
- `tests/shell_lessons.rs` gives starter files the mode a download gets (644), runs the starter and solution of each lesson whose check reads modes with 664 starters as well, applies a solution's `.modes` list, and takes a `.modes` list in a mistake variant and a `starter 664` line in its `expect.txt`; it runs the four shells in parallel. `make_variants.py` records the modes each variant's commands leave (umask 022), and takes a lesson prefix to rebuild only some variants. Chapter 6 has 57 variants, including modes not set, wrong modes, the WSL symptom (every file 777), starters that begin as 755 (WSL with `metadata,umask=022`), `setup.sh` not run, a relative `PATH` entry and a missing `export`.
- Where shell chapter 6 departs from its course plan (`Shell_ch3-8_Regex_ch1-4`), and why:
  1. `chmod-octal` sets `kit/roster.csv` to 640 instead of `kit/README.txt` to 644: a download's starter is usually 644 already, so that file would pass untouched. 640 is one of the modes the lesson's teaching point names.
  2. The project's stretch goal is "README read-only for everyone" (`-r--r--r--`, 444) instead of `-rw-r--r--`, for the same reason.
  3. The WSL fix sets `options = "metadata,umask=022"`, not `metadata` alone. With `metadata` alone, a file WSL has no permissions stored for (every starter, which the app writes from Windows) still shows `-rwxrwxrwx` until `chmod` sets it, since DrvFs's default mask is 000; `umask=022` makes those show `-rwxr-xr-x` instead, so no file is writable by everyone and `.exe` files still run. Starters then begin with execute set for everyone, so every task that ends in an executable asks for "only you": `chmod`'s `report.sh`, `path`'s `bin/depot-status` and the project's `hello` must be executable for their owner and not for the group or others (`go-x` is a no-op on macOS and Linux), and `report.sh` and `hello` must not be writable by the group or others either, so a 664 starter plus `u+x` doesn't pass. The project's first goal is renamed "only you can run hello". To be confirmed on the Surface.
  4. Both `setup.sh` files (`find-by-permission`, the project) also take others' write away from every other file, so the task is the same on a computer whose umask leaves files world-writable.
  5. `find-by-permission` tells "`setup.sh` not run" (none of the three files is world-writable) from "`-perm 0002` without the minus" (they are, but the list is empty), rather than one message for an empty list.
  6. The `env-file` and project checks run the learner's `env.sh` in a shell started with `env -i` and their own child program, never the learner's `show-depot.sh` or terminal, so nothing typed in the terminal counts. An unexported `PATH=...` line in `env.sh` passes: `PATH` is already exported, and assigning to it keeps it so.
- Shell 0.4.0, chapter 7: **Shell scripts**, 12 lessons: what a script is (the shebang and comments), a first script, variables, `$(…)` with `<`, arguments (`$1`, `$2`, `$#`), quoting variables, `if` with `[ ]`, exit codes with `&&`, `||`, `exit` and `>&2`, `for` loops, strict mode (`set -euo pipefail`) and `tar`. Its project writes Tom's `backup.sh`, which archives a folder under a dated name, logs it and refuses a missing folder. The course grows from 68 to 80 lessons. Eight lessons are editor lessons: the learner writes the script in the editor and **Run** runs it with `bash` through `sh -c` (`[run] cmd = ["sh", "-c", "exec bash \"$WORK_DIR/<script>.sh\""]`, with fixed arguments where the script takes them). On Windows, Run is meant to reach WSL through `sh` as `command` checks do; that has not been tried on a Windows machine yet, and needs a Surface check before chapter 7 ships (gap S4).
- The shell course's check helpers gain `run_copy` (copies the working copy to a temporary folder, applies the lesson's swaps from `$RUN_SWAP`, puts a `date` that prints `$RUN_DATE` first on `PATH` when it is set, runs the script with `bash` and leaves its output, errors, exit code and the copy's file list from before the run in files; if the copy can't be made it fails the check with "couldn't copy the work folder", and it first removes `runcopy.*` folders a day old or more, which a check killed by its timeout leaves behind), `run_again` (a second run in the same copy), `run_cleanup`, `tar_names` (an archive's files, without `./`, folder entries and macOS `._` files), `is_gzip`, `squeezed` (a script's output with runs of spaces made single, for BSD `wc`'s padding) and `script_ready` (the script is there, not blank and has no Windows line endings). Every script check runs the learner's script only in such a copy, so it never changes the working copy, and swaps in a second data set or argument there, so a typed-in output fails. Chapter 7 has 82 mistake variants; `make_variants.py` takes multi-line commands (its variants save scripts with a here-document).
- Where shell chapter 7 departs from its course plan (`Shell_ch3-8_Regex_ch1-4`), and why:
  1. `what-is-a-script` prints a 6-line script (shebang, comment, four `echo` lines, one switched off), not 5 lines: with three `echo` lines and one switched off the script prints 2, not the plan's answer of 3.
  2. `command-substitution`'s Concept counts `members.txt`, not `orders.txt`: a Concept snippet never uses the Try it's names.
  3. Two small pieces of syntax get a home, because the project needs them and no earlier lesson taught them: `!` (`[ ! -d "$1" ]`) in `if-and-test`, and `>&2` (a message on standard error) in `exit-codes`.
  4. `if-and-test`'s check also runs the script on a file it adds to the copy, and on `manifest.txt` after removing it from the copy, so a test that compares names instead of testing the file fails; its Run runs the script three times (a file that's there, one that isn't, one with a space). `script-arguments` runs `bash greet.sh Tom Sydney` and the project `bash backup.sh orders`.
  5. `for-loops` accepts each line with or without `logs/` in front and compares the lines in any order, and `logs/` holds a `README.txt`, so `logs/*` is told from `logs/*.log`.
  6. `strict-mode`'s `nightly.sh` counts with `cat "$input" | wc -l`, so `set -e` alone doesn't stop it and the check needs `-o pipefail` as well, the point of the lesson; `set -e` alone has its own message.
  7. `tar` tells a compressed archive by gzip's first two bytes, since macOS's `tar -tzf` also lists an uncompressed one.
  8. In the project, the date stand-in answers `+%F` as well as `+%Y-%m-%d`; the first goal also needs the archive's path printed (step 4 of the brief, otherwise unchecked) and runs a second time with another date, 2032-07-09, so a date written into the script fails; "missing folder refused" also runs the script with no folder, and compares the copy's files before and after the run; "archive holds the folder's files" compares file names, whatever folder path `tar` stored; the stretch goal accepts `-e`, `-u` and `-o pipefail` spread over several `set` lines; and each goal first removes earlier archives and the log from its copy, so pressing Run beforehand changes nothing. "log line added" also runs `bash backup.sh "Q3 orders"` and expects its own line, so a folder name typed into the log line fails. A date typed into the script, or `date` called by a full path or with another format, gets its own message.
  9. `strict-mode` says older versions of `sh`, such as Ubuntu 24.04's dash, have no `pipefail`, not that Ubuntu's `sh` can't do it: POSIX.1-2024 added `pipefail`, and Ubuntu 26.04's dash has it. The course still runs scripts with `bash`, as the plan says.
  10. After review, the Examples of `tar` and of chapter 6's `env-file` end "Your prompt and paths will look different."
- Shell 0.4.0, chapter 8: **Text power tools**, 11 lessons: `^` and `$` in grep, `tr` (with `tr -d '\r'` for Windows line endings), what `sed 's/old/new/'` does, `sed` with another separator, `sed` replacing a whole setting with `^` and `.*`, what awk's fields are, `$(NF-3)`, awk conditions with `NR > 1`, counts and totals per group in an awk array, and when to stop and use Python. Its project adds `report.sh` to Tom's ops kit, beside chapter 7's `backup.sh`: a summary of Kenji's monthly shipments CSV (count, totals per category with the spellings cleaned, the heaviest shipment, how many cost over $500, and a stretch goal of averages in dollars). The course grows from 80 to 91 lessons. The project is the chapter's one editor lesson; the rest are terminal and concept lessons, and `grep-anchors` carries `needs_setup = "get-set-up"`.
- The project's check runs `report.sh` twice in a `run_copy` copy: on `shipments.csv`, and on a second month's file, `shipments-b.csv`, kept in the lesson folder (not a starter, so the learner never sees it) and copied into the copy by `$RUN_SWAP`. The second file differs in its row count (47, not 60), its categories (`oversize` in place of `hazardous`) and their spellings (`Cold Chain`, `Cold-Chain`, `OVERSIZE`), its heaviest shipment and its count over $500, so typed-in lines, a script that ignores its argument and one that names this month's categories each fail with their own message. `make_fixtures.py` gains `hidden()` for such a file. No new check helpers.
- Gap S5: the `tr` lesson's `users-export.txt` has Windows line endings on purpose, so `.gitattributes` marks it `-text` (and the `cr-left` mistake variant's `users.txt`); without that, `* text=auto eol=lf` strips them on checkout. A new test in `tests/shell_fixtures.rs` reads the file from disk, packs the shell module with `trainer pack`'s code and reads the package back, and builds and installs a download as the local app does, and checks that every copy keeps its CRLF bytes; it checks the project's hidden `shipments-b.csv` the same way.
- Chapter 8 has 67 mistake variants (`make_variants.py 08-`), each table-row mistake of the plan among them, plus passing variants (another correct command, BSD-style padding, Run pressed first). All pass under `sh`, `dash`, `bash` and `bash --posix`, and, run by hand, with mawk and with BusyBox's `awk`, `sed`, `tr`, `grep`, `sort`, `cut`, `wc`, `head`, `tail` and `uniq` in place of the GNU tools. The tests now allow chapter 8 in event_e2e `case_fixtures_untouched` and migration_2c `AFTER_2C`, and server_role counts 115 editor lessons (114 plus the project).
- Where shell chapter 8 departs from its course plan (`Shell_ch3-8_Regex_ch1-4`), and why:
  1. `what-is-sed`'s Example turns `x y z` into `x_y_z`, not `x.y.z`: in a sed pattern `.` matches any character, which `sed-whole-line` teaches, so `s/./_/g` would replace every character.
  2. `sed-whole-line`'s Concept replaces `Colour` and `Size` settings, not `PermitRootLogin`: a Concept snippet never uses the Try it's names. It teaches `.` and `*` separately, then `.*`.
  3. `grep-anchors`' Example shows `^` and `$` one at a time on a menu, not the two-step filter, which would be the answer with other names. The setting with a `#` in its value is `SetEnv SUPPORT_TICKET=OPS#4471`.
  4. `tr`'s Concept also shows `tr ' ' '_'`, because the project turns spaces into hyphens.
  5. `sed-substitute`'s `links.txt` has a line with two addresses, so `g` (from `what-is-sed`) is needed as well as the separator. It and `sed-whole-line` also fail with their own message when the original file changed (`sed … links.txt > links.txt` empties it). `sshd_config.hardened` goes at the top of the work folder; one saved in `config/` gets its own message.
  6. `awk-filter`'s Concept teaches the comparison operators and `&&`, which the project needs. Without `NR > 1` the header row is printed (awk compares the word `celsius` with 5 as text), so that mistake shows. It doesn't use CRLF; the Concept says in one sentence to clean a Windows file with `tr -d '\r'` first.
  7. `awk-sums` accepts each line as `address count` or `count address`, so `cut`, `sort` and `uniq -c` also pass: the result is right either way.
  8. Project: the totals are of `cost_cents`, and `shipments.csv` produces the plan's example output exactly (60 shipments, `cold-chain 1234500`, `general 845210`, `hazardous 120400`, `Heaviest: S-0042 (812 kg)`, `Over $500: 9`). Both files hold two shipments of exactly 50000 cents, so `>=` and a header row that isn't skipped (awk compares `cost_cents` with 50000 as text, and the word is greater) give different wrong counts, each with its own message; and both hold weights under 100 kg, so a text sort names the wrong heaviest shipment. A header printed as a category (`category`) gets the message to skip it with `NR > 1`. The Example counts the different cakes in a bakery's CSV, not the biggest order, which would be the Heaviest step with other names. The Try it says to print nothing else: every line that doesn't start `Shipments:`, `Heaviest:`, `Over` or `AVG` counts as a category line. The stretch goal's `AVG` lines may come in any order, and the Try it says in one sentence that awk's `printf "%.2f"` prints two decimal places, since no lesson teaches `printf`. `$500` in double quotes gets its own message both ways: with `set -u` bash stops at `$5`, and without it the line reads `Over 00:`.
  9. Terminal lessons still can't tell a typed-in file from a command's output (they see only the working copy); their fixtures make the likely wrong commands fail instead.

## [0.15.0] - 2026-11-04

Phase 16, first part: Shell 0.3.0 (chapters 3 to 5) and file modes in solutions.

### Added

- Shell 0.3.0: three new chapters, **Reading and redirecting** (`head`, `tail`, `wc`, standard output and standard error, `>>`, `2>`, `2>&1`, SHA-256 fingerprints, `diff`), **Pipes and filters** (`|`, `grep`, `grep -i`, `grep -v`, `cut`, `sort`, `sort -u`, `uniq -c`) and **Finding things** (`find` by name, type and age, `grep -r`, `xargs`, `find -print0` with `xargs -0`), 30 lessons, each chapter ending in a project for Larkspur Freight's IT lead. The course grows from 26 to 56 lessons. Re-import it on each server.
- The shell course's check helpers gain `first_number`, `count_pairs`, `path_set` and `sha256_of`. Its logs and lists come from a seeded generator, `modules/shell/_lib/make_fixtures.py`, which also writes the literals each check compares with; `tests/shell_fixtures.rs` fails if a fixture or a literal drifts from it, and `tests/shell_lessons.rs` runs every shell check's starter, solution and recorded mistakes (`tests/fixtures_shell_variants/`) under `sh`, `dash`, `bash` and `bash --posix`, whichever are installed (`sh` always). A further test dates every file of the `find -mtime` lessons' starters back to 2024 and expects the right commands to pass, because a copy can keep the module's own file dates.
- Where Shell 0.3.0 departs from its course plan (`Shell_ch3-8_Regex_ch1-4`), and why:
  1. The access log's status code is field 8, not field 9 (`uniq-count`, `top-five-ips`): the plan's one-field ISO timestamps leave it there.
  2. In `print0`, plain `xargs rm` deletes nothing at all, not just the space-free file: every path starts with `Project Notes`, which has a space. The check and the lesson say so.
  3. The 30-line access log is shared by `head`, `wc`, `grep-invert`, `cut` and `uniq-count`; each lesson folder holds its own generated copy.
  4. `find-by-name` adds a `budget.csv` loose in the work folder with a namesake under `share`, so an unquoted `*.csv` finds only `share/budget.csv` (in zsh and bash alike) and gets its own message.
  5. `grep-recursive` has 3 tagged files, and `share/readme.txt` says "incident" without the `#`, to catch `grep -rl incident`.
  6. The generator writes Finding things' folder trees too, not only logs and lists, so solutions and `.removed` lists can't drift from them.
  7. After review: in `fingerprint-a-file` one download is damaged, so its hash differs from the published one, and the learner names it in `damaged.txt`. Copying `published.txt` no longer passes, and "compare by eye" finds something.
  8. After review: both `setup.sh` files for `find -mtime` also `touch` the recent scans, so the lessons work on macOS and Windows copies and on working copies over 30 days old.
- File modes in solutions, for `chmod` tasks: `solutions/<chapter>/<lesson>.modes`, beside the lesson's solution folder, one `<octal mode> <path>` per line (`750 kit/backup.sh`), `#` comments and blank lines allowed. `validate` and preview set the modes on their scratch copy after the overlay and `.removed`; a learner's working copy is never touched. The tester only reads the list and reports such a lesson as not played (`needs a file mode set`). Only a terminal lesson may have a list; `validate` refuses one for any other work area and for `answers` and `choice` lessons. A task that only changes modes needs no solution folder. `validate` and install report bad lines at their line (a mode that isn't three octal digits or sets setuid, setgid or sticky; a path that leaves the working copy, isn't in the finished work, is in `.removed` or is listed twice; a folder that would lock its owner out) and a `.modes` file inside a solution folder; `validate` also reports a list with no matching lesson folder. Show answer ends with a **File modes** entry (`kit/backup.sh: 750 (rwxr-x---)`). On Windows setting modes does nothing, and `validate` notes each lesson it couldn't set them for.
- The list is a plain file, not a dotfile, so apps and servers before 0.15.0 carry it in downloads and packages and ignore it (a dotfile in the solution folder would make their install refuse the module). On them, preview and `validate` of a lesson that needs its modes fail; learners' checks are unaffected.
- On 0.12.0 to 0.14.0, Show answer for a modes-only lesson is empty, and `trainer pack` refuses a module with one (pack runs `validate`), so packages carrying modes lists are built with 0.15.0 or later. AUTHORING section 9.

### Changed

- The Shell course has no `complete_when`, so a Shell certificate already earned is hidden until its holder passes the new lessons; it shows again once they are done.

## [0.14.0] - 2026-11-03

Phase 15: the app name and each person's theme (server role).

### Added

- An admin-managed app name, set at the top of Manage's Theme page (1 to 40 characters, plain text) and sent as `PUT /api/site`. It is the header brand, the browser title, the sign-in page's header and the certificate issuer, whichever theme is in use. The first start of 0.14.0 stores the name the header showed until now, so nothing changes visibly on upgrade.
- Theme approval and availability: each theme has an **Approved** switch and an **Available to** rule (everyone, only, or everyone except people and groups), the course visibility editor reused, sent as `PUT /api/themes/{name}/access`. Admin only. Built-ins start approved for everyone; new, duplicated and imported themes start unapproved; editing keeps approval. On upgrade the theme that is the default is recorded as approved for everyone, so making another theme the default later takes it from nobody; other existing user themes have no rule yet, so are unapproved: before 0.14.0 only the active theme ever showed, so nobody loses anything. A stored rule this version can't read admits no learner, and the configurator warns about it and leaves it out of a save until the admin chooses a rule.
- The site default (**Make default**, the old "Use this theme") is always approved and available to everyone, and can't be unapproved or restricted while it is the default (409).
- A theme picker in the account page's Preferences, with a small swatch for each theme, for someone who may use two or more; with one there is no picker. The choice is a new `theme` preference, synced like the others (apps before 0.10.0 never see it).
- `/api/theme` answers the signed-in person's theme as the server works it out from their choice and what they may use, with `default`, `eligible`, `chosen` and `chosen_unavailable`; `/theme.css` follows it. Not signed in, it is the default.

### Changed

- A save of a theme the person may not use is refused (403), and a sync push drops one, keeping the stored choice. A saved choice that stops being available shows the default with a note on the picker, and is kept for if access returns.
- Admins and facilitators may use every approved theme; unapproved themes are previewable by admins only. `/api/themes` lists only the themes someone may use (admins: all, with each one's `access`), and another theme's details, logo and fonts answer 404.
- The game layer follows the person's own theme (and still their own switch).
- A standing group named by a theme's rule can't be removed until the rule stops naming it, as with courses.
- The local app is unchanged: one active theme, and the name worked out from it.

## [0.13.0] - 2026-11-03

Phase 14: completion certificates.

### Added

- A learner who completes a course gets a certificate: "<name> has completed <course>", or "has solved" for a case, with the date it was first complete (in their own time zone), the lessons passed, the deployment's name as issuer and their chosen avatar. It is a page at `#/certificate/<course>`, laid out for A4 landscape; **Download PDF** opens the browser's print window, whose "Save as PDF" makes the file. Printing hides the app around it, and the sheet stays cream in dark mode.
- A course page says "You've completed this course" (or "solved") with a **Certificate** link once it is earned, and My progress has a **Certificate** link on each such course. Certificates show with the game layer off too: they are a record, not score.
- `module.toml` takes an optional `[certificate]` table: `phrase` (1 to 30 characters; the default is "solved" for a `case` and "completed" otherwise) and `complete_when` (lesson keys that complete the course; without it, every lesson). `trainer validate` reports a bad phrase, an empty list, a repeated key and a key that names no lesson.
- `GET /api/certificate/{id}` answers the certificate when it is earned, else `{complete: false, title, done, total, remaining}`; a hidden course answers 404 like any unknown one. `/api/progress` modules add `complete` and `certificate`, the course page adds `certificate`, and `/api/theme` adds `app_name`, the one place the header and the issuer get the deployment's name.

### Changed

- Case 0 and Case 1 (0.1.2) are complete when their final lesson, "Five decisions", is passed, by the SQL route or the route without SQL. Re-import both on each server. They use the new `[certificate]` table, which local apps before 0.13.0 reject, so import them on a server only once its learners' apps are 0.13.0 or later.
- Detective Terry unlocks on the same rule as a certificate, so a case solved by one route counts.
- A certificate stays once earned, even if a later revision reopens one of the course's lessons. A pass made before a lesson was revised never combines with passes made after it to earn one.
- The certificate's date comes from `completed_at` (unix seconds, also in `GET /api/certificate/{id}`) in the browser's local time, so that date's daylight saving applies; `completed_on` stays for older pages. Its lesson count is the lessons passed by then, so a reprint says the same.

## [0.12.0] - 2026-11-02

Phase 13: Terry avatars.

### Added

- Terry the Trainasaurus rex is every learner's avatar, and four variants unlock with progress: Teacher Terry at level 3, Scientist Terry at level 5, Terrydactyl at level 8, and Detective Terry for finishing every lesson of any one course. Unlocks count only the courses the learner can see.
- An avatar picker in the preferences card (Account on the server, Profiles in the local app). Locked avatars are greyed out and say how to unlock them. A locked or unknown choice is refused with a plain message; a chosen avatar stays even if it later reads as locked.
- The avatar shows in the header's account or profile link and beside the level ring on My progress, with an Avatars strip listing every one. A pass that unlocks one says "New avatar: …" with a Use it button.
- With the game layer off the avatar still shows (it's identity), but locked avatars, unlock rules, the strip and the unlock line are hidden.
- The `avatar` preference syncs like the others. Apps from 0.10.0 keep it; older apps are never sent it. `/api/progress` adds `avatar` and `avatars`, and a check reply adds `new_avatars` on the pass that unlocks one.
- The art ships as `web/avatars/<id>.svg`, kept byte for byte with `docs/brand/avatars/` by a test.

## [0.11.1] - 2026-11-02

Phase 12: Mac app fixes.

### Fixed

- The macOS app opens again. Its main executable was a shell script, whose code signature lives in extended attributes that copying can drop; macOS then refused every launch ("Launch failed", error 162). It is now a small program (`offline-course`) that starts `trainer local --open` in the background.
- When the app can't start within a few seconds, an alert gives the reason from the log (it was silent before).
- A busy port is explained: "an older copy of Offline Course is running there" for a copy from before 0.10.0, otherwise "another program is using this port".

### Added

- macOS packaging checks the signature strictly and that both programs are Mach-O, and CI starts the app with `open` and waits for it to answer.

## [0.11.0] - 2026-11-02

Phase 11: the multiple-choice check.

### Added

- A `choice` check type for multiple-choice questions. Pick one (round buttons) or pick several ("Choose N" tick boxes, capped at N). A question passes only when the picks are exactly the correct set. A wrong answer never says which picks were wrong, and the answer key never reaches the page. Each option's "why" shows after the question is passed, and Show answer lists the letters.
- Choice checks work in events (hints are withheld and only a count is shown) and in Insights (new failure reasons).
- The course tester plays choice lessons clean and messy.
- AUTHORING section 5.8 describes the choice check; the python and tool sections are renumbered to 5.9 and 5.10.

### Changed

- Security basics, part 2 0.2.0: chapter 10's practice questions (4 lessons, 23 questions) use the choice check instead of typed letters. Their progress restarts (revision 2).
- Get the app offers the newest installers no newer than the server (and no older than the oldest supported app, 0.10.0), so a server update without new installers still offers the last release's. `/api/downloads` adds `app_version`, and the page says when the server runs a newer version than the app offered.

## [0.10.1] - 2026-11-01

Windows fixes found by the first full Windows CI run.

### Fixed

- Neovim config lessons on Windows found no plugin, `pack/` package or `require` target when the working copy sat under a short (8.3) folder name such as `C:\Users\RUNNER~1\…`: Neovim reads the `~` as a wildcard when it lists its runtime path. The sandbox folders, `WORK_DIR` and the check's current folder now use the long name. This also let `trainer validate` and `trainer pack` refuse the Neovim config course on such machines.
- The Neovim config course's "Packages that load at start" check (0.2.1) now recognises plugin files Windows names with `\`.
- Course vetting and bundle problems name files by their place in the course with `/` on every OS (`greet@1.0.0/01-basics/…`), not with `\` on Windows.

### Changed

- The Windows `.msi` build no longer puts WiX's `.wixpdb` debug file in the release files or `SHA256SUMS`.
- CI: the Windows job gets 100 minutes and no longer runs the server build's clippy and tests (the server ships only as a Linux image).

## [0.10.0] - 2026-10-30

Phase 10: the local app on Windows, macOS and Linux.

**Release notes:**

- Deploy the 0.10.0 server before or with the apps. A 0.10.0 app syncing with an older server gets a 422 when it pushes preferences, and once the OS you practise on (or "I'm practising on another computer") is set, every push is refused, so none of that app's preferences (game layer, editor size, reduced motion included) reach the older server.
- A 0.7.1 app can't install the 0.2.0 Python, Vim, Neovim config and Shell courses (they use the new `tool` check, `needs_setup` and `env`): it keeps 0.1.0 and reports a staging error until the app is upgraded.

### Added

- The local app runs on Windows, macOS and Linux, with packages for each: `.tar.gz`, `.deb` and `.rpm` (x86_64 and aarch64), a universal `.dmg`, and `.msi` and `.zip` for Windows.
- A built-in Python sandbox in the local app marks Python checks, so no Python install is needed to be marked.
- "Get set up" chapters for the Python, Vim, Neovim config and Shell courses, with steps for your operating system and a setup check that either runs on your computer or reads output you paste. Later lessons that need the setup point back to it.
- Two preferences, the OS you practise on and "I'm practising on another computer", saved on your account and synced between the app and the server.
- The Shell course on Windows, through WSL.
- The server's **Get the app** page, with the downloads for each computer, the address to paste into **Sync** and the steps for a headless machine.
- On a machine reached over SSH, `trainer local` prints the `ssh -L` line to open the app from your own computer.
- `trainer` with no arguments runs `trainer local --open`, so double-clicking the program opens the app.
- Opening the app while it is already running opens the browser on the running one instead of failing to bind the port.
- **Quit app** in the local app's header stops it (`POST /api/local/quit`).

### Changed

- Vim and Neovim config lesson checks no longer need a shell.
- `--modules` is optional: the app finds its lessons beside itself when it isn't given.

## [0.7.1] - 2026-10-28

### Fixed

- Two tests assumed macOS and failed on Linux: the check-environment test now looks at exported variables (dash sets `PS1` itself), and the tmpfs test uses a folder on disk instead of `/tmp`.

## [0.7.0] - 2026-10-27

First tagged version. Everything up to Phase 7 (the course tester); earlier phases were never tagged. From here each finished phase bumps the minor version and fixes bump the patch.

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
- Insights for admins and facilitators (Plan 2g):
  - four screens under **Manage → Insights**: Courses, Course funnel, Lesson detail and People;
  - CSV export of each table, logged in the course log;
  - lesson opens, recorded when a learner's lesson is served;
  - the lesson revision, recorded on each attempt;
  - a notice on the invite and account pages that admins and facilitators can see course progress.
- Adventures: choose-your-own-adventure lessons (Phase 6):
  - a story lesson (`work_area = "story"`) in a module of `kind = "adventure"`, made of scenes, with hidden choices that appear once a fact is found;
  - fatal endings that offer "go back to the step that sealed it", and a final question that stays locked until a good ending;
  - a path review that compares the learner's route with the computed best path;
  - `trainer validate` checks the story map;
  - Insights for adventures: endings reached, common wrong turns, and abandoned (idle for 14 days). Fatal endings never make anyone Stuck;
  - the first adventure, `governance-adventures` 0.1.0, "The number that doesn't match".
- A course tester, `tools/tester/` (Phase 7): one command builds and starts a scratch server, imports every course and plays it in Chrome as a learner, cleanly and with seeded mistakes, plus a monkey pass in full runs. It reports crashes, server errors, hangs, wrong verdicts and sideways scroll with a screenshot and trace, keeps per-step clicks and timings in a local history, and flags slowdowns against the last five full runs on the same machine. It never targets the live server. See [tools/tester/README.md](tools/tester/README.md).

### Changed

- The server image ships with no courses. A clean install starts empty, and courses are imported (Plan 2e.1).
- The account page offers only the server's `https://` address for pairing. A server with no `https://` address says a computer can't pair with it yet (Plan 2f).
- A paired local app with an old `http://` pairing shows **Pair again** under **Sync** and in the library banner, and sends nothing until it is paired again (Plan 2f).
- In the browser, a save that would replace another device's unresolved `.conflict` copy is held: the typing stays on screen and on the device, and saves once the copy is used or dismissed (Plan 2f).
- SQL `expected` rows accept `{text = "…"}`, `{null = true}` and `{blob = "hex"}`, and `validate` refuses a TOML boolean, a datetime or any other cell it can't compare, naming the row and column (Plan 2f).

### Fixed

- Device sync is HTTPS only: the local app checks the server's certificate, never follows a redirect, and refuses a plain `http://` address other than loopback before connecting. Existing `http://` pairings must pair again with the `https://` address and a new key; with the same account and install, that revokes the old device. Browsers on the LAN are unchanged (R1).
- Draft saves never lose typing: one save at a time per answer set or file, always the newest typing, Reset as a clean start, and conflicts kept rather than overwritten. **Use it** and **Dismiss** act only on the copy shown, and refuse one that changed since (R2).
- A saved single answer reappears when the lesson is opened again, in the local app and on the server, unless typing has started; Reset still clears it (R3).
- SQL checks tell a NULL from the text `'NULL'` (with a nudge for `COALESCE(x, 'NULL')`) and compare blobs by their bytes, in the native and sandboxed engines and the Python helpers. `sql`, `case-0` and `case-1` are `0.1.1`; a server grades the new way once they are re-imported (R4).
- On macOS and Linux, a check or Run runs in its own process group, and the whole group is ended on timeout and after a normal exit, so background jobs it left behind no longer outlive it (R5).
- The library, lesson and progress pages read each acting learner's history once per request, off the async workers, instead of once per course (R6).
- Stuck counts failed attempts and Show answer only after the person's latest pass at an older revision of the lesson (Phase 5).
- A lesson open first reads, and takes the write lock only when it records a new open (Phase 5).
- An event whose settings can't be read is treated as a test event, counted nowhere and once in "N events couldn't be read", and Insights no longer answers 500 (Phase 5).
- Course history (Manage → course) leaves out the `insights_*` export rows, and keeps the `cm_log` rows (Phase 5).
- The Insights cache holds the module set weakly, so an old set is freed after a reload (Phase 5).
- The `courses:` server-log audit line names the actor by user id, not username, on every course-management line (Phase 5).
- Dates and numbers on every screen use the viewer's own browser locale and time zone, and due dates stay the stored calendar day (Phase 5).
- The compose no longer sets `TZ=Australia/Sydney` (Phase 5).
