+++
key = "sed-substitute"
revision = 1
work_area = "terminal"
editable = ["links.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# sed: replacing text

## Concept

To replace text that holds a `/`, such as a folder path, the `/` in it would end the pattern early. You could put a `\` before each one, but there's an easier way: **any character straight after `s` becomes the separator**.

```
$ sed 's#/home/#/srv/#g' paths.txt
```

Here `#` separates the parts, so `/home/` and `/srv/` need no escaping. Use a character that isn't in your text: `#`, `|` and `,` are common choices.

Write the result to a new file with `>` and read it before you replace anything with it.

## Example

```
$ cat shelves.txt
fiction/adult/A-F
fiction/young/A-F
$ sed 's|fiction/|stack-2/fiction/|' shelves.txt
stack-2/fiction/adult/A-F
stack-2/fiction/young/A-F
```

Your prompt and paths will look different.

## Try it

`links.txt` lists the addresses of Larkspur's internal sites, and most still start with `http://`. Tom wants them all on `https://`.

Save a copy in a new file, `links-secure.txt`, with every `http://` made `https://` and everything else unchanged. Leave `links.txt` as it is.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

One address already starts with `https://`. Include the `://` in what you replace, so that one doesn't change.

## Check

`links-secure.txt` must hold the 6 lines of `links.txt` with every `http://` changed to `https://` (written into the check), and `links.txt` must be unchanged.

Mistakes and their messages: `s/http/https/` (the address that already had `https` becomes `httpss`); no `g` (a line with two addresses keeps its second `http://`); nothing changed; `links.txt` itself changed.
