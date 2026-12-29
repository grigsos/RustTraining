## Algebraic Data Types vs Union Types

> **What you'll learn:** Rust enums with data vs Python `Union` types, exhaustive `match` vs `match/case`,
> guards and other pattern features, and `Option<T>` as a compile-time replacement for `None`.
>
> **Difficulty:** 🟡 Intermediate

Python 3.10 introduced `match` statements and the `Circle | Rectangle` way to write a union. Rust's enums go further —
each variant can carry different data, and the compiler ensures you handle every case.

### Union Types vs Data-Carrying Enums
```python
# Python — structural pattern matching (3.10+)
from dataclasses import dataclass


@dataclass
class Circle:
    radius: float

@dataclass
class Rectangle:
    width: float
    height: float

@dataclass
class Triangle:
    base: float
    height: float

type Shape = Circle | Rectangle | Triangle  # Type alias, Python 3.12+

def area(shape: Shape) -> float:
    match shape:
        case Circle(radius=r):
            return 3.14159 * r * r
        case Rectangle(width=w, height=h):
            return w * h
        case Triangle(base=b, height=h):
            return 0.5 * b * h
        # Miss a case and Python still runs this: area() just returns None.
        # A type checker can warn you, but only if you run one.
```

```rust
// Rust — enum variants carry data, compiler enforces exhaustive matching
enum Shape {
    Circle(f64),                // Circle carries radius
    Rectangle(f64, f64),        // Rectangle carries width, height
    Triangle { base: f64, height: f64 }, // Named fields also work
}

fn area(shape: &Shape) -> f64 {
    match shape {                   // shape is borrowed, so r, w, h are borrowed too
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rectangle(w, h) => w * h,
        Shape::Triangle { base, height } => 0.5 * base * height,
        // ❌ If you add Shape::Pentagon and forget to handle it here,
        //    the compiler refuses to build. No grep needed.
    }
}
# assert_eq!(area(&Shape::Rectangle(4.0, 6.0)), 24.0);
# assert_eq!(area(&Shape::Triangle { base: 3.0, height: 8.0 }), 12.0);
# assert!(area(&Shape::Circle(1.0)) > 3.14);
```

> **Key insight**: Rust's `match` is **exhaustive** — the compiler verifies you handle
> every variant. Add a new variant to an enum and the compiler tells you exactly which
> `match` blocks need updating. Python can check this too, with a type checker such as `ty`,
> but you have to ask for it. Rust checks every `match`, every time you build.

### Enums Replace Multiple Python Patterns

```python
# Python — several patterns that Rust enums replace:

# 1. String constants
STATUS_PENDING = "pending"
STATUS_ACTIVE = "active"
STATUS_CLOSED = "closed"

# 2. Python Enum (every member has the same shape)
from enum import Enum


class Status(Enum):
    PENDING = "pending"
    ACTIVE = "active"
    CLOSED = "closed"

# 3. Tagged unions (class + type field)
class Message:
    def __init__(self, kind: str, **data: object) -> None:
        self.kind = kind
        self.data = data
# Message(kind="text", content="hello")
# Message(kind="image", url="...", width=100)
```

```rust
// Rust — `enum` covers all three

// 1 and 2. Simple enum — no strings needed, the variant itself is the value
enum Status {
    Pending,
    Active,
    Closed,
}

// 3. Data-carrying enum (tagged union — type-safe!)
enum Message {
    Text(String),
    Image { url: String, width: u32, height: u32 },
    Quit,                    // No data
    Move { x: i32, y: i32 },
}
```

```mermaid
flowchart TD
    E["enum Message"] --> T["Text(String)<br/>🏷️ tag + a String"]
    E --> I["Image { url, width, height }<br/>🏷️ tag + 3 fields"]
    E --> Q["Quit<br/>🏷️ tag only, no data"]
    E --> M["Move { x, y }<br/>🏷️ tag + 2 fields"]
    style E fill:#d4edda,stroke:#28a745
    style T fill:#fff3cd
    style I fill:#fff3cd
    style Q fill:#fff3cd
    style M fill:#fff3cd
```

> **Memory insight**: Rust enums are "tagged unions". A value usually takes a small tag plus enough space for the largest variant. Sometimes the compiler needs no tag at all: `Option<&T>` is exactly as big as `&T`.
>
> 📌 **See also**: [Ch. 10 — Error Handling](ch10-error-handling.md) uses enums extensively — `Result<T, E>` and `Option<T>` are just enums with `match`.

To get the data out again, you `match`:

```rust
# enum Message {
#     Text(String),
#     Image { url: String, width: u32, height: u32 },
#     Quit,
#     Move { x: i32, y: i32 },
# }
fn process(msg: &Message) {
    match msg {
        Message::Text(content) => println!("Text: {content}"),
        Message::Image { url, width, height } => {
            println!("Image: {url} ({width}x{height})")
        }
        Message::Quit => println!("Quitting"),
        Message::Move { x, y } => println!("Moving to ({x}, {y})"),
    }
}

process(&Message::Text("hello".to_string()));  // Text: hello
process(&Message::Move { x: 3, y: 4 });        // Moving to (3, 4)
# process(&Message::Image { url: "a.png".to_string(), width: 1, height: 1 });
# process(&Message::Quit);
```

Enums can have methods as well: write an `impl Message { ... }` block, just as for a struct (Ch. 7).

***

## Exhaustive Pattern Matching

### Open-Ended Values
```python
# Python — the wildcard case is optional
def describe(value: int) -> str:
    match value:
        case 0:
            return "zero"
        case 1:
            return "one"
        # Forgot the default? Python returns None silently. Only a type checker like ty warns you.

describe(42)  # Returns None — a silent bug
```

```rust
// Rust — MUST handle every possible case
fn describe(value: i32) -> &'static str {   // &'static str = a text literal
    match value {
        0 => "zero",
        1 => "one",
        _ => "other",   // _ = catch-all (required for open-ended types)
        // Delete the `_` line and you get:
        // ❌ non-exhaustive patterns: `i32::MIN..=-1_i32` and `2_i32..=i32::MAX` not covered
    }
}

println!("{}", describe(42));  // other
```

### A Fixed Set of Variants

This is where Python has caught up a little. `assert_never` asks the type checker to prove
that no case is left over:

```python
# Python — exhaustive if you ask for it (assert_never: Python 3.11+)
from enum import Enum, auto
from typing import assert_never


class Color(Enum):
    RED = auto()
    GREEN = auto()
    BLUE = auto()

def color_hex(c: Color) -> str:
    match c:
        case Color.RED:
            return "#ff0000"
        case Color.GREEN:
            return "#00ff00"
        case Color.BLUE:
            return "#0000ff"
        case _:
            assert_never(c)
            # Add Color.YELLOW later → `ty check` complains HERE.
            # Python itself still starts, and only fails when a YELLOW arrives.
```

```rust
// Rust — exhaustive by default
enum Color { Red, Green, Blue }

fn color_hex(c: Color) -> &'static str {
    match c {
        Color::Red => "#ff0000",
        Color::Green => "#00ff00",
        Color::Blue => "#0000ff",
        // No _ needed — all variants covered
        // Add Color::Yellow later → compiler error HERE
    }
}
# assert_eq!(color_hex(Color::Red), "#ff0000");
# assert_eq!(color_hex(Color::Green), "#00ff00");
# assert_eq!(color_hex(Color::Blue), "#0000ff");
```

Two traps for beginners:

- **Avoid `_` on your own enums.** It also swallows variants you add later, so the helpful error never comes.
- **Write `Color::Red`, not `Red`.** A bare name is a new variable that matches anything, as in Python's `case red:`. The compiler catches this one for you.

### Pattern Matching Features
```rust
// Multiple values (like Python's case 1 | 2 | 3:)
let value = 7;
match value {
    1 | 2 | 3 => println!("small"),
    4..=9 => println!("medium"),    // Range patterns (Python has none)
    _ => println!("something else"),
}

// Guards (like Python's case t if t > 100:)
let temperature = 72;
match temperature {
    t if t > 100 => println!("boiling"),
    t if t < 0 => println!("freezing"),
    t => println!("normal: {t}°"),  // Still required: guards don't count as "covered"
}

// Nested destructuring
let player = ("Alice", (3, 0));
match player {
    (name, (0, 0)) => println!("{name} is at the start"),
    (name, (x, 0)) => println!("{name} is on the ground, x={x}"),
    (name, (x, y)) => println!("{name} is at x={x}, y={y}"),
}
```

Two more save a lot of typing. `..` skips the fields you don't need, and `matches!` turns a
pattern into a `bool`:

```python
# Python — isinstance plus a condition
from dataclasses import dataclass


@dataclass
class Image:
    url: str
    width: int
    height: int

msg = Image("cat.png", 1920, 1080)

match msg:
    case Image(width=w):            # Fields you don't name are ignored
        print(f"{w} pixels wide")

is_large = isinstance(msg, Image) and msg.width > 1000  # True
```

```rust
// Rust — `..` ignores the other fields, `matches!` gives true or false
enum Message {
    Text(String),
    Image { url: String, width: u32, height: u32 },
}

let msg = Message::Image { url: "cat.png".to_string(), width: 1920, height: 1080 };

match &msg {
    Message::Image { width, .. } => println!("{width} pixels wide"),
    Message::Text(_) => println!("just text"),
}

let is_large = matches!(msg, Message::Image { width, .. } if width > 1000);  // true
# assert!(is_large);
# let _ = Message::Text(String::new());
```

***

## Option for None Safety

`Option<T>` is the most important Rust enum for Python developers. It replaces
`None` with a type-safe alternative.

### None vs Option

```python
# Python — None is a value that can appear anywhere
def find_user(user_id: int) -> dict | None:
    users = {1: {"name": "Alice"}}
    return users.get(user_id)

user = find_user(999)
# user is None. `ty check` would flag the next line, but Python runs it anyway.
print(user["name"])  # 💥 TypeError at runtime
```

```rust,compile_fail,E0609
// Rust — Option<T> forces you to handle the None case
use std::collections::HashMap;

#[derive(Clone)]
struct User { name: String }

fn find_user(user_id: i64) -> Option<User> {
    let users = HashMap::from([(1, User { name: "Alice".to_string() })]);
    users.get(&user_id).cloned()   // get() lends you the user; cloned() makes a copy to return
}

let user = find_user(999);
println!("{}", user.name);  // ❌ Error: no field `name` on type `Option<User>`
```

An `Option<User>` is not a `User`. It is an enum with two variants, `Some(user)` and `None`,
and you have to open it before you can use what is inside. There are four common ways:

```rust
# use std::collections::HashMap;
# #[derive(Clone)]
# struct User { name: String }
# fn find_user(user_id: i64) -> Option<User> {
#     let users = HashMap::from([(1, User { name: "Alice".to_string() })]);
#     users.get(&user_id).cloned()
# }
// Method 1: match
match find_user(999) {
    Some(user) => println!("Found: {}", user.name),
    None => println!("Not found"),
}

// Method 2: if let (like Python's `if (user := find_user(1)) is not None:`)
if let Some(user) = find_user(1) {
    println!("Found: {}", user.name);
}

// Method 3: map + unwrap_or_else (transform, then fall back to a default)
let name = find_user(999)
    .map(|u| u.name)                            // |u| u.name is a lambda (Ch. 14)
    .unwrap_or_else(|| "Unknown".to_string());  // Only runs if there is no user

// Method 4: ? operator (in functions that return Option)
fn get_user_name(id: i64) -> Option<String> {
    let user = find_user(id)?;     // Returns None early if not found
    Some(user.name)
}
# assert_eq!(name, "Unknown");
# assert_eq!(get_user_name(1), Some("Alice".to_string()));
# assert_eq!(get_user_name(999), None);
```

### Option Methods — Python Equivalents

| Pattern | Python | Rust |
|---------|--------|------|
| Check if exists | `if x is not None:` | `if let Some(x) = opt {` or `opt.is_some()` |
| Default value | `x if x is not None else default` | `opt.unwrap_or(default)` |
| Default factory | `x if x is not None else compute()` | `opt.unwrap_or_else(\|\| compute())` |
| Transform if exists | `f(x) if x is not None else None` | `opt.map(f)` |
| Chain lookups (`find` may return `None` too) | `x.find() if x is not None else None` | `opt.and_then(\|x\| x.find())` |
| Crash if None | Implicit: `x.attr` raises `AttributeError` | Explicit: `opt.unwrap()` or `opt.expect("msg")` (panic) |
| Get or raise | `if x is None: raise ...` | `opt.ok_or(error)?` (Ch. 10) |

> **Key insight**: The Python shortcut `x or default` is not the same as `unwrap_or`. `or` also
> replaces `0`, `""` and `[]`: `0 or 5` is `5`, but `Some(0).unwrap_or(5)` is `0`. In Rust,
> only `None` counts as missing.

> **🔭 Looking ahead: Python's `??` (planned for 3.16)**
>
> Python plans an operator for exactly this. `x ?? default` gives you `default` only if `x` is `None`,
> so `0 ?? 5` stays `0`. The right side runs only when it is needed, just like
> `opt.unwrap_or_else(|| default)`. One difference remains: nothing makes you write the `??`, while
> Rust won't let you forget the `None`. Python 3.16 is still in alpha, so don't use this in real code yet.

> **🆕 Modern Corner: `let-else` (Rust 1.65+) and let chains (Rust 1.88+, edition 2024)**
>
> `let-else` is Python's `if user is None: return ...`, but the compiler makes sure you really do
> exit. A let chain joins several checks with `&&`, where you would otherwise nest one `if let` in another:
> ```rust
> # struct User { name: String, email: Option<String> }
> # fn find_user(id: i64) -> Option<User> {
> #     if id != 1 { return None; }
> #     Some(User { name: "Alice".to_string(), email: Some("alice@example.com".to_string()) })
> # }
> fn greet(id: i64) -> String {
>     let Some(user) = find_user(id) else {
>         return "Who are you?".to_string();   // Must leave the function here
>     };
>     format!("Hello, {}!", user.name)         // user is a plain User from here on
> }
>
> // Here User also has a field `email: Option<String>`
> if let Some(user) = find_user(1)
>     && let Some(email) = &user.email
>     && email.contains('@')
> {
>     println!("Writing to {email}");
> }
> # assert_eq!(greet(1), "Hello, Alice!");
> # assert_eq!(greet(2), "Who are you?");
> ```

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Ways to Pay</strong> (click to expand)</summary>

**Challenge**: Define an enum `Payment` with variants `Cash`, `Card { last4: String }` and `Voucher(u32)`. Write a method `fn describe(&self) -> String` using `match`, so that a loop over one of each prints `cash`, `card ending in 4242` and `voucher worth 25 euros`.

<details>
<summary>🔑 Solution</summary>

```rust
enum Payment {
    Cash,
    Card { last4: String },
    Voucher(u32),
}

impl Payment {
    fn describe(&self) -> String {
        match self {
            Payment::Cash => "cash".to_string(),
            Payment::Card { last4 } => format!("card ending in {last4}"),
            Payment::Voucher(euros) => format!("voucher worth {euros} euros"),
        }
    }
}

fn main() {
    let payments = [
        Payment::Cash,
        Payment::Card { last4: "4242".to_string() },
        Payment::Voucher(25),
    ];
    for payment in &payments {
        println!("{}", payment.describe());
    }
}
```

**Key takeaway**: One enum replaces three Python classes and the `isinstance()` checks. Add a variant without updating `describe()`, and it does not compile.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Discount Codes with Option</strong> (click to expand)</summary>

**Challenge**: A shop has two discount codes: `"SPRING"` gives 10 percent, and `"STAFF"` is valid but currently gives 0 percent.

1. Write `fn discount(code: &str) -> Option<u32>` that returns the percentage, or `None` for an unknown code.
2. Write `fn checkout(price: u32, code: &str) -> String` that returns `"You pay 180"` for price 200 and code `"SPRING"`, and `"Unknown code: OOPS"` for a code that does not exist.
3. In `main`, print the result for all three codes. Then print the discount for `"OOPS"` with a default of 0.

**Hint**: `match` works on a `&str`. In `checkout`, use `let-else` or a `match`, whichever you like.

<details>
<summary>🔑 Solution</summary>

```rust
fn discount(code: &str) -> Option<u32> {
    match code {
        "SPRING" => Some(10),
        "STAFF" => Some(0),
        _ => None,
    }
}

fn checkout(price: u32, code: &str) -> String {
    let Some(percent) = discount(code) else {
        return format!("Unknown code: {code}");
    };
    format!("You pay {}", price - price * percent / 100)
}

fn main() {
    println!("{}", checkout(200, "SPRING"));        // You pay 180
    println!("{}", checkout(200, "STAFF"));         // You pay 200
    println!("{}", checkout(200, "OOPS"));          // Unknown code: OOPS
    println!("{}", discount("OOPS").unwrap_or(0));  // 0
}
```

**Key takeaway**: `Some(0)` and `None` are different values. In Python, a quick `if not percent:` would have told your staff that their code does not exist.

</details>
</details>

***
