# Ownership and borrowing

## Mini-lesson

In Python, many names can point to one object. In Rust, **every value has exactly one owner**
and is freed when that owner goes out of scope. The compiler checks this before running.

**Assigning or passing a value moves it.** The old name can no longer be used.

```rust
let a = vec![1, 2, 3];
let b = a;           // Python: two names, one list. Rust: the list MOVED to `b`.
let c = b.clone();   // a real, separate copy (Python: list(b))
takes_it(c);         // moved into the function; `c` is gone too
```

Small values (integers, floats, `bool`, `char`, `&T`) are `Copy`: they are copied, not moved.

**Borrowing lends a value without giving it away.** A reference is written with `&`.

| You write | Meaning | How many at once |
|-----------|---------|------------------|
| `v` | give it away (move) | - |
| `&v` | look, do not touch | as many as you like |
| `&mut v` | look and change (`v` must be `let mut`) | exactly one, and no `&v` |

A borrow lasts until the **last line that uses it**. `&[T]` is a borrowed view of a list.

**Returned references** must point into something the caller still owns. With several input
references you name the link: `fn longer<'a>(a: &'a str, b: &'a str) -> &'a str` says "the
result is valid only while both inputs are". `'a` changes nothing at run time.

**`Box<T>`** owns one value on the heap. **`Rc<T>`** allows several owners (`Rc::clone`).

## The errors you will meet

Read the code and summary first, then the underlined lines: they tell the story in order. Try `&` before cloning. `rustc --explain E0382` works offline.

**E0382 `borrow of moved value`**: you used a name after giving its value away.

```rust
let n = consume(scores);   // "value moved here"
println!("{scores:?}");    // "value borrowed here after move"
```

Fix: lend it (`consume(&scores)`, with the function taking `&[i32]`), or clone.

**E0502 `cannot borrow as mutable because it is also borrowed as immutable`**

```rust
let first = &names[0];     // "immutable borrow occurs here"
names.push(other);         // "mutable borrow occurs here"
println!("{first}");       // "immutable borrow later used here"
```

Fix: finish using `first` before the `push`, or take a copy: `names[0].clone()`.

**E0499 `cannot borrow as mutable more than once at a time`**

```rust
let a = &mut scores[0];    // "first mutable borrow occurs here"
let b = &mut scores[1];    // "second mutable borrow occurs here"
*a -= 5;                   // "first borrow later used here"
```

Fix: do one change at a time: `scores[0] -= 5; scores[1] += 5;`

## Exercises

Run one with `cargo test --offline -p ownership --test ex01` (then `ex02`, and so on).

| # | Topic | Level |
|---|-------|-------|
| 05 | `Box` and `Rc` | medium |

## Hints

<details><summary>05: hint 1</summary>

Build a link with <code>Chain::Link(number, Box::new(rest))</code>.

</details>

<details><summary>05: hint 2</summary>

<code>match chain { Chain::End => ..., Chain::Link(number, rest) => ... }</code>

</details>

<details><summary>05: hint 3</summary>

Use <code>Rc::clone(songs)</code> twice, and <code>Rc::strong_count(songs)</code>.

</details>
