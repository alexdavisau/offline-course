+++
key = "chmod"
revision = 1
work_area = "terminal"
needs_setup = "get-set-up"
editable = ["kit/report.sh", "kit/secrets.env"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# chmod: changing permissions

## Concept

`chmod` ("change mode") changes a file's permissions. You write **who**, then **what to do**, then **which permissions**, then the file:

- who: `u` (user, the owner), `g` (group), `o` (others), `a` (all three);
- what: `+` adds, `-` takes away, `=` sets exactly, removing the rest;
- which: `r`, `w`, `x`.

```
$ chmod u+x tidy.sh
$ chmod go-w diary.txt
$ chmod a=r menu.txt
```

The first lets the owner run `tidy.sh`. The second stops the group and others changing `diary.txt`. The third makes `menu.txt` read-only for everyone.

`=` with nothing after it takes everything away, so `o=` leaves others no permissions at all. Join several changes with a comma and no spaces: `chmod u+w,o= notes.txt`.

`+x` with no letter in front adds execute for everyone, not only you.

## Example

```
$ ls -l bake.sh
-rw-r--r--  1 sam  staff  48 Nov  3 09:12 bake.sh
$ chmod u+x bake.sh
$ ls -l bake.sh
-rwxr--r--  1 sam  staff  48 Nov  3 09:12 bake.sh
```

Your prompt, paths and columns will look different.

<!-- os: windows -->
**On Windows, check this once.** WSL shows your working copy's drive as `/mnt/c`, and unless it's told to keep Linux permissions there, every file shows `-rwxrwxrwx` and `chmod` quietly changes nothing. If `ls -l kit` shows that, fix it once (it's the one place this course uses `sudo`, which runs a command as the administrator and asks for your Linux password; nothing shows as you type it):

1. Look at WSL's settings file with `cat /etc/wsl.conf`. It may not exist yet.
2. If it has no `[automount]` line, add these settings to it:

   ```
   $ printf '\n[automount]\noptions = "metadata,umask=022"\n' | sudo tee -a /etc/wsl.conf
   ```

   If it already has an `[automount]` line, open it with `sudo nano /etc/wsl.conf` instead (Ctrl+O then Enter saves, Ctrl+X quits). With no `options` line under it, add `options = "metadata,umask=022"` there. With one already, keep it and add `metadata,umask=022` inside its quotes, after a comma: a second `options` line would not count.
3. Open PowerShell from the Start menu, run `wsl --shutdown`, then press **Reopen** in the terminal here and **Reset** the lesson.

`metadata` lets WSL keep each file's permissions. `umask=022` gives files that have none yet `-rwxr-xr-x`, rather than letting everyone change them.
<!-- /os -->

<!-- os: macos -->
macOS keeps permissions on every file in your working copy, so `chmod` works as shown.
<!-- /os -->

<!-- os: linux-other -->
Linux keeps permissions on every file in your working copy, so `chmod` works as shown.
<!-- /os -->

## Try it

Your work folder holds Tom's `kit/` folder, with two files to lock down:

- `kit/report.sh`: only you may run it, and only you may change it. The group and others may still read it.
- `kit/secrets.env`: only you may read or change it, and nobody may run it. The group and others get nothing.

Use `ls -l kit` to see where they start, then change them with `chmod`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

`+x` on its own gives execute to everyone. Say who in front of the `+`, and use `=` to set a file's permissions exactly.

## Check

The check looks at the files' permissions now, not at the commands you typed, so it doesn't matter what they started as:

- `kit/report.sh`: you can read and run it; the group and others can't run it or change it.
- `kit/secrets.env`: exactly `-rw-------`.

Mistakes and their messages: nothing changed; `chmod +x` (everyone can run report.sh); `u+x` alone on a file the group may write (`-rwxrw-r--`); the group or others left with some permission on `secrets.env`; `secrets.env` made runnable. If every file shows `-rwxrwxrwx`, the message points to the Windows steps above.
