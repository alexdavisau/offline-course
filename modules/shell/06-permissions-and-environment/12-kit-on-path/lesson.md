+++
key = "kit-on-path"
revision = 1
work_area = "terminal"
editable = ["setup.sh", "kit/bin/hello", "kit/api.env", "kit/README.txt", "kit/drop/upload.txt"]
project = true
builds_on = ["chmod", "chmod-octal", "find-by-permission", "single-and-double-quotes", "env-file", "path"]

[check]
type = "criteria"

[[check.items]]
name = "only you can run hello"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" run"]

[[check.items]]
name = "secrets locked down"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" secrets"]

[[check.items]]
name = "env.sh puts the kit on PATH"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" envsh"]

[[check.items]]
name = "hello runs by name"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" byname"]

[[check.items]]
name = "world-writable file fixed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" fixed"]

[[check.items]]
name = "README read-only for everyone"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" readme"]
+++
# Project: put the ops kit on PATH

## Concept

This is the chapter's project. There's no new idea in it: you'll set permissions, hunt a bad one, and save a setting that puts a folder on `PATH`.

Tom is building an **ops kit** for Larkspur's IT team: a folder of small tools that should run by name in any new shell that loads one settings file, with its secrets locked down. Its first tool, `hello`, only proves the kit works; later chapters add real ones.

The settings file, `env.sh`, builds the kit's path from `$PWD`, so it must be loaded from the work folder.

## Example

One step of the pattern, for a different folder: a settings file that adds `tools` under the working folder to `PATH`, saved with single quotes so `$PWD` and `$PATH` are only read when the file is loaded.

```
$ echo 'export PATH="$PWD/tools:$PATH"' > club.sh
$ cat club.sh
export PATH="$PWD/tools:$PATH"
```

Your prompt and paths will look different.

## Try it

Your work folder holds Tom's `kit/` and a `setup.sh`. First run `sh setup.sh`, which leaves one file under `kit` world-writable, as a careless upload might. Then, in the work folder:

1. Make `kit/bin/hello` so that only you can run it, and nobody else can change it.
2. Lock `kit/api.env` so only you can read or change it, and nobody can run it.
3. Find the world-writable file under `kit`, save its path in `found.txt`, then take others' write away from it.
4. Write `env.sh`, a settings file in the work folder that puts `kit/bin` on `PATH` as a full path, so that after `. ./env.sh` you can type `hello`.

Stretch: make `kit/README.txt` read-only for everyone, you included.

Press **Check** at any point: each goal ticks off on its own. The check loads `env.sh` in a clean shell of its own, so test yours the same way: open a new shell with `sh`, run `. ./env.sh` and `hello`, then `exit`. Press **Reset** to start again (then run `sh setup.sh` again).

## Hint

If `hello` runs in your terminal but the check says it isn't found, `env.sh` may hold your folder's path typed out, or `PATH` was changed in your terminal rather than in the file. Save the line in single quotes so `$PWD` is read when the file is loaded.

## Check

Five goals and a stretch, each checked on its own. Each `env.sh` goal starts a clean `sh` whose `PATH` holds only `/usr/bin` and `/bin`, in the work folder, and loads `env.sh` with `. ./env.sh`.

- **only you can run hello:** `kit/bin/hello` is executable for its owner, and the group and others can neither run it nor write it.
- **secrets locked down:** `kit/api.env` is exactly `-rw-------`.
- **env.sh puts the kit on PATH:** after loading it, `command -v hello` prints a full path ending `/kit/bin/hello`, and every folder `env.sh` added to `PATH` starts with `/`.
- **hello runs by name:** after loading it, `hello` prints `hello from the ops kit`.
- **world-writable file fixed:** `found.txt` names `kit/drop/upload.txt`, and `find kit -type f -perm -0002` now finds nothing.
- **README read-only for everyone (stretch):** `kit/README.txt` is `-r--r--r--`.

If every file shows `-rwxrwxrwx`, the permission goals point to the Windows steps in **chmod: changing permissions**.

It draws on: chmod: changing permissions; chmod with numbers; find -perm: hunting bad permissions; Single and double quotes; Saving settings in a file; and PATH: where commands are found.
