## Traits vs Duck Typing

> **What you'll learn:** Traits as explicit contracts (vs Python duck typing), what `impl Trait for Type` means,
> `Protocol` and ABCs vs traits, generics with trait bounds, `impl Trait` vs `dyn Trait` and how to choose,
> and the common std traits.
>
> **Difficulty:** 🟡 Intermediate

This is where Rust's type system really shines for Python developers. Python's
"duck typing" says: "if it walks like a duck and quacks like a duck, it's a duck."
Rust's traits say: "tell me which duck behaviors you need, and I'll check them at compile time."

```python
# Python — duck typing: anything with the right methods works
import math


class Circle:
    def __init__(self, radius):
        self.radius = radius

    def area(self):
        return math.pi * self.radius ** 2

class Square:
    def __init__(self, side):
        self.side = side

    def area(self):
        return self.side ** 2

class Dog:
    def bark(self):
        return "Woof!"

def print_area(shape):
    print(f"Area: {shape.area():.2f}")

print_area(Circle(5.0))   # Area: 78.54
print_area(Square(3.0))   # Area: 9.00
# print_area(Dog())       # 💥 AttributeError, but only when this line runs
```

```rust
// Rust — a trait makes the "duck" contract explicit
trait HasArea {
    fn area(&self) -> f64;      // No body: every type must write its own
}

struct Circle { radius: f64 }
struct Square { side: f64 }

impl HasArea for Circle {       // "Circle fulfils the HasArea contract, like this"
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl HasArea for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

fn print_area(shape: &impl HasArea) {     // "a reference to any type that has HasArea"
    println!("Area: {:.2}", shape.area());
}

print_area(&Circle { radius: 5.0 });   // Area: 78.54
print_area(&Square { side: 3.0 });     // Area: 9.00
// print_area(&Dog {});                // ❌ Error: the trait bound `Dog: HasArea` is not satisfied
```

### Reading `impl Trait for Type`

You have now seen two kinds of `impl` block:

| You write | Meaning |
|-----------|---------|
| `impl Circle { ... }` | Circle's own methods (Ch. 7) |
| `impl HasArea for Circle { ... }` | Circle's version of the methods that `HasArea` asks for |

The second one is a promise, and the compiler checks it: if you forget a method or get its signature
wrong, the program does not compile. It also explains the recipe from Ch. 7: `impl fmt::Display for Rectangle`
says "Rectangle fulfils the `Display` contract", and `Display` asks for one method, `fmt`.

### Default Methods

A trait method can have a body. Types get it for free, and can still write their own version:

```rust
trait Animal {
    fn name(&self) -> String;           // Required

    fn describe(&self) -> String {      // Default: may be replaced
        format!("This is {}", self.name())
    }
}

struct Dog;                             // A struct without fields
struct Cat;

impl Animal for Dog {
    fn name(&self) -> String { "Rex".to_string() }
}

impl Animal for Cat {
    fn name(&self) -> String { "Tom".to_string() }
    fn describe(&self) -> String { "The cat ignores you".to_string() }
}

println!("{}", Dog.describe());   // This is Rex
println!("{}", Cat.describe());   // The cat ignores you
```

> **Key insight**: Python's duck typing finds a missing method at runtime. Rust's traits find it at
> compile time. The price is that somebody has to write the `impl`.

***

## Protocols (PEP 544) vs Traits

Python has two ways to write a contract down. An abstract base class (ABC) needs you to inherit
from it. A `Protocol` only asks for matching methods. A trait sits in between: you must
opt in, as with an ABC, but in a separate `impl` block, without inheritance.

```python
# Python — Protocol: matching methods are enough
from typing import Protocol


class Printable(Protocol):
    def describe(self) -> str: ...

class User:                            # Does not mention Printable
    def __init__(self, name: str) -> None:
        self.name = name

    def describe(self) -> str:
        return f"User({self.name})"

def show(item: Printable) -> None:
    print(item.describe())

show(User("Alice"))   # User(Alice)
# show(42)            # ty reports an error; Python runs it and crashes
```

```rust,compile_fail,E0277
// Rust — a matching method is NOT enough
trait Printable {
    fn describe(&self) -> String;
}

struct User { name: String }

impl User {                            // User's own method, not the trait's
    fn describe(&self) -> String {
        format!("User({})", self.name)
    }
}

fn show(item: &impl Printable) {
    println!("{}", item.describe());
}

show(&User { name: "Alice".to_string() });
// ❌ Error: the trait bound `User: Printable` is not satisfied
```

The fix is to change `impl User` to `impl Printable for User`.

### Comparison Table

| Feature | Python ABC | Python Protocol | Rust Trait |
|---------|------------|-----------------|------------|
| How a type joins | Inherit from it | Just have the methods | Write `impl Trait for Type` |
| Missing method found | When you create the object (`ty` sees it earlier) | By a type checker (`ty`), not at runtime | At compile time, always |
| Default methods | ✅ | Only if you subclass the Protocol | ✅ |
| Several per type | ✅ | ✅ | ✅ |
| Works for types you didn't write | With `register()`: unchecked, and `ty` doesn't accept it | ✅ if the methods match | ✅ if the trait is yours |

The last row is special: you can give *existing* types new methods, even built-in ones.

```rust
trait Shout {
    fn shout(&self) -> String;
}

impl Shout for str {              // str is not ours, but Shout is
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

println!("{}", "hello".shout());  // HELLO!
```

To call a trait's methods, the trait must be in scope. If `Shout` lives in another module, you need a `use` line
for it, or you get "no method named `shout` found".

The trait or the type must come from your own crate (this is called the *orphan rule*). So you can't write
`impl Display for Vec<i32>`: both belong to the standard library. Wrap the `Vec` in a newtype (Ch. 7) instead.

***

## Generic Constraints

A generic function works for many types. Python 3.12+ and Rust write this almost the same way:

```python
# Python 3.12+ — [T] declares a type parameter
from collections.abc import Sequence
from typing import SupportsFloat


def first[T](items: Sequence[T]) -> T | None:
    return items[0] if items else None

def average[T: SupportsFloat](items: Sequence[T]) -> float:   # T needs __float__
    return sum(float(x) for x in items) / len(items)

print(first(["a", "b"]))        # a
print(average([1, 2, 6]))       # 3.0
```

```rust
// Rust — <T> declares a type parameter
fn first<T>(items: &[T]) -> Option<&T> {
    items.first()
}

fn average<T: Into<f64> + Copy>(items: &[T]) -> f64 {   // T converts to f64 and can be copied
    let mut sum = 0.0;
    for &item in items {           // &item: take the value out of the reference (needs Copy)
        sum += item.into();        // into() = convert, see Ch. 13
    }
    sum / items.len() as f64       // Empty slice: NaN, where Python raises an error
}

println!("{:?}", first(&["a", "b"]));     // Some("a")
println!("{:.1}", average(&[1, 2, 6]));   // 3.0  (i32 works; i64 doesn't, it may not fit exactly)
```

`T: Into<f64> + Copy` is a *trait bound*: "any `T`, as long as it has these traits". The `+` means "and".

### No Bound, No Methods

Without a bound, Rust assumes nothing about `T`. You can move it or borrow it, but not much more:

```rust,compile_fail,E0369
fn larger<T>(a: T, b: T) -> T {
    if a > b { a } else { b }   // ❌ Error: binary operation `>` cannot be applied to type `T`
}
```

The compiler tells you what to add: `PartialOrd`, the trait behind `<` and `>`. With
`fn larger<T: PartialOrd>(a: T, b: T) -> T` it works for numbers, strings and anything else you can compare.

### Three Ways to Write a Bound

```rust
use std::fmt::{Debug, Display};

fn show(item: &impl Display) {               // Short: fine for simple cases
    println!("{item}");
}

fn show_pair<T: Display>(a: &T, b: &T) {     // Named: a and b must be the SAME type
    println!("{a} and {b}");
}

fn show_twice<T>(item: &T)                   // where: for long lists of bounds
where
    T: Display + Debug,
{
    println!("{item} {item:?}");
}

show(&42);            // 42
show_pair(&1, &2);    // 1 and 2
show_twice(&"hi");    // hi "hi"
```

### Generics Quick Reference

| Python | Rust | Notes |
|--------|------|-------|
| `def f[T](x: T)` | `fn f<T>(x: T)` | Any type |
| `def f[T: X](x: T)` | `fn f<T: X>(x: T)` | Only types that have `X` |
| `class Box[T]` | `struct Box<T>` | Generic type |
| `int \| str` | an `enum` (Ch. 8) | No unions made on the spot |
| `T \| None` | `Option<T>` | An ordinary generic enum |
| `Sequence[T]` | `&[T]` | Borrowed slice |
| `Callable[[A], R]` | `impl Fn(A) -> R` | Function trait, see Ch. 14 |

Old Python code writes `T = TypeVar("T")` on its own line instead of `[T]`.

***

## Static vs Dynamic Dispatch

When you call `animal.speak()`, something has to pick the right `speak`. Python always looks it up at
runtime. In Rust you choose:

- **`impl Trait` and `<T: Trait>`: static dispatch.** The compiler makes a separate copy of the function for each type you use.
- **`dyn Trait`: dynamic dispatch.** There is one function, and the method is looked up at runtime, much as in Python.

```mermaid
flowchart TB
    subgraph Static ["Static dispatch: impl Trait or T: Trait"]
        G["fn greet(a: &impl Animal)"] --> M1["Compiled: greet for Dog"]
        G --> M2["Compiled: greet for Cat"]
        M1 --> O1["Calls Dog's speak() directly"]
        M2 --> O2["Calls Cat's speak() directly"]
    end
    subgraph Dynamic ["Dynamic dispatch: dyn Trait"]
        D["fn greet(a: &dyn Animal)<br/>compiled once"] --> VT["Method table (vtable)<br/>looked up at runtime"]
        VT --> I1["Dog's speak()"]
        VT --> I2["Cat's speak()"]
    end
    Static ~~~ Dynamic
    style Static fill:#d4edda
    style Dynamic fill:#fff3cd
```

### A List of Different Types

A Python list can hold a dog and a cat. A Rust `Vec` holds one type, and `Dog` and `Cat` are two.
`Box<dyn Animal>` solves this: it means "some animal, I don't care which".

```python
# Python — a mixed list needs nothing special
from abc import ABC, abstractmethod


class Animal(ABC):
    @abstractmethod
    def speak(self) -> str: ...

class Dog(Animal):
    def speak(self) -> str:
        return "Woof!"

class Cat(Animal):
    def speak(self) -> str:
        return "Meow!"

animals: list[Animal] = [Dog(), Cat()]
for animal in animals:
    print(animal.speak())     # Woof!  then  Meow!
```

```rust
// Rust — a mixed list needs Box<dyn Trait>
trait Animal {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat;

impl Animal for Dog {
    fn speak(&self) -> String { "Woof!".to_string() }
}

impl Animal for Cat {
    fn speak(&self) -> String { "Meow!".to_string() }
}

let animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];
for animal in &animals {
    println!("{}", animal.speak());   // Woof!  then  Meow!
}
```

Why the `Box`? Items in a `Vec` must all have the same size, and a `Dog` may be bigger than a `Cat`.
A `Box` puts the value on the heap and owns it, so the `Vec` only stores pointers of equal size. That is
how a Python list works all the time. [Ch. 15](ch15-lifetimes-and-smart-pointers.md) has more on `Box`. If you only look at the value, `&dyn Animal` is enough.

### Which One Should I Use?

| Situation | Use |
|-----------|-----|
| A function takes one value that has a trait | `&impl Trait` |
| Two parameters must be the same type, or you return the type you got | `<T: Trait>` |
| A list with different types in it | `Vec<Box<dyn Trait>>` |
| The type is only known at runtime, such as from a config file | `Box<dyn Trait>` |
| You know all the types, and the list will not grow | An `enum` with `match` (Ch. 8) |

> **Rule of thumb**: Start with `impl Trait`. Switch to `dyn Trait` when one variable or one list must
> hold different types.

A function that must accept items from such a list takes `&dyn Trait`, and you call it with `f(item.as_ref())`.
`&impl Trait` does not accept them.

The same rule holds for return types. `fn pick() -> impl Animal` must always return the same type. If one
branch returns a `Dog` and the other a `Cat`, you need `Box<dyn Animal>`.

Not every trait can be used with `dyn`. A trait with a method that returns `Self`, such as `Clone`, can't:
behind `dyn`, nobody knows what `Self` is. The compiler then says the trait is not *dyn compatible*
(older texts say "object safe").

***

## Common Standard Library Traits

These are Rust's version of Python's "dunder methods" — they define how types
behave in common situations.

### Comparison Traits

```rust
// PartialEq — like __eq__          Eq — a promise that x == x is always true
// PartialOrd — like __lt__ etc.    Ord — any two values can be put in order

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Student {
    name: String,
    grade: i32,
}

let mut students = vec![
    Student { name: "Charlie".to_string(), grade: 85 },
    Student { name: "Alice".to_string(), grade: 92 },
];
students.sort();                      // Needs Ord: compares name first, then grade (field order)
println!("{}", students[0].name);     // Alice
```

> **Why not with floats?** `NaN` is not equal to itself, so `f64` has `PartialEq` but not `Eq`.
> A struct with an `f64` field can't derive `Eq`, `Ord` or `Hash`, and so can't be a `HashMap` key.

### Operator Overloading: `__add__` → `impl Add`

```python
# Python — __add__
class Vec2:
    def __init__(self, x: float, y: float) -> None:
        self.x, self.y = x, y

    def __add__(self, other):         # Not annotated: anything gets in
        return Vec2(self.x + other.x, self.y + other.y)

c = Vec2(1.0, 2.0) + Vec2(3.0, 4.0)
print(c.x, c.y)                       # 4.0 6.0
# Vec2(1.0, 2.0) + 3                  # 💥 AttributeError at runtime
```

```rust
// Rust — impl Add
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Vec2 { x: f64, y: f64 }

impl Add for Vec2 {
    type Output = Vec2;               // What does + return?

    fn add(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x + other.x, y: self.y + other.y }
    }
}

let c = Vec2 { x: 1.0, y: 2.0 } + Vec2 { x: 3.0, y: 4.0 };
println!("{c:?}");                    // Vec2 { x: 4.0, y: 6.0 }
// c + 3                              // ❌ Error: mismatched types: expected `Vec2`, found integer
```

### Iterator and Associated Types

`type Output` above is an *associated type*: a blank in the trait that each `impl` fills in.
`Iterator` has one too. `type Item` says what the loop gives you:

```python
# Python — __iter__ and __next__
class Countdown:
    def __init__(self, value: int) -> None:
        self.value = value

    def __iter__(self) -> Countdown:
        return self

    def __next__(self) -> int:        # ty checks the int, Python itself does not
        if self.value == 0:
            raise StopIteration
        self.value -= 1
        return self.value + 1

for n in Countdown(3):
    print(n)                          # 3, 2, 1
```

```rust
// Rust — impl Iterator
struct Countdown { value: i32 }

impl Iterator for Countdown {
    type Item = i32;                  // This iterator yields i32 values

    fn next(&mut self) -> Option<i32> {
        if self.value == 0 {
            return None;              // Like raise StopIteration
        }
        self.value -= 1;
        Some(self.value + 1)
    }
}

for n in (Countdown { value: 3 }) {
    println!("{n}");                  // 3, 2, 1
}
```

### Common Traits at a Glance

You don't need to learn this table. Come back when you miss a dunder method.

| Python | Rust | Purpose |
|--------|------|---------|
| `__str__` | `Display` (write it yourself) | Human-readable string |
| `__repr__` | `Debug` (derive) | Debug string |
| `__eq__` | `PartialEq`, `Eq` (derive) | `==` and `!=` |
| `__lt__`, `__le__`, etc. | `PartialOrd` (derive, with `PartialEq`) | `<`, `<=`, field by field from the top |
| Sorting with `sorted()` | `Ord` (derive, with the three above) | Needed by `.sort()`; not with float fields |
| `__hash__` | `Hash` (derive, with `PartialEq` and `Eq`) | `HashMap` keys, `HashSet`; not with float fields |
| `copy.copy` / `copy.deepcopy` | `Clone` (derive) | Explicit copy with `.clone()`; the type decides how deep |
| (no equivalent) | `Copy` (derive, with `Clone`) | Copies instead of moves, for small simple types |
| Default field values | `Default` (derive) | `Type::default()`: `0`, `""`, `false`; for other values, write the `impl` yourself |
| `__init__` overloads | `From` / `Into` | Type conversions (Ch. 13) |
| `__next__` | `Iterator` | Produces the next item |
| `__iter__` | `IntoIterator` | Can be used in a `for` loop |
| `__add__`, `__sub__`, `__mul__` | `Add`, `Sub`, `Mul` | Operators |
| `__getitem__` | `Index` | Indexing with `[]` |
| `__enter__` / `__exit__` | `Drop` | Cleanup when the owner goes out of scope, no `with` needed |
| (no equivalent) | `Deref` | Lets a `Box<T>` be used like a `T` ([Ch. 15](ch15-lifetimes-and-smart-pointers.md)) |
| (no equivalent) | `Send` / `Sync` | Safe to use from several threads |

Three dunders are not traits but ordinary functions or methods, by convention: `__init__` is `new()`,
`__len__` is `.len()`, and `__contains__` is `.contains()`.

> 📌 **See also**: [Ch. 13 — From and Into Traits](ch13-from-and-into-traits.md) covers the conversion traits (`From`, `Into`, `TryFrom`) in depth.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Generic Summary Trait</strong> (click to expand)</summary>

**Challenge**: Build a small news feed.

1. Define a trait `Summary` with a method `fn summarize(&self) -> String`
2. Implement it for `Article { title: String, body: String }` (title and the first 20 characters of the body) and `Tweet { username: String, content: String }`
3. Write `notify`, which takes one item of either type and prints its summary
4. Write `print_feed`, which takes a list with articles *and* tweets, and prints every summary

**Hint**: One of the two functions needs `impl`, the other needs `dyn`. For the first 20 characters, use `.chars().take(20).collect()`; slicing with `[..20]` panics if byte 20 is in the middle of a character.

<details>
<summary>🔑 Solution</summary>

```rust
trait Summary {
    fn summarize(&self) -> String;
}

struct Article { title: String, body: String }
struct Tweet { username: String, content: String }

impl Summary for Article {
    fn summarize(&self) -> String {
        let preview: String = self.body.chars().take(20).collect();
        format!("{} — {}...", self.title, preview)
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
}

fn notify(item: &impl Summary) {              // One item: impl
    println!("📢 {}", item.summarize());
}

fn print_feed(items: &[Box<dyn Summary>]) {   // Mixed list: dyn
    for item in items {
        println!("- {}", item.summarize());
    }
}

fn main() {
    let article = Article {
        title: "Rust is great".to_string(),
        body: "Here is why Python developers like Rust".to_string(),
    };
    let tweet = Tweet {
        username: "rustacean".to_string(),
        content: "Just shipped my first crate!".to_string(),
    };
    notify(&article);   // 📢 Rust is great — Here is why Python d...
    notify(&tweet);     // 📢 @rustacean: Just shipped my first crate!

    let feed: Vec<Box<dyn Summary>> = vec![Box::new(article), Box::new(tweet)];
    print_feed(&feed);
}
```

**Key takeaway**: `&impl Summary` plays the role of a Python `Protocol` parameter, and `Vec<Box<dyn Summary>>` that of a `list[Summary]`. In both cases a type without the trait is a compile error, not a runtime `AttributeError`.

</details>
</details>

***
