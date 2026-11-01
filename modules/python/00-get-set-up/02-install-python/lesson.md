+++
key = "get-set-up"
work_area = "answer"

[check]
type = "tool"
name = "Python"
command = ["python3", "--version"]
version = 'Python (\d+\.\d+(?:\.\d+)?)'
min_version = "3.10"
display = { windows = "py --version" }
+++
# Install Python

## Concept

To **install** a program is to put it on your computer so you can start it by name. You start it in a **terminal**: a window where you type a command, press Enter, and read the reply underneath.

Each system installs programs its own way. This lesson shows the steps for the system you practise on, as chosen under **Doing it on**. If that's the wrong system, choose yours there.

Once Python is installed, ask it for its version. That proves it's there and new enough: it prints one line, such as `Python 3.12.4`.

## Example

<!-- os: windows -->
1. Go to [python.org's downloads page](https://www.python.org/downloads/) and download the latest Python 3 for Windows.
2. Run the installer. If it offers **Add python.exe to PATH**, tick it.
3. Open **PowerShell** from the Start menu, type `py --version` and press Enter. It prints a line such as `Python 3.12.4`.
<!-- /os -->

<!-- os: macos -->
1. Go to [python.org's downloads page](https://www.python.org/downloads/) and download the latest Python 3 for macOS.
2. Open the downloaded file and follow the installer.
3. Open **Terminal**: press Cmd+Space, type `Terminal` and press Enter.
4. Type `python3 --version` and press Enter. It prints a line such as `Python 3.12.4`.

Install from python.org even if `python3` already works: the one Apple's developer tools bring may be older than 3.10.
<!-- /os -->

<!-- os: linux-apt -->
Open a terminal (Ctrl+Alt+T on Ubuntu), then run these two commands, one at a time:

```
sudo apt update
sudo apt install python3
```

`sudo` runs a command as the computer's administrator. It asks for your password and shows nothing while you type it. Then type `python3 --version` and press Enter: it prints a line such as `Python 3.12.3`. Ubuntu 22.04 and Debian 12, and later releases, have 3.10 or later.
<!-- /os -->

<!-- os: linux-dnf -->
Fedora comes with Python 3. Open a terminal and run `sudo dnf install python3` to make sure. `sudo` runs a command as the computer's administrator; it asks for your password and shows nothing while you type it.

Then type `python3 --version` and press Enter. It prints a line such as `Python 3.13.1`.
<!-- /os -->

<!-- os: linux-pacman -->
Open a terminal and run `sudo pacman -S python`. `sudo` runs a command as the computer's administrator; it asks for your password and shows nothing while you type it.

Then type `python3 --version` and press Enter. It prints a line such as `Python 3.13.1`.
<!-- /os -->

<!-- os: linux-other -->
Install Python 3 with your distribution's package manager: the package is usually called `python3` or `python`. If yours only offers a version older than 3.10, see [python.org's downloads page](https://www.python.org/downloads/) for other ways.

Then open a terminal, type `python3 --version` and press Enter. It prints a line such as `Python 3.12.3`.
<!-- /os -->

## Try it

Install Python, then press **Check my computer**.

Practising on another computer? Run the version command from the steps above on that computer, then copy everything it prints into the box and press **Check**. Press **Reset** to clear the box.

## Hint

Command not found? Close the terminal and open a new one. A terminal opened before the install doesn't know about it yet. Installed Python while the app was open? Quit the app (**Quit app**, at the top of this page) and open it again before you press **Check my computer**: like the terminal, it only finds programs that were there when it started.

## Check

The version Python prints must be 3.10 or later. The command is `python3 --version`; on Windows the app runs `py -3 --version` instead. Pasted output of `py --version` or `python --version` reads the same, as do lines around it.
