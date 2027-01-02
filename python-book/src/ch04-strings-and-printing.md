## String Types: String vs &str

> **What you'll learn:** Why Rust has both `String` and `&str`, which one your functions should take, why `s[0]` does not compile
> and what to write instead, the everyday string methods, and printing with `println!`, `format!` and `{:?}`.
>
> **Difficulty:** 🟢 Beginner

In Rust the type tells you whether a text is yours to change (`String`) or only yours to read (`&str`). Most of this
chapter follows from that. Python has one string type and hides the difference.

### Two String Types

Python builds a new text when you write `+=`. Rust has one type you can only read, and one you can grow.

```python
# Python — one string type
name = "Alice"                # str — cannot be changed
greeting = f"Hello, {name}"   # f-string formatting
greeting += "!"               # Looks like a change, but builds a new str
print(greeting)               # Hello, Alice!
```

```rust
// Rust — two string types

// 1. &str — a read-only view of text that is stored somewhere else
let name: &str = "Alice";           // Points to text stored in the program itself

// 2. String — owns its text, and can grow
let mut greeting = String::from("Hello, ");  // Owned, can be modified
greeting.push_str(name);                     // Add a &str at the end
greeting.push('!');                          // Add ONE character: single quotes
println!("{greeting}");                      // Hello, Alice!
```

Read `String::from(...)` as "make a `String` out of this". The `push` methods add to the end.

Quotes matter here. In Python `'a'` and `"a"` are the same thing. In Rust `"a"` is a
`&str`, and `'a'` is a `char`: exactly one character, a type Python doesn't have.

### When to Use Which?

Read `&str` as "a borrowed view of text": you may look at it, but somebody else owns it.
In front of a value, `&` lends it out: `greet(&s2)` lets `greet` look at `s2`, and `s2` stays yours.
[Ch. 6](ch06-ownership-and-borrowing.md) explains the rules behind it; here you only need those two sentences.

Look at the two calls at the end. One function takes both kinds of text:

```rust
// Function parameters: prefer &str (accepts both types)
fn greet(name: &str) -> String {
    format!("Hello, {name}!")             // format! creates a new String
}

let s1 = "world";                         // &str literal
let s2 = String::from("Rust");            // String

println!("{}", greet(s1));     // ✅ &str works directly
println!("{}", greet(&s2));    // ✅ & lends the String out as a &str
```

What if the function asks for a `String` instead? Then a plain literal is refused:

```rust,compile_fail,E0308
fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

println!("{}", greet("world"));   // ❌ expected `String`, found `&str`
```

You will meet "expected `String`, found `&str`" a lot in your first week. There are two fixes:

- **It's your function and it only reads the text?** Change the parameter to `&str`.
- **It really needs its own copy?** Turn the literal into a `String` with `"world".to_string()`
  or `String::from("world")`. Both do the same job.

### Which One Should I Write?

- **A function parameter**: `&str`, because it accepts both kinds.
- **A return value with newly built text**: `String`.
- **Text in quotes** in your code is always a `&str`.

***

## Length, Indexing and Slicing

Python hides how text is stored. Rust doesn't: a string is a row of **UTF-8 bytes**, and one
character takes 1 to 4 of them. Plain English letters take 1, `é` takes 2, most emoji take 4.

```text
characters    h     é       l     l     o        5 characters
bytes         68    c3 a9   6c    6c    6f       6 bytes
byte index    0     1  2    3     4     5
```

### Length: Bytes, Not Characters

The same word, but `len` counts different things:

```python
# Python — len() counts characters
word = "héllo"
print(len(word))            # 5
print(len(word.encode()))   # 6 — bytes, only if you ask
print(list(word))           # ['h', 'é', 'l', 'l', 'o']
```

```rust
// Rust — len() counts bytes
let word = "héllo";
println!("{}", word.chars().count());   // 5 — characters, only if you ask
println!("{}", word.len());             // 6
let letters: Vec<char> = word.chars().collect();   // Vec = Rust's list, see Ch. 9
println!("{letters:?}");                // ['h', 'é', 'l', 'l', 'o']
```

`.chars()` walks through the text one character at a time, and `.count()` counts the steps.
`.collect()` gathers the pieces instead. The type after the `:` says into what, here a list of characters.
If you test only with English text, both numbers agree and the bug stays hidden until
the first customer called Zoë.

> **Good to know**: One symbol on screen can be several characters. The family emoji 👨‍👩‍👧 is 5
> characters in both languages (three people and two invisible joiners), and 18 bytes.

### Why `s[0]` Does Not Compile

Python gives you the first character. Rust refuses:

```python
# Python
word = "héllo"
print(word[0])    # h
```

```rust,compile_fail,E0277
// Rust
let word = "héllo";
let first = word[0];   // ❌ Compile error
```

The compiler says (shortened):

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
  |
3 |     let first = word[0];
  |                      ^ string indices are ranges of `usize`
  |
  = note: you can use `.chars().nth()` or `.bytes().nth()`
```

Should `word[1]` be the byte `c3`, or the character `é`? The byte is rarely what you want.
Finding the character means walking from the start, while `[ ]` promises an instant
answer. So Rust makes you say which one you mean.

### Taking the First Characters Safely

Here is what to write instead of `word[0]`, `word[:2]` and `word[1]`:

```python
# Python
word = "héllo"
print(word[0])      # h — but IndexError if word is empty
print(word[:2])     # hé
print(word[1])      # é
```

```rust
// Rust
let word = "héllo";
println!("{:?}", word.chars().next());             // Some('h') — or None if empty
println!("{}", word.chars().next().unwrap_or('?'));  // h — or '?' if empty

let start: String = word.chars().take(2).collect();  // The first 2 characters
println!("{start}");                               // hé

println!("{:?}", word.chars().nth(1));             // Some('é') — like word[1]
```

`.next()` takes the first character, like Python's `next()`. `Some('h')` or `None` is Rust's way of saying "there may be nothing here". Python raises an
`IndexError` at runtime. Rust hands you a "maybe" value, and you decide what an empty string
means. `.unwrap_or('?')` is one way: use the value, or this fallback.
[Ch. 8](ch08-enums-and-pattern-matching.md) covers this type, `Option`, properly.

`.take(2)` is also relaxed about short strings, just like `word[:2]`: you get what there is.

### Slicing, and How It Panics

Slices with a range do compile, but the numbers are **byte** positions. `0..6` is Python's `0:6`. The `&` is needed because
a slice is a view of the text, so its type is `&str`:

```rust
let file = "report.csv";
println!("{}", &file[0..6]);   // report
println!("{}", &file[7..]);    // csv — open ends work, as in Python
// file[-3..] doesn't exist: no negative indices
```

Cut through the middle of a character, and the program panics (stops with an error):

```rust,should_panic
let word = "héllo";
println!("{}", &word[0..1]);   // h
println!("{}", &word[0..2]);   // 💥 byte 2 is in the middle of é
```

```text
end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)
```

An end past the last byte panics too, where Python would quietly give you less.
When you're not sure about the text, use `.get()`, which returns a "maybe" value instead:

```rust
let word = "héllo";
println!("{:?}", word.get(0..3));    // Some("hé")
println!("{:?}", word.get(0..2));    // None — no panic
println!("{:?}", word.get(0..99));   // None — no panic
```

| Python | Rust | Notes |
|--------|------|-------|
| `len(s)` | `s.chars().count()` | Characters |
| `len(s.encode())` | `s.len()` | Bytes |
| `s[0]` | `s.chars().next()` | `Some(char)` or `None` |
| `s[:n]` | `s.chars().take(n).collect::<String>()` | Safe for any text |
| `s[a:b]` | `&s[a..b]` | Byte positions, can panic |
| `s[::-1]` | `s.chars().rev().collect::<String>()` | Reversed |
| `s == ""` | `s.is_empty()` | An empty string is not "falsy" |

`::<String>` tells `collect` what to build, when there is no `let` with a type to say it.

> **Key insight**: `.len()` answers "how much memory?", `.chars().count()` answers "how many
> characters?". Slice with `[a..b]` only at positions you know, for example those that
> `.find()` gave you. For "the first n characters", use `.chars().take(n)`.

***

## Everyday String Methods

Most of the methods you use every day exist, some under another name. Here is a line as a till sends it: the order, a
note and the status. Both programs take it apart.

Two things to look for. `split` doesn't give you a list: it gives you the pieces one by one, and `.collect()` gathers them
into a `Vec`. And `join` is the other way round: you call it on the list and pass the separator.

```python
# Python
line = "1042;no sugar;PAID"
lower = line.lower()                # "1042;no sugar;paid"
sugar = "sugar" in line             # True
paid = lower.endswith(";paid")      # True
parts = line.split(";")             # ["1042", "no sugar", "PAID"]
joined = ",".join(parts)            # "1042,no sugar,PAID"
status = "  paid ".strip()          # "paid"
```

```rust
// Rust
let line = "1042;no sugar;PAID";
let lower = line.to_lowercase();                   // String — a new text
let sugar = line.contains("sugar");                // bool
let paid = lower.ends_with(";paid");               // bool
let parts: Vec<&str> = line.split(';').collect();  // A list of views
let joined = parts.join(",");                      // String
let status = "  paid ".trim();                     // &str — no copy!
```

| Python | Rust | You get |
|--------|------|---------|
| `s.strip()` | `s.trim()` | `&str` |
| `s.lstrip()` / `s.rstrip()` | `s.trim_start()` / `s.trim_end()` | `&str` |
| `s.upper()` / `s.lower()` | `s.to_uppercase()` / `s.to_lowercase()` | `String` |
| `s.replace("a", "b")` | `s.replace("a", "b")` | `String` |
| `"x" in s` | `s.contains("x")` | `bool` |
| `s.startswith("x")` / `s.endswith("x")` | `s.starts_with("x")` / `s.ends_with("x")` | `bool` |
| `s.find("x")` (or `-1`) | `s.find("x")` | `Some(byte position)` or `None` |
| `s.split(",")` | `s.split(',')` | The pieces, each a `&str` |
| `s.split()` | `s.split_whitespace()` | The words, each a `&str` |
| `s.splitlines()` | `s.lines()` | The lines, each a `&str` |
| `"-".join(parts)` | `parts.join("-")` | `String` |
| `s * 3` | `s.repeat(3)` | `String` |
| `a + b` | `format!("{a}{b}")` | `String` |

About that last row: `"a" + "b"` does not compile, because neither side owns memory that could
grow. `format!` always works, so use it until you know better.

> **Key insight**: Some operations return `&str` (no copy), others return `String`.
> `.trim()` only has to point at part of the original text, so it returns a view.
> `.to_uppercase()` has to write new text somewhere, so it returns a new `String`.
> So the return type shows you which methods copy. In Python you cannot see that.

***

## Printing and String Formatting

You already know most of this from f-strings. Two things differ: only plain names fit inside `{}`, and `{:?}` prints like `repr()`.

### Basic Output
```python
# Python
order, cups = 1042, 2
print("Nightly job started")
print("order:", order, "cups:", cups)     # Space-separated
print(f"order: {order}, cups: {cups}")    # f-string
print(f"to pay: {cups * 300}")            # Any expression works
```

```rust
// Rust
let (order, cups) = (1042, 2);
println!("Nightly job started");
println!("order: {} cups: {}", order, cups);  // Each {} takes the next argument
println!("order: {order}, cups: {cups}");     // Inline variables
println!("to pay: {}", cups * 300);           // Expressions go AFTER the string
```

Inline variables look like f-strings, but only plain names fit inside the braces. No
attributes, no sums, no method calls:

```rust,compile_fail
let name = "Alice";
println!("{name.len()}");   // ❌ invalid format string: expected `}`, found `.`
```

The `!` means `println!` is a macro: the compiler reads the format string while it builds
your program. Count wrong, as in `println!("{} {}", name)`, and it does not compile.

### Format Specifiers

What follows the `:` is nearly the same as in Python:

```python
# Python formatting
print(f"{3.14159:.2f}")          # "3.14" — 2 decimal places
print(f"{42:05d}")               # "00042" — zero-padded
print(f"{255:#x}")               # "0xff" — hex
print(f"{42:>10}")               # "        42" — right-aligned
print(f"{'left':<10}|")          # "left      |" — left-aligned
```

```rust
// Rust formatting (very similar to Python!)
println!("{:.2}", 3.14159);         // "3.14" — 2 decimal places
println!("{:05}", 42);              // "00042" — zero-padded
println!("{:#x}", 255);             // "0xff" — hex
println!("{:>10}", 42);             // "        42" — right-aligned
println!("{:<10}|", "left");        // "left      |" — left-aligned
```

The specifier also works after an inline name: `{price:.2}`. There is no `f` or `d` at the end,
because Rust already knows the type.

### Debug Printing

`{}` is for your users, `{:?}` is for you. It is Rust's `repr()`: it adds quotes to text, and it
works on lists, where `{}` does not compile.

```python
# Python — repr() and pprint
from pprint import pprint

print(repr("hi\n"))                # 'hi\n'
print(repr([1, 2, 3]))             # [1, 2, 3]
pprint({"key": [1, 2, 3]})         # Pretty-printed, one line if it fits
```

```rust
// Rust — {:?} and {:#?}
println!("{:?}", "hi\n");              // "hi\n" — quotes and escapes visible
println!("{:?}", vec![1, 2, 3]);       // [1, 2, 3] — Debug format
println!("{:#?}", vec![1, 2, 3]);      // Pretty-printed, one item per line
```

### Quick Reference

| Python | Rust | Notes |
|--------|------|-------|
| `print(x)` | `println!("{}", x)` or `println!("{x}")` | Display format |
| `print(repr(x))` | `println!("{:?}", x)` | Debug format |
| `f"Hello {name}"` | `format!("Hello {name}")` | Returns String |
| `f"{{}}"` | `format!("{{}}")` | Literal braces, same trick |
| `print(x, end="")` | `print!("{x}")` | No newline (`print!` vs `println!`) |
| `print(x, file=sys.stderr)` | `eprintln!("{x}")` | Print to stderr |
| `sys.stdout.write(s)` | `print!("{s}")` | No newline |

> 📌 **See also**: [Ch. 6 — Ownership and Borrowing](ch06-ownership-and-borrowing.md) explains what "owned" and "borrowed" really mean, and why `String` and `&str` have to be two types.

***

## Practice

**The nightly job.** Tills do not send numbers. They send lines of text, such as `1042;no sugar;paid`: the order, a note, and whether the payment worked. Before you can count what was paid and what failed, somebody has to read that text. That is the only reason to care about strings here.

6 quick exercises, one to three minutes each. Start with the first: each one is a piece of [the same system](ch00-introduction.md#the-system-you-work-on).

| Exercise | What you practise | Kind |
|----------|-------------------|-------|
| `ch04 1` | Who owns the status? | fix |
| `ch04 2` | A line in the report | write |
| `ch04 3` | Tills are messy | write |
| `ch04 4` | Did it fail? | write |
| `ch04 5` | A column for the barista | predict |
| `ch04 6` | Cents to euros | write |
