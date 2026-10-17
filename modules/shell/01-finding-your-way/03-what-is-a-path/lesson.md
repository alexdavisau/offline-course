+++
key = "what-is-a-path"
revision = 1
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''["'`]?/home/leo/school/maths/?["'`]?'''
hint = "an absolute path starts at the top: put the working folder's path in front of the relative path."
+++
# What a path is

## Concept

A **path** names a place in the tree by listing the folders you pass through on the way, with a `/` between each one.

An **absolute path** starts with `/`, the top of the tree, and goes all the way down. It means the same place wherever you are.

A **relative path** doesn't start with `/`. It is counted from the working folder, so it's shorter, but it means a different place when you're somewhere else.

To turn a relative path into an absolute one, put the working folder's absolute path in front of it, with a `/` between.

## Example

Sam's working folder is `/home/sam`, and it holds a folder `photos`, which holds `beach`.

- The relative path `photos/beach` means "from here, into `photos`, then into `beach`".
- The absolute path of the same folder is `/home/sam/photos/beach`.

From any other working folder, `photos/beach` would mean somewhere else, but `/home/sam/photos/beach` still means Sam's beach photos.

## Try it

Your working folder is `/home/leo`. It holds a folder `school`, which holds a folder `maths`.

What is the absolute path of `school/maths`? Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `/home/leo/school/maths`, with or without a `/` at the end. `school/maths` is still relative; `/school/maths` and `/home/leo/maths` leave out a folder.
