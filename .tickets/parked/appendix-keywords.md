## Essential Rust Keywords for Python Developers

### Variable and Mutability Keywords

```rust
// let — declare a variable (like Python assignment, but immutable by default)
let name = "Alice";          // Python: name = "Alice" (but mutable)
// name = "Bob";             // ❌ Compile error! Immutable by default

// mut — opt into mutability
let mut count = 0;           // Python: count = 0 (always mutable in Python)
count += 1;                  // ✅ Allowed because of `mut`

// const — compile-time constant (like Python's convention of UPPER_CASE, but enforced)
const MAX_SIZE: usize = 1024;   // Python: MAX_SIZE = 1024 (convention only)

// static — global variable (use sparingly; Python has module-level globals)
static VERSION: &str = "1.0";
```

### Ownership and Borrowing: `&`, `&mut` and `move`

```rust
// These have NO Python equivalents — they're Rust-specific concepts

// & — borrow (read-only reference)
fn print_name(name: &str) { }    // Python: def print_name(name: str) — but Python always passes the object itself,
                                 // and anyone holding it may mutate it

// &mut — mutable borrow
fn append(list: &mut Vec<i32>) { }  // Python: def append(lst: list) — always mutable in Python

// Moves — assigning transfers ownership (no keyword needed; never happens in Python)
let s1 = String::from("hello");
let s2 = s1;    // s1 is MOVED to s2 — s1 is no longer valid
// println!("{s1}");  // ❌ Compile error: value moved

// move — makes a closure (like a lambda) take ownership of what it uses
let greet = move || println!("{s2}");
greet();
```

### Type Definition Keywords

```rust
// struct — like a Python dataclass or NamedTuple
struct Point {               // @dataclass
    x: f64,                  // class Point:
    y: f64,                  //     x: float
}                            //     y: float

// enum — like Python's enum but MUCH more powerful (carries data)
enum Shape {                 // Closest: type Shape = Circle | Rectangle (dataclasses + match)
    Circle(f64),             // Each variant can hold different data
    Rectangle(f64, f64),
}

// impl — attach methods to a type (like defining methods in a class)
impl Point {                 // class Point:
    fn distance(&self) -> f64 {  //     def distance(self) -> float:
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// trait — like Python's ABC or Protocol (PEP 544), but unlike Protocol
// you must opt in: `impl Drawable for Point`
trait Drawable {             // class Drawable(Protocol):
    fn draw(&self);          //     def draw(self) -> None: ...
}

// type — type alias (like Python's `type` statement)
type UserId = i64;           // type UserId = int   (Python 3.12+)
```

### Control Flow Keywords

```rust
# let value = 2;
# let optional_value = Some(5);
# let collection = vec![1, 2, 3];
# let mut stack = vec![1, 2, 3];
# fn process(item: i32) { println!("{item}"); }
// match — exhaustive pattern matching (like Python 3.10+ match, but enforced)
match value {
    1 => println!("one"),
    2 | 3 => println!("two or three"),
    _ => println!("other"),          // _ = wildcard (like Python's case _:)
}

// if let — destructure + conditional (Pythonic: if (m := regex.match(s)):)
if let Some(x) = optional_value {
    println!("{}", x);
}

// loop — infinite loop (like while True:)
loop {
    break;  // Must break to exit
}

// for — iteration (the & means "don't consume the collection")
for item in &collection {            // for item in collection:
    println!("{}", item);
}

// while let — loop with destructuring
while let Some(item) = stack.pop() {
    process(item);
}
```

### Visibility Keywords

```rust
// pub — public (Python has no real private; uses _ convention)
pub fn greet() { }           // def greet():  — everything is "public" in Python

// pub(crate) — visible within the crate only
pub(crate) fn internal() { } // def _internal():  — single underscore convention

// (no keyword) — private to this module (and its child modules)
fn private_helper() { }      // def _private_helper():  — convention only

// In Python, "private" is a gentleman's agreement.
// In Rust, private is enforced by the compiler.
```
