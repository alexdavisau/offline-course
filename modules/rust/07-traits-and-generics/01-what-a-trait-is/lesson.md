+++
key = "what-a-trait-is"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|it prints|prints|the total is|total is|that[’']?s)\s+)?(31|thirty[- ]?one)(\s*\(\s*\d+(\s*[-+*/x]\s*\d+)+\s*\))?(\s*[:,;(.—-]?\s*(because|since)\b.*|\s*[:,;(.—-]?\s*[a-z(][^0-9]*)?'''
match = "regex"
hint = "each type runs its own body of cost: work out each call with that value's fields, then add."
+++
# What a trait is

## Concept

Different types can share a skill. A **trait** names methods that a type promises to have, with only their first lines:

```rust
trait Describe {
    fn describe(&self) -> String;
}
```

A type keeps the promise with `impl Describe for Book`, a block that writes those methods for it:

```rust
impl Describe for Book {
    fn describe(&self) -> String {
        format!("a book of {} pages", self.pages)
    }
}
```

Another type, say `Song`, writes its own `impl Describe for Song`, with its own body. Then `novel.describe()` runs `Book`'s body and `tune.describe()` runs `Song`'s: the method has one name, and each type has its own version.

A type without the `impl` doesn't have the method, so calling it doesn't compile.

## Example

```rust
trait Greet {
    fn greet(&self) -> String;
}

struct Robot {
    id: u32,
}

struct Parrot {
    name: String,
}

impl Greet for Robot {
    fn greet(&self) -> String {
        format!("BEEP {}", self.id)
    }
}

fn main() {
    let robot = Robot { id: 7 };
    println!("{}", robot.greet());
    let bird = Parrot { name: String::from("Kiwi") };
    println!("{}", bird.greet());
}
```

`Parrot` has no `impl Greet`, so it doesn't compile:

```
error[E0599]: no method named `greet` found for struct `Parrot` in the current scope
  --> src/main.rs:23:25
...
note: `Greet` defines an item `greet`, perhaps you need to implement it
```

Delete the line `println!("{}", bird.greet());` and it prints `BEEP 7`.

## Try it

Predict the result. This program compiles. What does it print?

```rust
trait Cost {
    fn cost(&self) -> u32;
}

struct Coffee {
    cups: u32,
}

struct Cake {
    slices: u32,
}

impl Cost for Coffee {
    fn cost(&self) -> u32 {
        self.cups * 5
    }
}

impl Cost for Cake {
    fn cost(&self) -> u32 {
        self.slices * 7
    }
}

fn main() {
    let drinks = Coffee { cups: 2 };
    let treat = Cake { slices: 3 };
    println!("{}", drinks.cost() + treat.cost());
}
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 31 (`31`, `thirty-one`, `it prints 31`, with a reason in words after it allowed (one without digits), so a second number such as `31, 29` fails). `drinks.cost()` runs `Coffee`'s body, 2 × 5 = 10, and `treat.cost()` runs `Cake`'s, 3 × 7 = 21. The likely mistake, 29, swaps the two bodies (2 × 7 + 3 × 5). Measured with cargo 1.90: the program prints `31`; the Example's E0599 message (`src/main.rs:23:25`, with the note naming `Greet`), and `BEEP 7` once the `bird.greet()` line is deleted (with the warnings "unused variable: `bird`" and "field `name` is never read").
