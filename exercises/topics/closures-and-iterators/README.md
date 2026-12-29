# Closures and iterators

## Mini-lesson

**Closures** are Rust's lambdas. They may have several lines and use variables around them.

```rust
let limit = 10;
let small = |n: i32| n < limit; // Python: lambda n: n < limit
```

**Passing and returning** closures: write `impl Fn(..) -> ..` as the type.

```rust
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 { f(x) }
fn make_adder(n: i32) -> impl Fn(i32) -> i32 { move |x| x + n }
```

`move` makes the closure own what it captures. You need it when the closure outlives the
function. Which trait you ask for says what the closure may do:

| Trait | The closure may | Calls |
|-------|-----------------|-------|
| `Fn` | only read its captures | many |
| `FnMut` | change them (declare the parameter `mut f`) | many |
| `FnOnce` | use them up | one |

**Iterator chains** are comprehensions, read left to right. They are lazy, like generator
expressions: nothing runs until something such as `collect` or `sum` asks for values.

```rust
let v: Vec<i32> = nums.iter().filter(|&&n| n > 0).map(|&n| n * 2).collect();
// Python: [n * 2 for n in nums if n > 0]
```

| You write | Items are | The list afterwards |
|-----------|-----------|---------------------|
| `v.iter()` | `&T` (borrowed) | still yours |
| `v.into_iter()` | `T` (owned) | gone |

The `&` in `|&n|` takes the number out of the reference. `filter` lends each item to its
closure, adding one more `&`, hence `|&&n|` above.

**Reducing:** `.sum()`, `.count()`, `.any(f)`, `.all(f)` and `.fold(start, |acc, x| ...)`.

**Pairing:** `.enumerate()` gives `(index, item)` from 0. `a.iter().zip(&b)` gives pairs and
stops at the shorter side. `.skip(n)` drops the first `n` items.

**Your own iterator** is a struct plus one method (`impl Trait for Type` supplies a trait's
methods for your type):

```rust
impl Iterator for Counter {
    type Item = u32;                        // what it yields
    fn next(&mut self) -> Option<u32> { }   // Some(x) = yield, None = stop
}
```

## Exercises

Run one with `cargo test --offline -p closures-and-iterators --test ex01` (then `ex02`, and
so on).

| # | Topic | Level |
|---|-------|-------|
| 01 | Closures and capturing | gentle |
| 02 | `map`, `filter`, `collect`, `into_iter` | gentle |
| 03 | `sum`, `any`, `all`, `fold` | easy |
| 04 | `enumerate`, `zip`, `skip` | easy |
| 05 | Your own `Iterator` | medium |

## Hints

<details><summary>01: hint 1</summary>

`apply_twice` is one line: a call inside a call.

</details>

<details><summary>01: hint 2</summary>

Returned closures need `move`, for example `move |x| ...`.

</details>

<details><summary>01: hint 3</summary>

Use `format!("[{tag}] {text}")`. In `repeat`, write `mut action` and loop over `0..times`.

</details>

<details><summary>02: hint 1</summary>

Each answer is one chain ending in `.collect()`.

</details>

<details><summary>02: hint 2</summary>

Filter first, then map. Upper case is `w.to_uppercase()`, and `+ "!"` appends.

</details>

<details><summary>02: hint 3</summary>

For `keep_long`: `words.into_iter().filter(|w| ...).collect()`.

</details>

<details><summary>03: hint 1</summary>

Use `map` then `sum` for the lengths.

</details>

<details><summary>03: hint 2</summary>

`c.is_ascii_digit()` tests one character.

</details>

<details><summary>03: hint 3</summary>

`fold(0, |acc, &d| ...)`: shift `acc` left one decimal place, then add `d`.

</details>

<details><summary>04: hint 1</summary>

`.enumerate().map(|(i, line)| ...)` unpacks the pair.

</details>

<details><summary>04: hint 2</summary>

`positions_of`: enumerate, filter on the item, then map to the index.

</details>

<details><summary>04: hint 3</summary>

`count_rises`: `values.iter().zip(values.iter().skip(1))`, then `filter` and `count`.

</details>

<details><summary>05: hint 1</summary>

In `next`, handle `self.current == 0` first.

</details>

<details><summary>05: hint 2</summary>

Copy the current value into a variable, halve the field, return `Some` of the copy.

</details>

<details><summary>05: hint 3</summary>

`Halvings::new(n)` is already an iterator: call `.count()` or `.filter(..)` on it.

</details>
