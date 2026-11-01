+++
key = "start-screen"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)(type\s+)?:q(\s*<enter>|\s+(and\s+)?(press\s+)?enter)?'
match = "regex"
hint = "look for the start screen's line that ends with \"to exit\", and type what comes after the word type."
+++
# Neovim's start screen

## Concept

Start Neovim in a terminal with `nvim` and no file name, and it shows its **start screen**: the version at the top, then a few lines that each suggest a command to type.

Each suggestion reads `type`, then the command, then what it's for. `<Enter>` means "then press the Enter key"; you don't type those letters. The screen clears as soon as you start typing.

Open a terminal the way you did to install Neovim: PowerShell on Windows, Terminal on a Mac, or your terminal on Linux.

## Example

Part of the start screen of Neovim 0.10:

```
             NVIM v0.10.4

type  :help nvim<Enter>     if you are new!
```

The line under the version suggests `:help nvim` to anyone new to Neovim: type `:help nvim`, then press Enter.

## Try it

Open a terminal on your computer, type `nvim` and press Enter.

Which command does the start screen suggest for exiting? Type it in the answer box, without the `<Enter>`, then press **Check**. Then type that command in Neovim and press Enter to close it. Press **Reset** to clear your answer.

## Hint

The command starts with a `:` and is only two characters long.

## Check

The answer must be `:q`, the start screen's command "to exit". Also accepted: `:q<Enter>`, `:q Enter` and a leading "type". `q` without the colon, `:wq` and `:qa` fail.
