+++
key = "which-method-runs"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Line 1"
question = "What does `println!(\"{}\", clock.ring());` print?"
hint = "`Clock`'s `impl` block is empty: which version of each method does it get?"

[[check.items.options]]
text = "`beep x1`"
correct = true
why = "`Clock` keeps every default: `ring` calls the default `sound` and `times`."

[[check.items.options]]
text = "`beep x6`"
why = "The default `times` gives 1; `hour` is never read."

[[check.items.options]]
text = "`ding x1`"

[[check.items.options]]
text = "`beep`"

[[check.items]]
label = "Line 2"
question = "What does `println!(\"{}\", phone.ring());` print?"
hint = "`ring` is a default, but which `sound` and `times` does it call for a `Phone`?"

[[check.items.options]]
text = "`beep x1`"
why = "Inside the default `ring`, `self.sound()` and `self.times()` call `Phone`'s own versions."

[[check.items.options]]
text = "`ding x3`"
correct = true
why = "The default `ring` calls `self.sound()` and `self.times()`, and for a `Phone` those are its own: `ding` and its volume, 3."

[[check.items.options]]
text = "`beep x3`"

[[check.items.options]]
text = "`ding x1`"

[[check.items]]
label = "Line 3"
question = "What does `println!(\"{}\", watch.ring());` print?"
hint = "`Watch` replaces `ring` only. Which `sound` does its `ring` call?"

[[check.items.options]]
text = "`beep x1`"
why = "`Watch` has its own `ring`, so the default `ring` isn't used."

[[check.items.options]]
text = "`beep!`"
correct = true
why = "`Watch`'s own `ring` runs, and it calls `sound`, which `Watch` keeps as the default, `beep`."

[[check.items.options]]
text = "`ding!`"
why = "`ding` is `Phone`'s `sound`; `Watch` keeps the default."

[[check.items.options]]
text = "`beep x1!`"
+++
# Which method runs?

## Concept

When a method is called on a value, Rust runs the version in the `impl` block for the value's type if that block has one, and the trait's default if not.

That holds inside a default method too. In a default, `self.name()` calls `name` for the type of the value it was called on: that type's own version if it wrote one, else the default. So one default can give different results for each type, through the methods it calls.

Replacing one method changes only that method: the others stay as they were. And an `impl` block that keeps every default can be empty, as in `impl Pet for Goldfish {}`.

## Example

```rust
trait Pet {
    fn name(&self) -> String {
        "a pet".to_string()
    }

    fn intro(&self) -> String {
        format!("this is {}", self.name())
    }
}

struct Goldfish {
    age: u32,
}

struct Cat {
    lives: u32,
}

impl Pet for Goldfish {}

impl Pet for Cat {
    fn name(&self) -> String {
        format!("a cat with {} lives", self.lives)
    }
}

fn main() {
    let bubbles = Goldfish { age: 2 };
    let tom = Cat { lives: 9 };
    println!("{}", bubbles.intro());
    println!("{}", tom.intro());
}
```

Output:

```
this is a pet
this is a cat with 9 lives
```

Both use the default `intro`, but its `self.name()` runs `Cat`'s own `name` for `tom`.

## Try it

Predict the result. This program compiles (with warnings that some fields are never read) and prints three lines:

```rust
trait Alarm {
    fn sound(&self) -> String {
        "beep".to_string()
    }

    fn times(&self) -> u32 {
        1
    }

    fn ring(&self) -> String {
        format!("{} x{}", self.sound(), self.times())
    }
}

struct Clock {
    hour: u32,
}

struct Phone {
    volume: u32,
}

struct Watch {
    strap: u32,
}

impl Alarm for Clock {}

impl Alarm for Phone {
    fn sound(&self) -> String {
        "ding".to_string()
    }

    fn times(&self) -> u32 {
        self.volume
    }
}

impl Alarm for Watch {
    fn ring(&self) -> String {
        format!("{}!", self.sound())
    }
}

fn main() {
    let clock = Clock { hour: 6 };
    let phone = Phone { volume: 3 };
    let watch = Watch { strap: 20 };
    println!("{}", clock.ring());
    println!("{}", phone.ring());
    println!("{}", watch.ring());
}
```

Pick what each line prints, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each. Line 1 is `beep x1` (all defaults; the trap `beep x6` reads the unused `hour`). Line 2 is `ding x3`: the default `ring` calls `Phone`'s own `sound` and `times`; `beep x1` is the trap for a learner who thinks a default only calls defaults. Line 3 is `beep!`: `Watch`'s own `ring`, calling the default `sound`. Measured with cargo 1.90: the program prints `beep x1`, `ding x3`, `beep!` (with dead-code warnings for `hour` and `strap`); the Example prints its two lines.
