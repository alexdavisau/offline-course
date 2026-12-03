+++
key = "compiled-vs-interpreted"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|there are|there[’']?d be)\s+)?(0|zero|none|nothing|no)(\s+(lines?|output|of (them|it)|at all|lines of output|of the lines))*(\s*[:,;(—-]?\s*(because|since|as|so|the|it|its|that|which|nothing|none|printn|typo|compil\w*|there)\b.*)?'''
match = "regex"
hint = "think about what the compiler does before anything runs."
+++
# Compiled, not interpreted

## Concept

Some languages, such as Python and Lua, are **interpreted**: a program called an interpreter reads your code one line at a time and does each line as it reaches it. A mistake on line 9 only stops the program when it gets there, so lines 1 to 8 have already done their work.

Rust is **compiled**. A **compiler** first reads the whole program and turns it into a program file your computer can start. Nothing runs until that has worked. If there's a mistake anywhere, even on the very last line, there's no program file, so nothing runs at all: you see the compiler's message and none of your program's output.

When you press **Run**, cargo does both steps for you: it compiles, then, only if that worked, it runs the program file.

## Example

This program has no mistakes. Each line inside the braces shows one line of text:

```rust
fn main() {
    println!("Bread");
    println!("Milk");
    println!("Apples");
}
```

cargo compiles it, then runs it, and the output is three lines:

```
Bread
Milk
Apples
```

Given the same three lines with a typo in the last one, an interpreter would show `Bread` and `Milk`, then stop at the typo.

## Try it

Predict the result. `printn!` on the last line is a typo for `println!`. You press **Run**: how many lines of the program's own output appear?

```rust
fn main() {
    println!("Packing the car");
    println!("Checking the tyres");
    println!("Filling the tank");
    println!("Starting the engine");
    printn!("Driving off");
}
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 0 (`0`, `zero`, `none`, `nothing`, `no lines`, `0 lines`, with a reason after it allowed when it starts with a word such as `because`, `so` or `nothing`, so a second number such as `0, maybe 4` fails): the typo stops the compile, so no program file is made and none of the lines run. Measured with cargo 1.90, which reports `cannot find macro printn` and shows none of the program's lines.
