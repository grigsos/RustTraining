## Type Conversions in Rust

> **What you'll learn:** The `From` and `Into` traits for conversions that always work, `TryFrom` for conversions that can fail,
> `FromStr` and `parse` for text, `serde` next to pydantic for JSON, how `?` uses `From` to convert errors, and how to choose between them.
>
> **Difficulty:** 🟡 Intermediate

Python handles type conversions with constructor calls (`int("42")`, `str(42)`,
`float("3.14")`). Rust uses a small family of traits instead. Which one you pick tells the
caller whether the conversion can fail.

### Python Type Conversion
```python
# Python — explicit constructors for conversion
from typing import Self

x = int("42")           # str → int (can raise ValueError)
s = str(42)             # int → str
f = float("3.14")       # str → float
lst = list("abc")       # str → list

# Custom conversion via __init__ or class methods
class Celsius:
    def __init__(self, temp: float) -> None:
        self.temp = temp

    @classmethod
    def from_fahrenheit(cls, f: float) -> Self:
        return cls((f - 32.0) * 5.0 / 9.0)

c = Celsius.from_fahrenheit(212.0)  # 100.0°C
```

### Rust From/Into
```rust
// Rust — the From trait defines conversions
// Implementing From gives you Into automatically!

struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Self {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

// Now both work:
let c1 = Celsius::from(Fahrenheit(212.0));    // Explicit From
let c2: Celsius = Fahrenheit(212.0).into();   // Into (you get it for free)
println!("{} {}", c1.0, c2.0);                // 100 100

// The standard library implements From for many of its own types:
let s = String::from("hello");                // &str → String
let s: String = "hello".into();               // Same thing
let num: i64 = 42_i32.into();                 // i32 → i64 (always fits, so From exists)
// let small: i32 = 42_i64.into();            // ❌ i64 → i32 might not fit — no From
```

`into()` needs to know its target. That is why `c2`, `s` and `num` have a type written after the name:
"convert this into *what*?" With `Celsius::from(...)` the target is already there.

Both take the value by ownership. After `let c: Celsius = f.into();`, `f` has moved and is gone,
unless its type is `Copy`, like the numbers.

### The From/Into Relationship

```mermaid
flowchart TB
    A["impl From&lt;A&gt; for B"] -->|"auto-generates"| B["impl Into&lt;B&gt; for A"]
    C["Celsius::from(Fahrenheit(212.0))"] ---|"same as"| D["Fahrenheit(212.0).into()"]
    style A fill:#d4edda
    style B fill:#d4edda
```

> **Rule of thumb**: Always implement `From`, never implement `Into` directly. Implementing `From<A> for B` gives you `Into<B> for A` for free.

***

### When to Use From/Into

`From` lets a function accept several types, where a Python function would take `int | UserId` and
check with `isinstance`:

```rust
// Rust — accept anything that converts into a UserId
struct UserId(i64);

impl From<i64> for UserId {
    fn from(id: i64) -> Self {
        UserId(id)
    }
}

fn find_user(id: impl Into<UserId>) -> String {
    let user_id: UserId = id.into();
    format!("User #{}", user_id.0)
}

println!("{}", find_user(42));           // ✅ i64 → UserId
println!("{}", find_user(UserId(42)));   // ✅ every type has a From for itself
```

Don't do this everywhere. If callers only ever have a `UserId`, take a `UserId`. And if mixing up plain
numbers is the bug you want to prevent (Ch. 7), don't write the `From<i64>` at all.

***

## TryFrom — Fallible Conversions

Not all conversions can succeed. Python raises exceptions; Rust uses `TryFrom`, which returns a `Result`:

```python
# Python — fallible conversions raise exceptions
class Port:
    def __init__(self, value: int) -> None:
        if not (1 <= value <= 65535):
            raise ValueError(f"invalid port: {value}")
        self.value = value

for number in (8080, 0, 99999):
    try:
        print(f"ok: {Port(number).value}")
    except ValueError as e:
        print(f"error: {e}")
```

```rust
// Rust — fallible conversions return a Result
struct Port(u16);

impl TryFrom<i64> for Port {
    type Error = String;            // You choose the error type

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match u16::try_from(value) {                // the standard library's own TryFrom
            Ok(n) if n > 0 => Ok(Port(n)),
            _ => Err(format!("invalid port: {value}")),
        }
    }
}

for number in [8080, 0, 99999] {
    match Port::try_from(number) {
        Ok(port) => println!("ok: {}", port.0),   // ok: 8080
        Err(e) => println!("error: {e}"),         // error: invalid port: 0, then 99999
    }
}
```

`TryFrom` gives you `try_into()` for free, just as `From` gives you `into()`. For numbers, the
standard library has already written it:

```rust
use std::num::TryFromIntError;

let fits: Result<u8, TryFromIntError> = 200_i64.try_into();      // Ok(200)
let too_big: Result<u8, TryFromIntError> = 300_i64.try_into();   // Err(...)
println!("{fits:?} {}", too_big.is_err());                       // Ok(200) true

println!("{}", 300_i64 as u8);    // 44 ⚠️ `as` never fails, it cuts bits off (Ch. 3)
```

> **Python → Rust mental model**: `TryFrom` = `__init__` that validates and can fail. But instead of raising an exception, it returns a `Result`, so callers can't get at the value without dealing with the error case.

***

## String Conversion Patterns

Strings are the most common source of conversion confusion for Python developers.
Start with the everyday ones:

```rust
// String → &str (borrowing, free)
let s = String::from("hello");
let r: &str = &s;               // Automatic
let r: &str = s.as_str();       // Explicit

// &str → String (makes a copy) — all three do the same
let s1 = String::from(r);
let s2 = r.to_string();
let s3: String = r.into();

// Number → String
let s = 42.to_string();         // "42" — like Python's str(42)
let s = format!("{:.2}", 2.5);  // "2.50" — like Python's f"{2.5:.2f}"
```

### Text to Number: parse

Going from text to a number can fail, so you might reach for `try_into()`. That does not compile:

```rust,compile_fail,E0277
let n: i32 = "42".try_into().unwrap();   // ❌ i32 has no TryFrom<&str>
```

Text has its own method, `parse`:

```python
# Python — int() raises on bad input
for text in ("42", "4x2"):
    try:
        print(int(text) * 2)
    except ValueError as e:
        print(f"error: {e}")   # invalid literal for int() with base 10: '4x2'
```

```rust
// Rust — parse() returns a Result
for text in ["42", "4x2"] {
    match text.parse::<i32>() {              // ::<i32> says what to parse into
        Ok(n) => println!("{}", n * 2),
        Err(e) => println!("error: {e}"),    // invalid digit found in string
    }
}

let n: i32 = "42".parse().unwrap();          // Or put the type on the variable
let n: i32 = " 42\n".trim().parse().unwrap();   // ⚠️ int() ignores spaces around the number, parse() does not
```

### Your Own Types: Display and FromStr

`Display` turns your type into text, and `FromStr` turns text into your type. `FromStr` is the trait
behind `parse`: implement it, and `parse` works for your type too.

```python
# Python — __str__ one way, a classmethod the other
from dataclasses import dataclass
from typing import Self


@dataclass
class Point:
    x: int
    y: int

    def __str__(self) -> str:
        return f"{self.x},{self.y}"

    @classmethod
    def parse(cls, text: str) -> Self:
        x, y = text.split(",")          # ValueError if there is no comma
        return cls(int(x), int(y))      # ValueError if not a number

p = Point.parse("3,4")
print(p)        # 3,4
```

```rust
// Rust — Display one way, FromStr the other
use std::fmt;
use std::str::FromStr;

struct Point { x: i32, y: i32 }

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl FromStr for Point {
    type Err = String;      // Here it is called Err; in TryFrom it is Error

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (x, y) = text.split_once(',').ok_or("missing comma")?;
        let x = x.parse().map_err(|e| format!("bad x: {e}"))?;
        let y = y.parse().map_err(|e| format!("bad y: {e}"))?;   // "3, 4" fails here: no trim()
        Ok(Point { x, y })
    }
}

let p: Point = "3,4".parse().unwrap();
println!("{p}");                // 3,4
let s = p.to_string();          // Display gives you to_string() for free
```

Look at `ok_or("missing comma")?`: the error is a `&str`, but the function returns a `String` error.
It works because `?` calls `From` for you. More on that below.

***

## Data From Outside: pydantic vs serde

Most conversions in a real program happen at the edge, where JSON comes in. In modern Python that is
pydantic's job. In Rust it is `serde`'s, and your `TryFrom` plugs right into it:

```python
# Python — pydantic checks outside data and gives you typed objects
from pydantic import BaseModel, Field, ValidationError


class Server(BaseModel):
    host: str
    port: int = Field(ge=1, le=65535)
    tags: list[str] = []          # Optional in the JSON

for raw in (
    '{"host": "localhost", "port": 8080}',
    '{"host": "localhost", "port": 0}',
    '{"host": "localhost"}',
    '{"host": "localhost", "port": "8080"}',
):
    try:
        server = Server.model_validate_json(raw)
        print(f"ok: {server.host}:{server.port} {server.tags}")
    except ValidationError as e:
        print(f"error: {e.errors()[0]['msg']}")

# ok: localhost:8080 []
# error: Input should be greater than or equal to 1
# error: Field required
# ok: localhost:8080 []        <- the text "8080" was converted for you
```

```rust
// Rust — serde checks the shape, TryFrom checks the values
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(try_from = "u16")]        // "read a u16, then call Port::try_from"
struct Port(u16);

impl TryFrom<u16> for Port {
    type Error = String;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value == 0 {
            return Err("port cannot be 0".to_string());
        }
        Ok(Port(value))
    }
}

#[derive(Debug, Deserialize)]
struct Server {
    host: String,
    port: Port,
    #[serde(default)]             // Optional in the JSON
    tags: Vec<String>,
}

fn main() {
    for raw in [
        r#"{"host": "localhost", "port": 8080}"#,
        r#"{"host": "localhost", "port": 0}"#,
        r#"{"host": "localhost"}"#,
        r#"{"host": "localhost", "port": "8080"}"#,
    ] {
        match serde_json::from_str::<Server>(raw) {
            Ok(s) => println!("ok: {}:{} {:?}", s.host, s.port.0, s.tags),
            Err(e) => println!("error: {e}"),
        }
    }
}

// ok: localhost:8080 []
// error: port cannot be 0 at line 1 column 32
// error: missing field `port` at line 1 column 21
// error: invalid type: string "8080", expected u16 at line 1 column 36
```

The idea is the same: check once at the edge, and after that the type is proof that the data is good. Three differences:

| | pydantic | serde |
|---|---|---|
| Where the rules live | `Field(ge=1, le=65535)` on the model | In the type: a `u16` stops at 65535, `Port` refuses 0 |
| `"8080"` for a number | Converted, unless you ask for strict mode | An error |
| Several mistakes in one input | Reports them all | Stops at the first one |

For rules such as "at least 1" or "is an email address" on many fields, crates like `garde` and `validator` add
pydantic-style annotations on top of serde.

> **Key insight**: If you like pydantic models, you will feel at home. `#[derive(Deserialize)]` turns any struct into one,
> and because the field inside `Port` is private, code in other modules can't put a bad port in later (Ch. 11).

***

## Which One Do I Use?

| Your conversion | Implement | Callers write |
|-----------------|-----------|---------------|
| Always works | `From<A> for B` | `B::from(a)` or `a.into()` |
| Can fail | `TryFrom<A> for B` | `B::try_from(a)` or `a.try_into()` |
| Reads text, can fail | `FromStr for B` | `text.parse::<B>()` |
| Reads JSON | `#[derive(Deserialize)]` (`serde`) | `serde_json::from_str::<B>(text)` |
| Produces text | `Display for A` | `a.to_string()` or `format!("{a}")` |
| Number to number, cutting off is fine | Nothing | `a as u8` |

### Conversion Quick Reference

| Python | Rust | Notes |
|--------|------|-------|
| `str(x)` | `x.to_string()` | Requires `Display` impl |
| `int("42")` | `"42".parse::<i32>()` | Returns `Result` |
| `float("3.14")` | `"3.14".parse::<f64>()` | Returns `Result` |
| `int(3.9)` | `3.9_f64 as i32` | Cuts off the decimals |
| `float(3)` | `f64::from(3)` | Always works for `i32` |
| `list(iter)` | `iter.collect::<Vec<_>>()` | Type annotation needed |
| `dict(pairs)` | `pairs.collect::<HashMap<_, _>>()` | `pairs` is an iterator of tuples |
| `bool(x)` | No direct equivalent | Use explicit checks: `!s.is_empty()`, `n != 0` |
| `MyClass(x)` | `MyClass::from(x)` | Implement `From<T>` |
| `MyClass(x)` (validates) | `MyClass::try_from(x)?` | Implement `TryFrom<T>` |

***

## Conversion Chains and Error Handling

Real-world code often chains multiple conversions, and each can fail in its own way. In Ch. 10,
`#[from]` wrote the error conversions for you. Here is the same thing by hand:

```python
# Python — chain of conversions with try/except
class ConfigError(Exception):
    pass

def parse_config(raw: str) -> tuple[str, int]:
    try:
        host, port_str = raw.split(":")
        port = int(port_str)
    except ValueError as e:
        raise ConfigError(f"invalid config: {e}") from e
    if not (1 <= port <= 65535):
        raise ConfigError(f"port {port} is out of range")
    return host, port

host, port = parse_config("localhost:8080")
print(f"Connecting to {host}:{port}")
```

```rust
// Rust — the same chain, with a hand-written From for the error
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    MissingColon,
    BadPort(ParseIntError),     // Keeps the original error, like `from e`
    PortZero,
}

impl From<ParseIntError> for ConfigError {      // This is what #[from] generates
    fn from(e: ParseIntError) -> Self {
        ConfigError::BadPort(e)
    }
}

fn parse_config(raw: &str) -> Result<(String, u16), ConfigError> {
    let (host, port_str) = raw.split_once(':').ok_or(ConfigError::MissingColon)?;
    let port: u16 = port_str.parse()?;          // ParseIntError → ConfigError, via From
    if port == 0 {
        return Err(ConfigError::PortZero);
    }
    Ok((host.to_string(), port))
}

fn main() {
    for raw in ["localhost:8080", "localhost", "localhost:http", "localhost:0"] {
        match parse_config(raw) {
            Ok((host, port)) => println!("Connecting to {host}:{port}"),
            Err(ConfigError::MissingColon) => println!("missing ':'"),
            Err(ConfigError::BadPort(e)) => println!("bad port: {e}"),  // invalid digit found in string
            Err(ConfigError::PortZero) => println!("port cannot be 0"),
        }
    }
}
```

Step by step, `port_str.parse()?` does this:

1. `parse` returns a `Result<u16, ParseIntError>`. On `Ok`, `?` hands you the number.
2. On `Err(e)`, `?` returns `Err(ConfigError::from(e))` from the function.

Delete the `impl From` and the `?` no longer compiles: `?` couldn't convert the error to `ConfigError`.
Notice also that there is no "too big" check. A `u16` stops at 65535, so `parse` rejects 99999 by itself.

> **Key insight**: `?` is "return early on `Err`" plus a call to `From`. Each `?` and each `return Err` is an exit you can see. In Python, any line inside `try` could be the one that raises.
>
> 📌 **See also**: [Ch. 10 — Error Handling](ch10-error-handling.md) covers `Result`, `?`, and custom error types with `thiserror` in depth.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Temperature Conversion Library</strong> (click to expand)</summary>

**Challenge**: Build a mini temperature conversion library:
1. Define `Celsius(f64)`, `Fahrenheit(f64)`, and `Kelvin(f64)` structs
2. Implement `From<Celsius> for Fahrenheit` and `From<Celsius> for Kelvin`
3. Implement `TryFrom<f64> for Kelvin` that rejects a kelvin value below 0 (absolute zero, -273.15°C)
4. Implement `Display` for all three types (e.g., `"100.00°C"`)

Then convert 100°C to both other types and print all three on one line. Hint: `into()` moves the value,
unless the type is `Copy`.

<details>
<summary>🔑 Solution</summary>

```rust
use std::fmt;

#[derive(Clone, Copy)]      // Small, like a number: into() then copies instead of moves
struct Celsius(f64);
struct Fahrenheit(f64);
struct Kelvin(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

impl From<Celsius> for Kelvin {
    fn from(c: Celsius) -> Self {
        Kelvin(c.0 + 273.15)
    }
}

impl TryFrom<f64> for Kelvin {
    type Error = String;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        if value.is_nan() || value < 0.0 {      // NaN < 0.0 is false, so ask separately
            Err(format!("{value}K is not a possible temperature"))
        } else {
            Ok(Kelvin(value))
        }
    }
}

impl fmt::Display for Celsius    { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{:.2}°C", self.0) } }
impl fmt::Display for Fahrenheit { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{:.2}°F", self.0) } }
impl fmt::Display for Kelvin     { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{:.2}K",  self.0) } }

fn main() {
    let boiling = Celsius(100.0);
    let f: Fahrenheit = boiling.into();
    let k: Kelvin = boiling.into();
    println!("{boiling} = {f} = {k}");      // 100.00°C = 212.00°F = 373.15K

    match Kelvin::try_from(-10.0) {
        Ok(k) => println!("{k}"),
        Err(e) => println!("Error: {e}"),   // Error: -10K is not a possible temperature
    }
}
```

**Key takeaway**: `From` handles infallible conversions (Celsius→Fahrenheit always works). `TryFrom` handles fallible ones (negative Kelvin is impossible). Python conflates both in `__init__` — Rust makes the distinction explicit in the type system.

</details>
</details>

***
