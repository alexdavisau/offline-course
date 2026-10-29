+++
key = "get-set-up"
work_area = "answer"

[check]
type = "tool"
name = "the shell"
command = ["sh", "-c", "uname -sr"]
version = '(?:Linux|Darwin) (\d+\.\d+)'
min_version = "1"
+++
# Set up your shell

## Concept

You type a Unix shell's commands in a **terminal**: a window where you type a command, press Enter, and read the reply underneath. On Linux and macOS you only need to open it. On Windows you install WSL first, then open **Ubuntu**, a terminal running Linux's shell.

The steps for the system you practise on are below, as chosen under **Doing it on**. If that's the wrong system, choose yours there.

To prove the shell works, ask it to name its system and version. `sh -c '…'` asks the Unix shell, `sh`, to run the command inside the quotes. In a terminal, type this and press Enter:

```
sh -c 'uname -sr'
```

It prints one line: the system's name and its version number, such as `Linux 6.8.0-45-generic`. On a Mac the name is `Darwin`, the name of the core of macOS.

## Example

<!-- os: windows -->
1. Right-click the Start button and choose **Terminal (Admin)** (or **Windows PowerShell (Admin)**). Say yes when Windows asks whether to allow it.
2. Type `wsl --install` and press Enter. It downloads WSL and Ubuntu, which takes a few minutes.
3. Restart the computer when it asks you to.
4. **Ubuntu** opens by itself after the restart; if it doesn't, open it from the Start menu. It asks you to choose a user name and a password for Linux. Nothing shows while you type the password: that's normal.
5. In the Ubuntu window, type `sh -c 'uname -sr'` and press Enter. It prints a line that starts with `Linux` and a version number.

If `wsl --install` only prints a page of help, WSL is already there without Ubuntu: run `wsl --install -d Ubuntu` instead. Microsoft's [WSL install guide](https://learn.microsoft.com/windows/wsl/install) has more detail.
<!-- /os -->

<!-- os: macos -->
Nothing to install. Open **Terminal**: press Cmd+Space, type `Terminal` and press Enter. Then type `sh -c 'uname -sr'` and press Enter. It prints a line such as `Darwin 24.1.0`.
<!-- /os -->

<!-- os: linux-other -->
Nothing to install. Open your terminal: on Ubuntu and many other systems, press Ctrl+Alt+T, or look for **Terminal** among your apps. Then type `sh -c 'uname -sr'` and press Enter. It prints a line such as `Linux 6.8.0-45-generic`.
<!-- /os -->

## Try it

Set up your shell, then press **Check my computer**.

Practising on another computer? Run `sh -c 'uname -sr'` in a terminal on that computer, then copy what it prints into the box and press **Check**. Press **Reset** to clear the box.

## Hint

On Windows, type the command in the **Ubuntu** window, not in PowerShell: PowerShell isn't a Unix shell, so it doesn't know `sh`.

## Check

The output must name Linux or Darwin, followed by a version number. In the app on Windows, `sh` runs in WSL's Ubuntu, so the check passes only once Ubuntu is set up. Output from PowerShell (`sh` isn't found) or Git Bash (it names `MINGW64_NT`) fails with "no version found".
