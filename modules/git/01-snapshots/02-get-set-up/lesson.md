+++
key = "get-set-up"
work_area = "answer"

[check]
type = "tool"
name = "Git"
command = ["sh", "-c", "git --version"]
version = 'git version (\d+\.\d+(?:\.\d+)?)'
min_version = "2.28"
display = { windows = "git --version", macos = "git --version", linux = "git --version" }
+++
# Get set up

## Concept

This course uses **Git** in a terminal: a window where you type a command, press Enter, and read the reply underneath. You need Git version 2.28 or later.

The steps for the system you practise on are below, as chosen under **Doing it on**. If that's the wrong system, choose yours there.

To prove Git works, ask it for its version. In a terminal, type this and press Enter:

```
git --version
```

It prints one line, such as `git version 2.43.0`.

## Example

<!-- os: windows -->
The course's terminal runs Linux inside Windows, using **WSL** (Windows Subsystem for Linux), so Git must be installed there, not in Windows itself.

1. If you set up WSL in the Shell course's **Get set up**, skip to step 2. Otherwise: right-click the Start button, choose **Terminal (Admin)**, run `wsl --install`, and restart when asked. **Ubuntu** then opens and asks you to choose a Linux user name and password.
2. Open **Ubuntu** from the Start menu.
3. Run `sudo apt update`, then `sudo apt install git`. Type your Linux password when asked; nothing shows while you type it. Ubuntu often has Git already, and then it says so. If `git --version` then shows a version older than 2.28, see the Linux (Ubuntu) steps: choose it under **Doing it on**.
4. Run `git --version`.
<!-- /os -->

<!-- os: macos -->
1. Open **Terminal**: press Cmd+Space, type `Terminal` and press Enter.
2. Run `xcode-select --install` and choose **Install**. This installs Apple's Command Line Tools, which include Git. If you use Homebrew, `brew install git` works too.
3. Run `git --version`.

The first time you run `git` on a Mac without the Command Line Tools, macOS offers to install them instead of running it. Say yes, wait for it to finish, then run `git --version` again.
<!-- /os -->

<!-- os: linux-apt -->
Open a terminal (Ctrl+Alt+T on Ubuntu) and run `sudo apt install git`, then `git --version`. Ubuntu 20.04 ships Git 2.25, which is too old. Upgrade Ubuntu, or add the Git maintainers' package source and install again:

```
sudo add-apt-repository ppa:git-core/ppa
sudo apt install git
```
<!-- /os -->

<!-- os: linux-dnf -->
Open a terminal and run `sudo dnf install git`, then `git --version`.
<!-- /os -->

<!-- os: linux-pacman -->
Open a terminal and run `sudo pacman -S git`, then `git --version`.
<!-- /os -->

<!-- os: linux-other -->
Open a terminal and install the `git` package with your distribution's package manager, then run `git --version`. The download page at https://git-scm.com lists the command for each distribution.
<!-- /os -->

## Try it

Install Git, then press **Check my computer**.

Practising on another computer? Run `git --version` in a terminal on that computer, then copy what it prints into the box and press **Check**. Press **Reset** to clear the box.

## Hint

On Windows, run the command in the **Ubuntu** window, not in PowerShell: the course's terminal uses the Git inside Ubuntu, even if Windows has a Git of its own.

## Check

The output must read `git version` and a number of 2.28 or later. The app runs `git --version` through `sh`, so on Windows it tests the Git inside WSL, where the course's terminal runs; a Git for Windows install alone doesn't pass **Check my computer**. Output with no version, such as `command not found`, fails with "no version found".
