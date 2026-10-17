+++
key = "pwd"
revision = 1
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''["'`]?/home/ravi/docs/?["'`]?'''
hint = "pwd prints the whole path from the top down to the folder you are in."
+++
# pwd: where am I?

## Concept

`pwd` stands for "print working directory". It prints the absolute path of your working folder: the whole path from `/` down to the folder you are in.

It takes no arguments. Type `pwd`, press Enter, and the path appears on the next line.

The prompt often shows only the last folder's name, or nothing about where you are, so `pwd` is the command to use whenever you're not sure.

## Example

Sam is in the `photos` folder inside `/home/sam`:

```
$ pwd
/home/sam/photos
```

The `$` is the prompt, so Sam typed only `pwd`. The line under it is the reply. On your own computer, the prompt and paths will look different.

## Try it

Here is part of Ravi's computer. Ravi's working folder is `docs`:

```
/
└── home
    └── ravi
        ├── docs     ← you are here
        └── pics
```

Ravi types `pwd`. What does it print? Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `/home/ravi/docs`, with or without a `/` at the end. `docs` is only the folder's name; `/home/ravi` is its parent; `/home/ravi/pics` is the folder next to it.
