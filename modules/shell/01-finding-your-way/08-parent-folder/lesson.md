+++
key = "parent-folder"
revision = 1
work_area = "terminal"
editable = ["garden/roses/here.txt", "garden/tulips/bulb.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Going up with ..

## Concept

`..` (two dots) is a name for the **parent** of the working folder: the folder one step up.

You can use it anywhere a path goes. `cd ..` moves you up one step. `cd ../..` moves up two.

It can also start a longer path. `cd ../kitchen` means "go up one step, then down into `kitchen`". That's how you move across to a folder next to yours, without starting again from the top.

## Example

Sam is in `/home/sam/shed`, and `/home/sam` also holds a folder `pond`:

```
$ pwd
/home/sam/shed
$ cd ../pond
$ pwd
/home/sam/pond
```

Your prompt and paths will look different.

## Try it

Your work folder holds a folder `garden`, with two folders inside it: `roses` and `tulips`. `roses` holds a file `here.txt`, with the placeholder `TODO`.

1. Move into `garden/tulips`.
2. From there, move across to `roses`, using `..`.
3. Save the output of `pwd` in `here.txt` in `roses`, replacing the placeholder.

Press **Check** when you're done. Press **Reset** to put everything back and start again; the terminal then starts again in your work folder.

## Hint

From `tulips`, `roses` isn't inside the folder you're in: it's next to it. Go up to `garden` first, then down.

## Check

`garden/roses/here.txt` must hold one line that starts with `/` and ends with `/garden/roses`. The rest of the path differs on every computer, so it isn't compared.

The check can't see the commands typed, only the file, so it can't tell `cd ../roses` from any other route into `roses` (for example `cd ..` then `cd roses`, or `cd garden/roses` from the top). A path typed in by hand with the right ending also passes. Saving the `tulips` path, or stopping at `garden`, fails with its own message.
