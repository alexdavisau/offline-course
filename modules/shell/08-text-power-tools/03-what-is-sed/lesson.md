+++
key = "what-is-sed"
revision = 1
work_area = "answer"

[check]
type = "answer"
match = "regex"
expected = '''(?i)((it\s+)?prints\s+)?a\+b-c(\s*[,;(—].*|\s+(because|since|as)\b.*)?'''
hint = "without g, sed changes only the first match on each line."
+++
# sed: edit lines as they pass

## Concept

`sed` (stream editor) reads lines, changes them as they pass, and prints the result. Its most used command is `s`, for **substitute**:

```
sed 's/old/new/' file.txt
```

- `s/old/new/` changes the **first** `old` on each line to `new`;
- `s/old/new/g` changes **every** `old` on each line (`g` for global);
- lines without `old` pass through unchanged.

sed only prints. The file itself is never changed, so save the result with `>` in a **new** file, never the one you're reading (`>` would empty it before sed reads it).

Like grep and tr, sed reads a pipe when you give it no file.

## Example

```
$ echo 'x y z' | sed 's/ /_/g'
x_y_z
```

With `g`, both spaces change. Your prompt will look different.

## Try it

What does this print?

```
$ echo 'a-b-c' | sed 's/-/+/'
```

Type the line it prints, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `a+b-c`: without `g`, only the first `-` on the line changes. `a+b+c` is what `s/-/+/g` would print.
