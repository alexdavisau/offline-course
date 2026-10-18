+++
key = "home-folder"
revision = 1
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''["'`]?/home/mia/photos/?["'`]?'''
hint = "~ takes you to your home folder first, wherever you were, and then photos is counted from there."
+++
# ~: your home folder

## Concept

Every person who uses a computer has a **home folder**: the folder that's yours, where your own files and folders live. `~` (the tilde) is a short name for it.

`~` means the same place wherever you are, so `cd ~` takes you home from any folder. A path can start with it too: `~/shed` means the `shed` folder inside your home folder. And `cd` on its own, with nothing after it, also goes home.

Once you're home, a relative path counts from there, as it would from any working folder.

## Example

Sam's home folder is `/home/sam`. Sam is deep inside it, in `shed/tools`:

```
$ pwd
/home/sam/shed/tools
$ cd ~
$ pwd
/home/sam
```

On your own computer, the prompt and paths will look different.

## Try it

Mia's home folder is `/home/mia`. Her working folder is `/home/mia/music/rock`.

```
/
└── home
    └── mia
        ├── music
        │   └── rock     ← you are here
        └── photos
```

Mia types `cd ~`, then `cd photos`, then `pwd`. What does `pwd` print? Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `/home/mia/photos`, with or without a `/` at the end (wrapping quotes are fine). `/home/mia/music/rock/photos` forgets that `cd ~` went home first; `/home/mia` stops before `cd photos`; `~/photos` is the same place, but `pwd` prints the whole path.
