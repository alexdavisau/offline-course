+++
key = "tar"
revision = 1
work_area = "terminal"
needs_setup = "get-set-up"
editable = ["orders/order-1041.txt", "orders/order-1042.txt", "orders/order-1043.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# tar: a folder in one file

## Concept

`tar` packs a folder, with everything in it, into one **archive** file, which is easy to copy, keep or send. With `z` it also compresses it, and the name ends `.tar.gz` by custom:

```
$ tar -czf minutes.tar.gz minutes
```

The letters are bundled after one `-`:

- `c`: create an archive;
- `z`: compress it with gzip;
- `f`: the archive's file name follows.

`f` must come **last** in the bundle, because whatever follows it in the bundle is read as the archive's name: `-cfz minutes.tar.gz` would name the archive `z`, and try to pack a file called `minutes.tar.gz`.

`tar -tzf` lists what's in an archive without unpacking it (`t` for table of contents), and `tar -xzf` unpacks it.

## Example

```
$ tar -czf minutes.tar.gz minutes
$ tar -tzf minutes.tar.gz
minutes/
minutes/april.txt
minutes/may.txt
```

The folder's name comes first in each path. Your prompt and paths will look different, and macOS's `tar` may list the folder in another order.

## Try it

In your work folder, archive the folder `orders` as a compressed archive called `orders.tar.gz`, then list it with `tar -tzf` to see what went in.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

If there's a file called `z` in your work folder, the letters were in the wrong order: put `f` last, `-czf`.

## Check

`orders.tar.gz` must be a gzip-compressed tar archive holding the three files of `orders`, each as `orders/<name>`. Folder entries, a leading `./` and the `._` files macOS adds are ignored.

Mistakes and their messages: no `orders.tar.gz`; `f` before `z` (an archive called `z`); no `z` (not compressed); archived from inside the folder (`./order-1041.txt` with no `orders/`); some files missing.
