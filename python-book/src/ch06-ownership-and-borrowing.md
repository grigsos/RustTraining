## Understanding Ownership

> **What you'll learn:** Why Rust has ownership (no GC!), move semantics vs Python's reference counting,
> borrowing (`&` and `&mut`), the four compiler errors everybody meets, and what your functions should take.
>
> **Difficulty:** 🟡 Intermediate

In Python two names can share one list, and a change through one shows up in the other. Rust does not allow that by
accident: every value has exactly one owner, and everybody else has to borrow it. This is the idea that feels most
foreign at first, and the one the rest of Rust builds on. So take your time here.

The examples use `String` and `Vec`, the growable list you have already seen as `vec![1, 2, 3]`.

### Python Shares, Rust Has One Owner

The same steps in both languages. Look at what happens to `a` after `b = a`:

```python
# Python — every name is a reference to an object
a = [1, 2, 3]
b = a              # b and a point to the SAME list
b.append(4)
print(a)           # [1, 2, 3, 4] — surprise! a changed too

# Who owns the list? Both a and b reference it.
# CPython counts the references and frees the list when the last one goes.
# (The garbage collector only cleans up objects that point at each other.)
```

```rust
// Rust — every value has exactly ONE owner
let a = vec![1, 2, 3];
let b = a;           // Ownership MOVES from a to b
// println!("{a:?}"); // ❌ E0382: borrow of moved value: `a`

// a can no longer be used. b is the sole owner.
println!("{b:?}");   // ✅ [1, 2, 3]

// When b goes out of scope, the Vec is freed. The compiler decided
// where that happens, so nothing is counted while the program runs.
```

### The Three Ownership Rules

1. Each value has exactly **one** owner.
2. When the owner goes out of scope, the value is dropped (freed).
3. Ownership can be moved. `.clone()` makes a second value, with its own owner.

### Ownership Visualized

```text
Python:                              Rust:

  a ──────┐                           a ──→ [1, 2, 3]
           ├──→ [1, 2, 3]
  b ──────┘                           After: let b = a;

  (a and b share one object)          a  (invalid, moved)
  (refcount = 2)                      b ──→ [1, 2, 3]
                                      (only b owns the data)

  del a → refcount = 1                b goes out of scope → data freed
  del b → refcount = 0 → freed        (no counting at run time)
```

***

## Move Semantics vs Reference Counting

### Move Semantics — The Biggest Python Shock

Passing a value to a function works like assignment: Python shares it, Rust moves it.

```python
# Python — the function gets a reference to the same list
def process(data: list[int]) -> None:
    data.append(42)
    # Original list is modified!

my_list = [1, 2, 3]
process(my_list)
print(my_list)       # [1, 2, 3, 42] — modified by process!
```

```rust
// Rust — passing to a function MOVES ownership
fn process(mut data: Vec<i32>) -> Vec<i32> {  // `mut data`: the function may change what it now owns
    data.push(42);                            // push is Python's append
    data  // Must return it to give ownership back!
}

let my_vec = vec![1, 2, 3];
let my_vec = process(my_vec);  // Ownership moves in and back out
println!("{my_vec:?}");        // [1, 2, 3, 42]
```

Moving a value in and back out works, but it is clumsy. Usually you *lend* the value instead,
and that is what the second half of this chapter is about.

### Copy vs Move

Everything moves, unless its type is `Copy`. `Copy` types are small and simple: integers,
floats, `bool`, `char`, and tuples or arrays made only of those.

```rust
// Copy types are copied, not moved
let x = 42;
let y = x;    // x is COPIED to y (both valid)
println!("{x} {y}");  // ✅ 42 42

let point = (1.5, 2.0);
let other = point;    // a tuple of Copy types is Copy too
println!("{point:?} {other:?}");  // ✅

// All other types are MOVED: String, Vec, HashMap...
let s1 = String::from("hello");
let s2 = s1;  // s1 is MOVED to s2
// println!("{s1}");  // ❌ E0382: borrow of moved value: `s1`
println!("{s2}");     // ✅ hello
```

The types you write yourself move too, even a tiny one, unless you ask for `Copy` (Ch. 7).

### Clone — When You Really Want Two

`.clone()` is Rust's `.copy()`: afterwards there are two lists.

```python
# Python — ask for a copy
a = [1, 2, 3]
b = a.copy()         # or list(a)
b.append(4)
print(a, b)          # [1, 2, 3] [1, 2, 3, 4]
```

```rust
// Rust — ask for a copy
let a = vec![1, 2, 3];
let mut b = a.clone();  // a second Vec, with its own owner
b.push(4);
println!("{a:?} {b:?}");  // ✅ [1, 2, 3] [1, 2, 3, 4]
```

For a list inside a list, `.clone()` copies the inner lists too, like `copy.deepcopy`.

### Python Developer's Mental Model
```text
Python:                    Rust:
─────────                  ─────
int, float, bool           Copy types (i32, f64, bool, char)
→ shared refs to immutable → copied on assignment
  objects (no real copy)     (always independent values)

list, dict, str            Move types (Vec, HashMap, String)
→ shared reference         → ownership transfer (different behavior!)
→ freed at refcount 0      → freed when the owner goes out of scope
→ copy with                → copy with x.clone()
   copy.deepcopy(x)
```

***

## Borrowing and Lifetimes

Giving a list away only to have it read is clumsy. With `&` you lend it, and it stays yours.

### Borrowing = Lending a Book
```text
Think of ownership like a physical book:

Python:  Everyone holds the same book, and anyone can write in it
Rust:    One person owns the book. They can:
         - &book     = let others look at it (shared borrow, many allowed)
         - &mut book = let ONE other person write in it (exclusive borrow)
         - book      = give it away (move)
```

### `&` — Look, Don't Touch

`&amounts` lends the list. The function can read it, and the caller still owns it afterwards.
In a signature, `&[u32]` means "a borrowed view of a list of `u32`". What you get by writing `&` is called a *reference*.

This is also why Rust has two string types: a `String` owns its text and frees it, and a `&str` only
borrows text that something else owns.

```python
# Python — nothing in the signature says "I only read this"
def average(amounts: list[int]) -> float:
    return sum(amounts) / len(amounts)

amounts = [450, 300, 150]
print(average(amounts))   # 300.0
print(amounts)            # [450, 300, 150]
```

```rust
// Rust — & in the signature says "I only read this"
fn average(amounts: &[u32]) -> f64 {
    let mut total = 0;
    for amount in amounts {
        total += amount;   // amount is a reference to a number in the list
    }
    total as f64 / amounts.len() as f64   // a usize has no f64::from, so `as` it is
}

let amounts = vec![450, 300, 150];
println!("{}", average(&amounts));  // 300 — lent, not given away
println!("{amounts:?}");            // ✅ [450, 300, 150] — still ours
```

`*amount` is the number behind the reference. A sum works without the `*`. A comparison does not: inside that loop you
would write `*amount >= 300`, because both sides must have the same type. Text is the exception: you can compare a `String`
with text in quotes, as in `*status == "open"`.

### When Python's Sharing Model Causes Bugs

Both functions below return the amounts from high to low. Only the Python one also changes your own list.

```python
# Python — the function quietly reorders the caller's list
def ranked(amounts: list[int]) -> list[int]:
    amounts.sort(reverse=True)
    return amounts

amounts = [300, 450, 250]   # in order of arrival
print(ranked(amounts))      # [450, 300, 250]
print(amounts)              # [450, 300, 250] — the order of arrival is gone!
```

```rust
// Rust — borrowing with & means the function cannot change your list
fn ranked(amounts: &[u32]) -> Vec<u32> {
    // amounts.sort();  // ❌ E0596: cannot borrow `*amounts` as mutable
    let mut sorted = amounts.to_vec();  // so we must make our own copy
    sorted.sort();
    sorted.reverse();
    sorted
}

let amounts = vec![300, 450, 250];
println!("{:?}", ranked(&amounts));  // [450, 300, 250]
println!("{amounts:?}");             // ✅ [300, 450, 250] — guaranteed unchanged
```

### `&mut` — Look and Change

If a function *should* change your value, lend it with `&mut`. You must write it on both sides,
so a reader of the call can see that the list may change.

```python
# Python — the call looks the same whether or not the list changes
def add_deposit(amounts: list[int]) -> None:
    for i in range(len(amounts)):
        amounts[i] += 25

amounts = [450, 300]
add_deposit(amounts)
print(amounts)            # [475, 325]
```

```rust
// Rust — &mut in the signature AND in the call
fn add_deposit(amounts: &mut Vec<u32>) {
    for amount in amounts {
        *amount += 25;            // to change the number behind the reference, you need `*`
    }
}

let mut amounts = vec![450, 300];  // must be `mut` to be lent as &mut
add_deposit(&mut amounts);         // Lend it temporarily
println!("{amounts:?}");           // [475, 325] — still ours
```

### Borrowing Rules

At any moment you can have many readers, or one writer, but never both.

### A Borrow Ends at Its Last Use

How long does a borrow last? Not until the closing brace, but **until the last line that uses it**.
So the order of your lines matters:

```rust
let mut data = vec![1, 2, 3];

let a = &data;            // a: borrow starts
let b = &data;            // b: a second reader is fine
println!("{a:?} {b:?}");  // last use of a and b: both borrows end here

let c = &mut data;        // ✅ nobody is reading any more
c.push(4);                // last use of c
println!("{data:?}");     // ✅ [1, 2, 3, 4]
```

Use `a` once more after the change, and its borrow stretches over it. That is an error (E0502):

```text
                          compiles              does not compile

let a = &data;            ┬ a reads             ┬ a reads
println!("{a:?}");        ┴ last use            │
data.push(4);             ─ free to change      ✗ change while a still reads
println!("{a:?}");                              ┴ last use
```

Python has no such rule, so changing a list while you read it goes wrong at run time:

```python
# Python — remove the even numbers
numbers = [1, 2, 2, 3]
for n in numbers:
    if n % 2 == 0:
        numbers.remove(n)
print(numbers)           # [1, 2, 3] — one 2 was skipped, and no error!
```

```rust,compile_fail,E0502
// Rust — the loop is still reading `numbers`, so changing it does not compile
let mut numbers = vec![1, 2, 2, 3];
for n in &numbers {
    if n % 2 == 0 {
        numbers.pop();   // ❌ E0502
    }
}
```

With a `dict`, Python does notice, and raises a `RuntimeError`. The same Rust rule also prevents
data races between threads (Ch. 17).

### Returning References

A function can return a reference, as long as it points into something the caller still owns:

```rust
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")  // "" if there is no word
}

let sentence = String::from("hello big world");
let word = first_word(&sentence);  // word borrows from sentence
println!("{word}");                // hello
```

It cannot return a reference to its own local variable, because that is freed when the function ends.
Return the value itself, and ownership moves to the caller:

```rust
// fn make_name() -> &String { ... }  // ❌ E0106: nothing for it to borrow from
fn make_name() -> String {
    let name = String::from("Alice");
    name  // moved out to the caller, not copied
}

println!("{}", make_name());  // Alice
```

### Lifetimes — A Brief Introduction

A *lifetime* is the stretch of code in which a reference is valid. Usually the compiler works it out:
in `first_word` there is one input, so the result must borrow from it. With two inputs it cannot know
which one you return, and it asks (`E0106: missing lifetime specifier`). You answer by giving
the link a name, `'a`. You introduce the name once, in `<'a>` after the function's name, and then put it behind each `&`
that belongs together:

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}
// 'a says: "the result is only usable while both inputs are still alive"
// It changes nothing at run time.

let long = String::from("a long sentence");
let short = String::from("short");
println!("{}", longest(&long, &short));  // a long sentence
```

The compiler then holds the caller to it:

```rust,compile_fail,E0597
# fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
#     if a.len() > b.len() { a } else { b }
# }
let long = String::from("a long sentence");
let result;                               // declared now, gets its value below
{
    let short = String::from("short");
    result = longest(&long, &short);  // ❌ E0597: `short` does not live long enough
}                                     // short is freed here...
println!("{result}");                 // ...but result might point to it
```

> **For Python developers**: Don't worry about lifetimes initially. The compiler will
> tell you when you need them, and most of the time it infers them automatically.
> An annotation never makes a value live longer. It only describes which references belong together.

***

## The Errors You Will Meet

You will see these four errors often in your first weeks. Each one comes from a habit that is fine in Python.
Read the first line, then the underlined lines from top to bottom: they tell the story in order.
The messages are shortened here. `rustc --explain` (Ch. 2) works for all four.
"Does not implement the `Copy` trait" means: this type is moved, not copied.

### E0382: You Used a Value After Giving It Away

**The Python habit**: pass a list to a function and carry on using it.

```rust,compile_fail,E0382
fn total(amounts: Vec<u32>) -> u32 {
    let mut sum = 0;
    for amount in amounts {
        sum += amount;
    }
    sum
}

fn main() {
    let amounts = vec![450, 300, 250];
    let sum = total(amounts);
    println!("{amounts:?} add up to {sum}");
}
```

```text
error[E0382]: borrow of moved value: `amounts`
10 |     let amounts = vec![450, 300, 250];
   |         ------- move occurs because `amounts` has type `Vec<u32>`, which does not implement the `Copy` trait
11 |     let sum = total(amounts);
   |                     ------- value moved here
12 |     println!("{amounts:?} add up to {sum}");
   |                ^^^^^^^ value borrowed here after move
```

**The fix**: lend it. The function only reads, so change its signature to `fn total(amounts: &[u32]) -> u32`
and call `total(&amounts)`.

The compiler also suggests `amounts.clone()`. That works, but it copies the whole list only to read it.
Try `&` first. A loop can move too: `for s in amounts` uses the list up, `for s in &amounts` does not.

### E0502: You Changed Something While Looking at It

**The Python habit**: keep an item from a list, change the list, then use the item.

```rust,compile_fail,E0502
fn main() {
    let mut names = vec![String::from("Alice"), String::from("Bob")];
    let first = &names[0];
    names.push(String::from("Charlie"));
    println!("{first}");
}
```

```text
error[E0502]: cannot borrow `names` as mutable because it is also borrowed as immutable
3 |     let first = &names[0];
  |                  ----- immutable borrow occurs here
4 |     names.push(String::from("Charlie"));
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

Why so strict? To grow, a `Vec` may have to move its items to a bigger block of memory, and `first`
would then point to freed memory.

**The fix**: finish looking before you change, or keep a copy of the one item you need.

```rust
fn main() {
    let mut names = vec![String::from("Alice"), String::from("Bob")];
    let first = names[0].clone();  // our own String: names is not borrowed
    names.push(String::from("Charlie"));
    println!("{first}, and {} names", names.len());  // Alice, and 3 names
}
```

### E0499: You Made Two Writers

**The Python habit**: two names for one list, and changes through both.

```rust,compile_fail,E0499
fn main() {
    let mut tags = vec![String::from("rust")];
    let mine = &mut tags;
    let yours = &mut tags;
    mine.push(String::from("python"));
    yours.push(String::from("sql"));
}
```

```text
error[E0499]: cannot borrow `tags` as mutable more than once at a time
3 |     let mine = &mut tags;
  |                --------- first mutable borrow occurs here
4 |     let yours = &mut tags;
  |                 ^^^^^^^^^ second mutable borrow occurs here
5 |     mine.push(String::from("python"));
  |     ---- first borrow later used here
```

**The fix**: one writer at a time. Often you do not need the extra names at all: call `tags.push(...)` twice.

You get the same error for `&mut amounts[0]` and `&mut amounts[1]` together, because the compiler
does not compare the indexes. Write `amounts[0] -= 5; amounts[1] += 5;` instead.

### E0507: You Took a Value Out of Something You Don't Own

**The Python habit**: `first = names[0]`, which just makes another reference.

```rust,compile_fail,E0507
fn main() {
    let names = vec![String::from("Alice"), String::from("Bob")];
    let first = names[0];
    println!("{first}");
}
```

```text
error[E0507]: cannot move out of index of `Vec<String>`
3 |     let first = names[0];
  |                 ^^^^^^^^ move occurs because value has type `String`, which does not implement the `Copy` trait
```

Moving the `String` out would leave a hole in the list. With a `Vec<i32>` the same line is fine,
because an `i32` is simply copied.

**The fix**: choose what you meant.

```rust
fn main() {
    let mut names = vec![String::from("Alice"), String::from("Bob")];

    let look = &names[0];           // look at it
    println!("{look}");             // Alice
    let copy = names[0].clone();    // get a second one
    println!("{copy}");             // Alice
    let taken = names.remove(0);    // take it out of the list
    println!("{taken} {names:?}");  // Alice ["Bob"]
}
```

***

## What Should My Function Take?

When you write a signature, ask what the function does with the value. `T` stands for any type, such as `u32` or `String`:

| My function... | Take | Example | The caller writes |
|----------------|------|---------|-------------------|
| reads a number, `bool` or `char` | the value | `fn double(n: i32)` | `double(n)` |
| reads text | `&str` | `fn greet(name: &str)` | `greet(&name)` |
| reads a list | `&[T]` | `fn total(amounts: &[u32])` | `total(&amounts)` |
| reads anything else | `&T` | `fn show(when: &(i32, String))` | `show(&when)` |
| changes the caller's value | `&mut T` | `fn add_deposit(amounts: &mut Vec<u32>)` | `add_deposit(&mut amounts)` |
| keeps the value or uses it up | `T` | `fn store(name: String)` | `store(name)` |

And for the result: when in doubt, return an owned value (`String`, `Vec<i32>`).
Return a reference only when it points into one of the inputs.

> **Key insight**: The signature is a promise. `&` says "I only look", `&mut` says "I will change it",
> and a plain type says "it is mine now". In Python you would have to read the function body, or trust the docstring.

Sometimes one owner is not enough, and [Ch. 15](ch15-lifetimes-and-smart-pointers.md) covers the tools for that: `Box`, `Rc`, `RefCell` and lifetimes in structs.

> 📌 **See also**: [Ch. 17 — Concurrency](ch17-concurrency.md) shows what these rules do for you when several threads share data.

***

## Practice

**The nightly job.** Tonight's orders are now a list, and every step of the job wants it: the check, the sum, the report. In Python you would just pass it around and hope that nobody changes it. In Rust each step says what it needs: only look, change it, or take it over.

10 quick exercises, one to three minutes each. Start with the first: each one is a piece of [the same system](ch00-introduction.md#the-system-you-work-on).

| Exercise | What you practise | Kind |
|----------|-------------------|-------|
| `ch06 1` | A backup of the orders | predict |
| `ch06 2` | The same with a number | predict |
| `ch06 3` | Lend the orders | fix |
| `ch06 4` | Large orders | write |
| `ch06 5` | A deposit on every order | write |
| `ch06 6` | One more order | fix |
| `ch06 7` | Still reading? | predict |
| `ch06 8` | The first failure | fix |
| `ch06 9` | The longer note | fix |
| `ch06 10` | Mark what failed | write |
