+++
key = "get-set-up"
work_area = "answer"

[check]
type = "tool"
name = "Neovim"
command = ["nvim", "--version"]
version = 'NVIM v(\d+\.\d+\.\d+)'
min_version = "0.10"
+++
# Install Neovim

## Concept

To **install** a program is to put it on your computer so you can start it by name. You start it in a **terminal**: a window where you type a command, press Enter, and read the reply underneath.

Each system installs programs its own way. This lesson shows the steps for the system you practise on, as chosen under **Doing it on**. If that's the wrong system, choose yours there.

Once Neovim is installed, `nvim --version` asks it for its version. That proves it's there and new enough: its first line reads like `NVIM v0.10.4`.

## Example

<!-- os: windows -->
Open **PowerShell** from the Start menu and run:

```
winget install Neovim.Neovim
```

Then close PowerShell, open it again, and run `nvim --version`. If `winget` isn't found, download the Windows installer (the `.msi` file) from [Neovim's releases page](https://github.com/neovim/neovim/releases) instead.
<!-- /os -->

<!-- os: macos -->
Open **Terminal** (press Cmd+Space, type `Terminal` and press Enter) and run:

```
brew install neovim
```

Then run `nvim --version`. If `brew` isn't found, install Homebrew first by following the steps at [brew.sh](https://brew.sh), or download the macOS build from [Neovim's releases page](https://github.com/neovim/neovim/releases).
<!-- /os -->

<!-- os: linux-apt -->
The `neovim` package in Ubuntu and Debian is often older than 0.10 (Ubuntu 24.04's is 0.9.5), so install Neovim's official build instead. Open a terminal (Ctrl+Alt+T on Ubuntu) and run these commands, one at a time:

```
sudo apt install curl
curl -LO https://github.com/neovim/neovim/releases/latest/download/nvim-linux-x86_64.tar.gz
sudo rm -rf /opt/nvim-linux-x86_64
sudo tar -C /opt -xzf nvim-linux-x86_64.tar.gz
sudo ln -sf /opt/nvim-linux-x86_64/bin/nvim /usr/local/bin/nvim
```

`sudo` runs a command as the computer's administrator. It asks for your password and shows nothing while you type it. On an ARM computer, write `arm64` in place of `x86_64` each time. Then run `nvim --version`.
<!-- /os -->

<!-- os: linux-dnf -->
Open a terminal and run `sudo dnf install neovim`. `sudo` runs a command as the computer's administrator; it asks for your password and shows nothing while you type it. Then run `nvim --version`.
<!-- /os -->

<!-- os: linux-pacman -->
Open a terminal and run `sudo pacman -S neovim`. `sudo` runs a command as the computer's administrator; it asks for your password and shows nothing while you type it. Then run `nvim --version`.
<!-- /os -->

<!-- os: linux-other -->
Install Neovim with your distribution's package manager; the package is usually called `neovim`. If it's older than 0.10, use Neovim's official build instead, following the steps for Linux in [Neovim's install guide](https://github.com/neovim/neovim/blob/master/INSTALL.md). Then open a terminal and run `nvim --version`.
<!-- /os -->

## Try it

Install Neovim, then press **Check my computer**.

Practising on another computer? Run `nvim --version` on that computer, then copy everything it prints into the box and press **Check**. Press **Reset** to clear the box.

## Hint

Command not found? Close the terminal and open a new one. A terminal opened before the install doesn't know about it yet. Installed Neovim while the app was open? Quit the app (**Quit app**, at the top of this page) and open it again before you press **Check my computer**: like the terminal, it only finds programs that were there when it started.

## Check

The first line of `nvim --version` must show version 0.10 or later (`NVIM v0.10.4`). Development builds (`NVIM v0.11.0-dev-…`) read as their number. Any lines around it are ignored.
