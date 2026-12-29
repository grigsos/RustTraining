# Traits and generics

## Mini-lesson

**A trait is a list of methods a type promises to have.** It is like `typing.Protocol`, but
you must say `impl` out loud, and the compiler checks it before the program runs.

```rust
trait Area {
    fn area(&self) -> f64;              // required: no body
    fn describe(&self) -> String {      // default: types may keep or replace it
        format!("area {:.1}", self.area())
    }
}

struct Square(f64);                     // a "tuple struct": its field is `self.0`

impl Area for Square {
    fn area(&self) -> f64 { self.0 * self.0 }
}
```

**`derive` writes common traits for you**, much like `@dataclass`.

```rust
#[derive(Debug, Clone, PartialEq, PartialOrd)] // {:?}, .clone(), ==, < and >
struct Score { points: u32 }
```

**`Display` is `__str__`** and is always written by hand. It gives you `{}` and `.to_string()`.

```rust
use std::fmt;

impl fmt::Display for Score {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} points", self.points)   // `'_` is a lifetime: just copy it
    }
}
```

**Generics with bounds.** `<T: Bound>` accepts any type that implements the bound, and only
those. Inside the function you can do only what the bounds allow. Join bounds with `+`.

```rust
fn smaller<T: PartialOrd>(a: T, b: T) -> T {
    if a < b { a } else { b }
}

fn show(item: &impl Area) {}            // short for: fn show<T: Area>(item: &T)
```

The compiler makes a separate copy of a generic function for each type you use it with,
so there is no runtime cost.

**Trait objects.** To mix types in one list, use `Box<dyn Trait>`. A `Box` is a pointer to a
value on the heap, and `dyn` means the method is looked up while the program runs.

```rust
let shapes: Vec<Box<dyn Area>> = vec![Box::new(Square(2.0))];
for shape in &shapes { println!("{}", shape.describe()); }
```

## Exercises

Run one with `cargo test --offline -p traits-and-generics --test ex01` (then `ex02`, and so on).

| # | Topic | Level |
|---|-------|-------|
| 01 | Define and implement a trait | gentle |
| 02 | Default methods | gentle |
| 03 | `Display` and `derive` | easy |
| 04 | Generic functions with bounds | medium |
| 05 | `Box<dyn Trait>` | medium |

## Hints

<details><summary>01: hint 1</summary>

Each `speak` must return a `String`, not a `&str`.

</details>

<details><summary>01: hint 2</summary>

Use `format!` for the dog and `String::from` for the cat.

</details>

<details><summary>01: hint 3</summary>

`duet` is `format!("{}, {}", ..., ...)` with the two `speak()` calls.

</details>

<details><summary>02: hint 1</summary>

A default method can call `self.name()`.

</details>

<details><summary>02: hint 2</summary>

You cannot move `first` out of `&self`: return `self.first.clone()`.

</details>

<details><summary>02: hint 3</summary>

`Robot` writes `greet` again with `format!("BEEP. {} online.", self.name())`.

</details>

<details><summary>03: hint 1</summary>

Inside `fmt`, use `write!(f, ...)` with no semicolon.

</details>

<details><summary>03: hint 2</summary>

`a` is borrowed, so return `a.clone()` or `b.clone()`.

</details>

<details><summary>03: hint 3</summary>

`if old == new { ... } else { ... }`, and `{old}` works inside `format!`.

</details>

<details><summary>04: hint 1</summary>

Keep a `mut` variable and update it inside `for item in items`.

</details>

<details><summary>04: hint 2</summary>

For `largest`: `let mut best = *items.first()?;` (`?` returns `None` if empty).

</details>

<details><summary>04: hint 3</summary>

For `bracketed`: start with `String::new()` and `push_str(&format!("[{item}]"))`.

</details>

<details><summary>05: hint 1</summary>

`self.0` is the number inside `Flat` or `Percent`.

</details>

<details><summary>05: hint 2</summary>

`price.saturating_sub(n)` stops at 0. In `checkout`, update a running total.

</details>

<details><summary>05: hint 3</summary>

In `from_code`: `match code { "SALE" => Some(Box::new(Percent(20))), ... }`

</details>
