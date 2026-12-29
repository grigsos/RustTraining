# Modules

## Mini-lesson

**`mod` makes a namespace.** In Python every file is a module. In Rust you declare it,
either as `mod name { ... }` (used here) or as `mod name;`, which loads `name.rs`.

```rust
mod kitchen {
    fn secret() -> u32 { 42 }          // private: the default
    pub fn serve() -> u32 { secret() } // public

    pub mod staff {
        pub fn cook() -> u32 { super::secret() } // children see the parent's privates
    }
}
```

**Privacy is enforced**, not a `_underscore` convention. To reach an item from outside,
every module on the path and the item itself must be visible to you.

**Paths** use `::`. They can start at `crate::` (the root of your library), `super::`
(the parent) or `self::` (here). `use` gives a path a short name, like `from x import y`.
Each module needs its own `use` lines.

```rust
use super::square;          // then: square::area(2)
use crate::ex01::geometry;  // the same place from anywhere in the crate
```

**`pub(crate)`** means "public inside my crate (package), hidden from its users".

**Struct fields are private one by one.** A `struct` holds data and `impl` holds its
methods (like a class split in two). With private fields, outsiders must use your
constructor, an ordinary function that returns `Self` and is often called `new`.

```rust
pub struct User { age: u32 }
impl User {
    pub fn new(age: u32) -> Self { Self { age } }  // Self { age } is short for age: age
    pub fn age(&self) -> u32 { self.age }          // &self: borrow the value to read it
}
```

**`pub use`** re-exports: it makes an item appear to live here too, like importing a
name in `__init__.py`.

```rust
mod catalog { pub struct Product; }
pub use catalog::Product;   // users see `Product`, not `catalog`
```

## Exercises

Run one with `cargo test --offline -p modules --test ex01` (then `ex02`, and so on).

| # | Topic | Level |
|---|-------|-------|
| 01 | Nested `mod`, paths, `use` | gentle |
| 02 | A private module behind a public API, `pub(crate)` | easy |
| 03 | Private fields and a constructor | medium |
| 04 | `pub use` re-exports | medium |

## Hints

<details><summary>01: hint 1</summary>

Do the two square functions first.

</details>

<details><summary>01: hint 2</summary>

Inside <code>cube</code>, write <code>use super::square;</code>.

</details>

<details><summary>01: hint 3</summary>

<code>describe</code> is one <code>format!</code> call with <code>geometry::square::area(side)</code> and <code>geometry::cube::volume(side)</code>.

</details>

<details><summary>02: hint 1</summary>

Shape: <code>mod rules { const CHILD: u32 = 600; pub(crate) fn price_for(age: u32) -> u32 { ... } }</code>

</details>

<details><summary>02: hint 2</summary>

Call it as <code>rules::price_for(age)</code>. Use <code>if</code> or <code>match</code> on the age.

</details>

<details><summary>02: hint 3</summary>

Add up with a <code>for</code> loop over <code>ages</code>, then check <code>ages.len() >= 4</code>. Multiply by 9 before dividing by 10.

</details>

<details><summary>03: hint 1</summary>

<code>pub struct Account { owner: String, balance_cents: u32 }</code>

</details>

<details><summary>03: hint 2</summary>

<code>open</code> returns <code>None</code> or <code>Some(Self { ... })</code>. Turn <code>&str</code> into <code>String</code> with <code>to_string()</code>.

</details>

<details><summary>03: hint 3</summary>

In <code>withdraw</code>, compare first and <code>return false</code> early. <code>owner</code> returns <code>&self.owner</code>.

</details>

<details><summary>04: hint 1</summary>

Start with <code>Product</code>: two fields, then <code>new</code>, <code>name</code> and <code>price_cents</code>.

</details>

<details><summary>04: hint 2</summary>

<code>Cart</code> can keep <code>max_items: usize</code>, <code>names: Vec&lt;String&gt;</code> and <code>total_cents: u32</code>.

</details>

<details><summary>04: hint 3</summary>

The cart is full when <code>names.len() == max_items</code>. <code>self.names.join(", ")</code> builds the summary.

</details>
