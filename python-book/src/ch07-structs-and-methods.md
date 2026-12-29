## Structs vs Classes

> **What you'll learn:** How a `struct` with `#[derive(...)]` replaces `@dataclass`, how `impl` blocks add methods,
> what `self`, `&self` and `&mut self` mean, the newtype pattern, and what to do without inheritance.
>
> **Difficulty:** 🟢 Beginner

A Python class holds data and behaviour in one block. Rust splits them: a `struct` lists the
fields, and an `impl` block next to it holds the methods. If you like `@dataclass`, you will
feel at home.

### Defining a Struct
```python
# Python — a dataclass
from dataclasses import dataclass


@dataclass
class Point:
    x: float
    y: float

p = Point(x=1.0, y=2.0)
print(p.x)                       # 1.0
print(p)                         # Point(x=1.0, y=2.0)
print(p == Point(1.0, 2.0))      # True
```

```rust
// Rust — a struct with derives
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

let p = Point { x: 1.0, y: 2.0 };           // Field names are required, and so is every field
println!("{}", p.x);                        // 1  (Python prints 1.0; use {:.1} to match)
println!("{p:?}");                          // Point { x: 1.0, y: 2.0 }
println!("{}", p == Point { x: 1.0, y: 2.0 });  // true
```

### What `#[derive(...)]` Does

`@dataclass` writes `__init__`, `__repr__` and `__eq__` for you. `#[derive(...)]` does the same
kind of work, but you list what you want. Without it, a struct can't be printed, compared or cloned.

| Derive | What you get | Python |
|--------|--------------|--------|
| `Debug` | Printing with `{:?}` | `__repr__` |
| `Clone` | An explicit copy with `.clone()` | `copy.deepcopy(x)` |
| `Copy` (with `Clone`) | Copies instead of moves; only if every field is `Copy` | — |
| `PartialEq` | `==` and `!=` | `__eq__` |
| `Default` | `Point::default()`, here with all zeros | Default field values |

Structs follow the ownership rules from Ch. 6. `Point` does not derive `Copy`, so `let q = p;` *moves* the
point and `p` is gone. Write `let q = p.clone();` to keep both.

***

## Adding Methods with impl

### Python Classes
```python
# Python — class with methods
from dataclasses import dataclass


@dataclass
class Rectangle:
    width: float
    height: float

    def area(self) -> float:
        return self.width * self.height

    @classmethod
    def square(cls, size: float) -> Rectangle:     # No quotes needed since 3.14
        return cls(size, size)

    def scale(self, factor: float) -> Rectangle:
        return Rectangle(self.width * factor, self.height * factor)

    def __str__(self) -> str:
        return f"Rectangle({self.width} x {self.height})"

r = Rectangle(10.0, 5.0)
print(r.area())         # 50.0
print(r)                # Rectangle(10.0 x 5.0)
print(r.scale(2.0))     # Rectangle(20.0 x 10.0)
print(Rectangle.square(3.0))  # Rectangle(3.0 x 3.0)
```

### Rust Structs
```rust
// Rust — struct + impl blocks (no inheritance!)
use std::fmt;

#[derive(Debug, Clone)]
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    // "Constructor" — associated function (no self)
    fn new(width: f64, height: f64) -> Self {   // Self = the type of this impl: Rectangle
        Rectangle { width, height }   // Field shorthand when names match
    }

    fn square(size: f64) -> Self {    // A second constructor
        Self::new(size, size)
    }

    fn area(&self) -> f64 {           // &self = just looking
        self.width * self.height
    }

    fn scale(&self, factor: f64) -> Rectangle {
        Rectangle::new(self.width * factor, self.height * factor)
    }
}

// Display is Rust's __str__ — it can't be derived, you write it yourself
impl fmt::Display for Rectangle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Rectangle({} x {})", self.width, self.height)   // like println!, but into f
    }
}

fn main() {
    let r = Rectangle::new(10.0, 5.0);
    println!("{}", r.area());        // 50
    println!("{r}");                 // Rectangle(10 x 5)
    println!("{}", r.scale(2.0));    // Rectangle(20 x 10)
    println!("{}", Rectangle::square(3.0));  // Rectangle(3 x 3)
#   assert_eq!(r.to_string(), "Rectangle(10 x 5)");
}
```

For now, treat the `impl fmt::Display` block as a recipe: copy it and change the `write!` line.
Ch. 12 explains `impl ... for ...`.

```mermaid
flowchart LR
    subgraph Python ["Python Object (Heap)"]
        PH["Rectangle object<br/>(refcount + type ptr)"] --> PD["attribute values<br/>(pointers)"]
        PD --> PW["width: float obj<br/>(24 bytes)"]
        PD --> PHT["height: float obj<br/>(24 bytes)"]
    end
    Python ~~~ Rust
    subgraph Rust ["Rust Struct (stored inline)"]
        RW["width: f64<br/>(8 bytes)"] --- RH["height: f64<br/>(8 bytes)"]
    end
    style Python fill:#ffeeba
    style Rust fill:#d4edda
```

> **Memory insight**: A Python `Rectangle` is a heap object that points to two separate float objects.
> A Rust `Rectangle` is exactly 16 bytes of data and nothing else. As a local variable it sits on the stack.

### Associated Functions vs Methods

The first parameter decides how you call a function in an `impl` block:

| In the `impl` block | Called | Python |
|---------------------|--------|--------|
| `fn new(...) -> Self` (no `self`) | `Rectangle::new(10.0, 5.0)` | `@classmethod` / `@staticmethod` |
| `fn area(&self)` | `r.area()` | Normal method |

`new` is only a convention, not a keyword. A struct can have several constructors with clear names, such
as `Rectangle::square(3.0)`, and that is also how you live without default arguments.

> **Privacy in one sentence**: fields and methods without `pub` can't be used outside their module, and
> the compiler enforces it, unlike Python's `_name` convention (more in [Ch. 11](ch11-crates-and-modules.md)).

***

## Methods: self vs &self vs &mut self

In Python, `self` can always be changed. In Rust, the signature tells the caller what will
happen to the object. It is the book from Ch. 6 again: **look**, **change** or **take**.

| Signature | Meaning | After the call, the caller... |
|-----------|---------|-------------------------------|
| `&self` | **Look**: borrow, read only | still has it, unchanged |
| `&mut self` | **Change**: borrow, may modify | still has it, maybe changed |
| `self` | **Take**: ownership moves in | no longer has it |

```python
# Python — all three methods look the same from outside
class Draft:
    def __init__(self) -> None:
        self.text = ""

    def length(self) -> int:           # Only looks
        return len(self.text)

    def add(self, more: str) -> None:  # Changes the object
        self.text += more

    def publish(self) -> str:          # Meant to be the last call, but nobody checks
        return self.text

draft = Draft()
draft.add("Hello")
print(draft.length())    # 5
post = draft.publish()
draft.add(" again")      # Oops: works, but the post is already out
```

```rust
// Rust — the signature says look, change or take
struct Draft {
    text: String,
}

impl Draft {
    fn new() -> Self {                  // No self: called as Draft::new()
        Draft { text: String::new() }
    }

    fn length(&self) -> usize {         // Look
        self.text.len()                 // (counts bytes, see Ch. 4)
    }

    fn add(&mut self, more: &str) {     // Change
        self.text.push_str(more);
    }

    fn publish(self) -> String {        // Take: the draft is gone afterwards
        self.text
    }
}

let mut draft = Draft::new();   // `mut`, because add() changes it
draft.add("Hello");
println!("{}", draft.length()); // 5
let post = draft.publish();
// draft.add(" again");         // ❌ Error: borrow of moved value: `draft`
println!("{post}");             // Hello
```

You write `draft.add(...)`, not `(&mut draft).add(...)`: for the value before the dot, Rust adds the
`&` or `&mut` for you.

### Two Errors You Will Meet

Forgetting `mut` on the variable:

```rust,compile_fail,E0596
struct Counter { count: u32 }

impl Counter {
    fn bump(&mut self) { self.count += 1; }
}

let counter = Counter { count: 0 };
counter.bump();   // ❌ Error: cannot borrow `counter` as mutable
                  //    help: consider changing this to be mutable: `mut counter`
```

Returning a field from a `&self` method. You are only looking, so you can't give the field away:

```rust,compile_fail,E0507
struct User { name: String }

impl User {
    fn name(&self) -> String {
        self.name   // ❌ Error: cannot move out of `self.name` which is behind a shared reference
    }
}
```

The fix is to hand out a view: `fn name(&self) -> &str { &self.name }`. The struct keeps its String.

> **Key insight**: Start with `&self`. Move to `&mut self` when the compiler says you need it, and use plain
> `self` only when the object should not be used afterwards.

***

## Struct Update Syntax

To build a struct that differs in one or two fields, let `..` fill in the rest:

```python
# Python — dataclasses.replace
from dataclasses import dataclass, replace


@dataclass
class Settings:
    host: str
    port: int
    debug: bool

base = Settings(host="localhost", port=8080, debug=False)
dev = replace(base, debug=True)
print(dev)  # Settings(host='localhost', port=8080, debug=True)
```

```rust
// Rust — struct update syntax
#[derive(Debug, Clone)]
struct Settings {
    host: String,
    port: u16,
    debug: bool,
}

let base = Settings { host: "localhost".to_string(), port: 8080, debug: false };
let dev = Settings { debug: true, ..base.clone() };  // `..` comes last: "the rest from here"
println!("{dev:?}");  // Settings { host: "localhost", port: 8080, debug: true }
println!("{base:?}"); // Still usable, thanks to clone()
```

With a plain `..base`, the `host` String would move out of `base`, and you could no longer use `base` as a whole.

***

## The Newtype Pattern

A user ID and an order ID are both numbers, and sooner or later somebody swaps them. A *newtype* is
a struct with one unnamed field that gives a plain value its own type:

```python
# Python — NewType: checked by ty, gone at runtime
from typing import NewType

UserId = NewType("UserId", int)
OrderId = NewType("OrderId", int)

def cancel_order(order: OrderId) -> str:
    return f"Order {order} cancelled"

user = UserId(7)
order = OrderId(42)
print(cancel_order(order))   # Order 42 cancelled
# cancel_order(user)         # ty reports an error, but Python would run it
```

```rust
// Rust — newtype: a tuple struct with one field
#[derive(Debug, Clone, Copy, PartialEq)]
struct UserId(u64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct OrderId(u64);

fn cancel_order(order: OrderId) -> String {
    format!("Order {} cancelled", order.0)   // .0 = the first (and only) field
}

let user = UserId(7);
let order = OrderId(42);
println!("{}", cancel_order(order));   // Order 42 cancelled
// cancel_order(user);                 // ❌ Error: expected `OrderId`, found `UserId`
println!("{user:?}");                  // UserId(7)
# assert_eq!(std::mem::size_of::<UserId>(), 8);
```

The wrapper takes no extra memory: a `UserId` is the same 8 bytes as a `u64`. A newtype can also
have its own `impl` block, so it is a good home for checks such as "an email must contain an @".

***

## No Inheritance — Composition Instead

Rust structs can't inherit from each other. To reuse a struct, put it inside another one:
"has a" instead of "is a".

```python
# Python — inheritance: an ElectricCar IS a Car
class Car:
    def __init__(self, name: str) -> None:
        self.name = name

    def describe(self) -> str:
        return f"This is {self.name}"

class ElectricCar(Car):
    def __init__(self, name: str, battery_kwh: int) -> None:
        super().__init__(name)
        self.battery_kwh = battery_kwh

    def describe(self) -> str:
        return f"{super().describe()} with {self.battery_kwh} kWh"

print(ElectricCar("Zoe", 52).describe())  # This is Zoe with 52 kWh
```

```rust
// Rust — composition: an ElectricCar HAS a Car
struct Car {
    name: String,
}

impl Car {
    fn describe(&self) -> String {
        format!("This is {}", self.name)
    }
}

struct ElectricCar {
    car: Car,              // A struct inside a struct
    battery_kwh: u32,
}

impl ElectricCar {
    fn describe(&self) -> String {
        format!("{} with {} kWh", self.car.describe(), self.battery_kwh)  // No super(): ask the inner Car
    }
}

let zoe = ElectricCar { car: Car { name: "Zoe".to_string() }, battery_kwh: 52 };
println!("{}", zoe.describe());  // This is Zoe with 52 kWh
```

Nothing is inherited: `zoe.name` does not exist, you write `zoe.car.name`. That is more typing, but
you can always see where a method comes from.

The other use of inheritance is treating different types alike, such as calling `speak()` on every
`Animal`. Rust does that with *traits*, which are close to Python's abstract base classes.

> **Mental model**: Python says "inherit behavior". Rust says "implement contracts".
> The result is similar, but Rust avoids the diamond problem and fragile base class issues.

> 📌 **See also**: [Ch. 12 — Traits and Generics](ch12-traits-and-generics.md) covers writing your own traits, and lists that mix different types (`dyn`).

***

## Key Mapping: Python Dunder Methods → Rust Traits

`Debug`, `Display` and `PartialEq` are all traits. Use this table to look up the others when you need them:

| Python | Rust | Purpose |
|--------|------|---------|
| `__init__` | `fn new()` (convention) | Constructor |
| `__str__` | `impl Display` | Human-readable string |
| `__repr__` | `#[derive(Debug)]` | Debug representation |
| `__eq__` | `#[derive(PartialEq)]` | Equality comparison |
| `__hash__` | `#[derive(PartialEq, Eq, Hash)]` | Hashable (for `HashMap` keys / `HashSet`); not with float fields |
| `__lt__`, `__le__`, etc. | `#[derive(PartialEq, PartialOrd)]` | `<`, `<=`, field by field from the top |
| Sorting with `sorted()` | Add `Eq` and `Ord` to those two | Needed by `.sort()`; not with float fields |
| `__add__` | `impl Add` | `+` operator |
| `__iter__` | `impl IntoIterator` | Can be used in a `for` loop |
| `__next__` | `impl Iterator` | Produces the next item |
| `__len__` | `.len()` method | Length |
| `__getitem__` | `impl Index` | Indexing with `[]` |
| `__contains__` | `.contains()` method | `in` operator |
| `__enter__`/`__exit__` | `impl Drop` | Cleanup runs when the owner goes out of scope, no `with` needed |

> **Why not with floats?** `NaN` is not equal to itself, so `f64` has `PartialEq` but not `Eq`.
> A struct with an `f64` field, like `Rectangle`, can't be a `HashMap` key.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A Coffee Card</strong> (click to expand)</summary>

**Challenge**: A café gives a free coffee after 5 stamps. Write a struct `CoffeeCard` with an `owner` (`String`) and `stamps` (`u32`), and choose `&self`, `&mut self` or `self` for each method:

1. `CoffeeCard::new(owner)` takes a `&str` and starts with 0 stamps
2. `stamp` adds one stamp
3. `is_full` says whether there are at least 5 stamps
4. `redeem` returns `"Free coffee for Ada!"` and uses up the card, so nobody can redeem it twice
5. `println!("{card}")` prints `Ada: 3/5`

**Hint**: Look, change or take? For number 5, copy the `impl fmt::Display` recipe from `Rectangle`.

<details>
<summary>🔑 Solution</summary>

```rust
use std::fmt;

struct CoffeeCard {
    owner: String,
    stamps: u32,
}

impl CoffeeCard {
    fn new(owner: &str) -> Self {
        CoffeeCard { owner: owner.to_string(), stamps: 0 }
    }

    fn stamp(&mut self) {           // Change
        self.stamps += 1;
    }

    fn is_full(&self) -> bool {     // Look
        self.stamps >= 5
    }

    fn redeem(self) -> String {     // Take
        format!("Free coffee for {}!", self.owner)
    }
}

impl fmt::Display for CoffeeCard {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}/5", self.owner, self.stamps)
    }
}

fn main() {
    let mut card = CoffeeCard::new("Ada");
    while !card.is_full() {
        card.stamp();
        println!("{card}");              // Ada: 1/5 ... Ada: 5/5
    }
    println!("{}", card.redeem());       // Free coffee for Ada!
    // println!("{}", card.redeem());    // ❌ Error: use of moved value: `card`
}
```

**Key takeaway**: `redeem(self)` makes "only once" a compile-time rule. In Python you would need a `redeemed` flag and a check at runtime.

</details>
</details>

***
