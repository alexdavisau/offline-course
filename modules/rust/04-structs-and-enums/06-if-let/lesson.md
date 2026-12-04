+++
key = "if-let"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"

[check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR"]
timeout_secs = 60

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# if let

## Concept

When only one pattern matters, **`if let`** is shorter than a `match`. It runs its block when the value fits the pattern, with the pattern's names set, and its `else` block when it doesn't:

```rust
if let Some(h) = half(n) {
    println!("half of {n} is {h}");
} else {
    println!("{n} is odd");
}
```

Read it as "if `half(n)` is `Some(h)`, then…". It's the same as a `match` with a `Some(h)` arm and a `_` arm. The `else` is optional: without it, nothing happens when the value doesn't fit.

The names a pattern sets, here `h`, exist only inside the first block.

## Example

```rust
fn main() {
    let screen = "1920x1080";
    if let Some((wide, high)) = screen.split_once('x') {
        println!("{wide} wide, {high} high");
    } else {
        println!("not a size: {screen}");
    }
}
```

Output:

```
1920 wide, 1080 high
```

Change `screen` to `"big"` and it prints `not a size: big`. Press **Run** to see it for yourself.

## Try it

`src/main.rs` stores `entry`, a line from a server's log: the program that wrote it, `: `, then its message. Below the comment, split `entry` at the first `: ` with `if let`, and print:

- `<source> says <message>` when there is a `: `;
- `no source: <entry>` when there isn't.

For the starting `entry`, **Run** shows:

```
cron says nightly backup started
```

The check also tries other entries, some with no `: `. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

The separator is two characters, a colon and a space, so split at the text `": "`, not at `':'`.

## Check

`src/main.rs` must use `if let` and print exactly `cron says nightly backup started`. The check then runs copies with `entry` set to `sshd: login failed`, `db: retry: 3` (split at the first `: ` only), `kernel panic` and `a:b` (a colon with no space), which must print `sshd says login failed`, `db says retry: 3`, `no source: kernel panic` and `no source: a:b`. Every copy printing the starting line gets "don't type it in". A `match` instead of `if let` gets "split entry with if let …". Measured with cargo 1.90: the Example's output, and `not a size: big` with `screen = "big"`.
