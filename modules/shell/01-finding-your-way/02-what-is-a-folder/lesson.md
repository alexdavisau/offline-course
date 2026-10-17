+++
key = "what-is-a-folder"
revision = 1
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''(?i)["'`]?/?mia/?["'`]?'''
hint = "the parent is the folder one step up: the one music sits inside."
+++
# What a folder is

## Concept

A **folder** holds files and other folders. Those folders can hold more folders, so everything on a computer sits in one big **tree** of folders inside folders. The very top of the tree is a folder called `/`.

The folder that another folder sits inside is its **parent**. Every folder except the top one has exactly one parent.

When you use the terminal, you are always "in" one folder, called the **working folder**. Commands act on the working folder unless you tell them otherwise.

Another word for folder is **directory**. You'll see it inside command names.

## Example

Part of Sam's computer, drawn as a tree. Each step to the right is one level further in:

```
/
└── home
    └── sam
        ├── photos
        └── notes
```

`photos` and `notes` both sit inside `sam`, so `sam` is the parent of each of them. The parent of `sam` is `home`.

## Try it

Here is part of Mia's computer:

```
/
└── home
    └── mia
        ├── music
        │   └── rock
        │       └── song.txt
        └── photos
```

Which folder is the parent of `music`? Type just the folder's name in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `mia` (any capitals, with or without quotes or a `/` either side). `rock` is a folder inside `music`, and `home` is two steps up. A whole path such as `/home/mia` fails, because the question asks for a name.
