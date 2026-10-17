+++
key = "cd"
revision = 1
work_area = "terminal"
editable = ["orchard/apples/here.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# cd: moving into a folder

## Concept

`cd` ("change directory") moves your working folder to the path you give it.

The path is usually relative, so it counts from where you are now. `cd kitchen` moves into a folder called `kitchen` inside the working folder. `cd kitchen/drawers` moves two steps in at once.

After a `cd`, every command runs in the new folder, until you move again. `cd` prints nothing when it works. If the folder isn't there, it prints an error and you stay where you were.

## Example

```
$ pwd
/home/sam
$ cd photos
$ pwd
/home/sam/photos
```

Your prompt and paths will look different. The prompt usually changes after a `cd` too, to show the new folder's name.

## Try it

Your work folder holds a folder `orchard`, and inside it a folder `apples`. Inside `apples` there is a file `here.txt`, which holds the placeholder `TODO`.

Move into `orchard/apples`. Then, from there, save the output of `pwd` in `here.txt`, replacing the placeholder.

Press **Check** when you're done. Press **Reset** to put everything back and start again; the terminal then starts again in your work folder.

## Hint

Run `pwd` on its own first, after your `cd`, to make sure you're in `apples`. Then save it with `>`.

## Check

`orchard/apples/here.txt` must hold one line that starts with `/` and ends with `/orchard/apples`. The rest of the path is different on every computer, so it isn't compared.

The check can't see the commands typed, only the file. Its evidence is the file's place, inside `apples`, and the ending of the path saved in it. A path typed in by hand with the right ending also passes; that is the limit of what can be checked.
