+++
key = "what-are-permissions"
revision = 1
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Which permission do you need to run a script by typing its name?"
hint = "reading a file and running it are different permissions."

[[check.items.options]]
text = "read"
why = "Read lets you see what's inside the file, but not run it as a program."

[[check.items.options]]
text = "write"
why = "Write lets you change the file, not run it."

[[check.items.options]]
text = "execute"
correct = true
why = "Execute is the permission to run a file as a program."
+++
# Who can do what to a file

## Concept

Every file and folder on macOS and Linux carries **permissions**: rules for who may do what with it.

They're set for three kinds of people:

- the **owner**, usually whoever made the file;
- the **group**, a set of people who share it, such as a team;
- **others**: everyone else who can log in to the computer.

Each of the three gets its own yes or no for three things:

- **read** (`r`): look at what's inside;
- **write** (`w`): change it;
- **execute** (`x`): run it as a program.

On a folder the same letters mean something slightly different: read lets you list what's in it, write lets you add or delete files in it, and execute lets you go into it, with `cd` or in a path.

## Example

A club's `members.txt` lets the owner read and write it, the committee group read it, and others nothing. The treasurer, in the group, can open it but not change it. A visitor, in others, can't even open it.

## Try it

Pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

Choice (c): execute. Read lets you see a script's text, and write lets you change it, but only execute lets it run as a program.
