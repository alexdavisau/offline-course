+++
key = "get-set-up"
work_area = "answer"

[check]
type = "tool"
name = "Rust's cargo"
command = ["cargo", "--version"]
version = 'cargo (\d+\.\d+\.\d+)'
min_version = "1.70"
+++
# Install Rust

## Concept

Rust is a programming language. Before a Rust program can run, a **compiler** turns your code into a program your computer can start. You'll rarely call the compiler yourself: Rust comes with **cargo**, its build tool, which compiles a project and then runs it. Every editor lesson in this course uses cargo, through the **Run** and **Check** buttons.

To **install** a program is to put it on your computer so you can start it by name. You start it in a **terminal**: a window where you type a command, press Enter, and read the reply underneath.

Each system installs programs its own way. This lesson shows the steps for the system you practise on, as chosen under **Doing it on**. If that's the wrong system, choose yours there.

You need cargo 1.70 or later. Ask it for its version to prove it's there.

## Example

<!-- os: windows -->
1. Open **PowerShell** from the Start menu and run:

   ```
   winget install Rustlang.Rustup
   ```

2. Rust on Windows needs Microsoft's C++ build tools. If the installer offers to install them, accept: without them cargo can't finish a build.
3. Close PowerShell, open a new one, then run `cargo --version`. It prints a line that starts `cargo 1.90.0`, or another version number.
<!-- /os -->

<!-- os: macos -->
Open **Terminal** (press Cmd+Space, type `Terminal` and press Enter) and run:

```
brew install rust
```

Then run `cargo --version`. It prints a line that starts `cargo 1.90.0`, or another version number. If `brew` isn't found, install Homebrew first by following the steps at [brew.sh](https://brew.sh).

Use Homebrew even if you've seen the rustup installer recommended elsewhere. The app, opened from Finder, only finds programs in Homebrew's folders and the system's own. rustup puts cargo in `~/.cargo/bin`, a folder in your home that the app doesn't look in, so it would say cargo isn't installed.
<!-- /os -->

<!-- os: linux-apt -->
Open a terminal (Ctrl+Alt+T on Ubuntu) and run:

```
sudo apt install cargo
```

`sudo` runs a command as the computer's administrator. It asks for your password and shows nothing while you type it. Then run `cargo --version`. If the version is older than 1.70, remove the package (`sudo apt remove cargo`) and install Rust with rustup, following the steps at [rustup.rs](https://rustup.rs).
<!-- /os -->

<!-- os: linux-dnf -->
Open a terminal and run `sudo dnf install cargo`. `sudo` runs a command as the computer's administrator; it asks for your password and shows nothing while you type it. Then run `cargo --version`. If the version is older than 1.70, install Rust with rustup instead, following the steps at [rustup.rs](https://rustup.rs).
<!-- /os -->

<!-- os: linux-pacman -->
Open a terminal and run `sudo pacman -S rust`. `sudo` runs a command as the computer's administrator; it asks for your password and shows nothing while you type it. The `rust` package includes cargo. Then run `cargo --version`.
<!-- /os -->

<!-- os: linux-other -->
Install cargo with your distribution's package manager: the package is usually called `cargo` or `rust`. Then open a terminal and run `cargo --version`. If the version is older than 1.70, or there's no package, install Rust with rustup, following the steps at [rustup.rs](https://rustup.rs).
<!-- /os -->

## Try it

Install Rust, then press **Check my computer**.

Practising on another computer? Run `cargo --version` on that computer, then copy everything it prints into the box and press **Check**. Press **Reset** to clear the box.

## Hint

Installed Rust while the app was open? Quit the app (**Quit app**, at the top of this page) and open it again before you press **Check my computer**: it only finds programs that were there when it started. The same goes for a terminal: open a new one after installing.

## Check

`cargo --version` must report 1.70 or later (such as `cargo 1.90.0`, followed by a build code and date). Lines around it are ignored. Only 1.90 has been tried with the course.
