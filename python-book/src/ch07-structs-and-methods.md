## Structs vs Classes

### Python Classes
```python
# Python — class with __init__, methods, properties
from dataclasses import dataclass

@dataclass
class Rectangle:
    width: float
    height: float

    def area(self) -> float:
        return self.width * self.height

    def perimeter(self) -> float:
        return 2.0 * (self.width + self.height)

    def scale(self, factor: float) -> "Rectangle":
        return Rectangle(self.width * factor, self.height * factor)

    def __str__(self) -> str:
        return f"Rectangle({self.width} x {self.height})"

r = Rectangle(10.0, 5.0)
print(r.area())         # 50.0
print(r)                # Rectangle(10.0 x 5.0)
```

### Rust Structs
```rust
// Rust — struct + impl blocks (no inheritance!)
#[derive(Debug, Clone)]
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    // "Constructor" — associated function (no self)
    fn new(width: f64, height: f64) -> Self {
        Rectangle { width, height }   // Field shorthand when names match
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }

    fn scale(&self, factor: f64) -> Rectangle {
        Rectangle::new(self.width * factor, self.height * factor)
    }
}

// Display trait = Python's __str__
impl std::fmt::Display for Rectangle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rectangle({} x {})", self.width, self.height)
    }
}

fn main() {
    let r = Rectangle::new(10.0, 5.0);
    println!("{}", r.area());    // 50.0
    println!("{}", r);           // Rectangle(10 x 5)
}
```

```mermaid
flowchart LR
    subgraph Python ["Python Object (Heap)"]
        PH["PyObject Header<br/>(refcount + type ptr)"] --> PW["width: float obj"]
        PH --> PHT["height: float obj"]
        PH --> PD["__dict__"]
    end
    Python ~~~ Rust
    subgraph Rust ["Rust Struct (Stack)"]
        RW["width: f64<br/>(8 bytes)"] --- RH["height: f64<br/>(8 bytes)"]
    end
    style Python fill:#ffeeba
    style Rust fill:#d4edda
```

> **Memory insight**: A Python `Rectangle` object has a 56-byte header + separate heap-allocated float objects. A Rust `Rectangle` is exactly 16 bytes on the stack — no indirection, no GC pressure.
>
> 📌 **See also**: [Ch. 12 — Traits and Generics](ch12-traits-and-generics.md) covers implementing traits like `Display`, `Debug`, and operator overloading for your structs.

### Key Mapping: Python Dunder Methods → Rust Traits

| Python | Rust | Purpose |
|--------|------|---------|
| `__str__` | `impl Display` | Human-readable string |
| `__repr__` | `#[derive(Debug)]` | Debug representation |
| `__eq__` | `#[derive(PartialEq)]` | Equality comparison |
| `__hash__` | `#[derive(Hash)]` | Hashable (for dict keys / HashSet) |
| `__lt__`, `__le__`, etc. | `#[derive(PartialOrd, Ord)]` | Ordering |
| `__add__` | `impl Add` | `+` operator |
| `__iter__` | `impl Iterator` | Iteration |
| `__len__` | `.len()` method | Length |
| `__enter__`/`__exit__` | RAII + `impl Drop` | Automatic cleanup; no direct equivalent of context manager's two-phase protocol |
| `__init__` | `fn new()` (convention) | Constructor |
| `__getitem__` | `impl Index` | Indexing with `[]` |
| `__contains__` | `.contains()` method | `in` operator |

### No Inheritance — Composition Instead
```python
# Python — inheritance
class Animal:
    def __init__(self, name: str):
        self.name = name
    def speak(self) -> str:
        raise NotImplementedError

class Dog(Animal):
    def speak(self) -> str:
        return f"{self.name} says Woof!"

class Cat(Animal):
    def speak(self) -> str:
        return f"{self.name} says Meow!"
```

```rust
// Rust — traits + composition (no inheritance)
trait Animal {
    fn name(&self) -> &str;
    fn speak(&self) -> String;
}

struct Dog { name: String }
struct Cat { name: String }

impl Animal for Dog {
    fn name(&self) -> &str { &self.name }
    fn speak(&self) -> String {
        format!("{} says Woof!", self.name)
    }
}

impl Animal for Cat {
    fn name(&self) -> &str { &self.name }
    fn speak(&self) -> String {
        format!("{} says Meow!", self.name)
    }
}

// Use trait objects for polymorphism (like Python's duck typing):
fn animal_roll_call(animals: &[&dyn Animal]) {
    for a in animals {
        println!("{}", a.speak());
    }
}
```

> **Mental model**: Python says "inherit behavior". Rust says "implement contracts".
> The result is similar, but Rust avoids the diamond problem and fragile base class issues.
