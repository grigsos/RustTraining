## Python Collections vs Rust Collections

> **What you'll learn:** Rust tuples vs Python tuples, arrays and slices, `Vec<T>` vs `list`,
> `HashMap<K, V>` vs `dict` (and why its order is random), `HashSet<T>` vs `set`, and what moves when you put a value into a collection.
>
> **Difficulty:** 🟢 Beginner

Every Python collection you use daily has a Rust partner. Two things change: a
collection **owns** what you put in it and, tuples aside, holds only **one** element type.

***

## Tuples and Destructuring

```python
# Python — tuples are immutable sequences
point = (3.0, 4.0)
x, y = point                    # Unpacking
print(f"x={x}, y={y}")          # x=3.0, y=4.0

# Tuples can hold mixed types
record = ("Alice", 30, True)
name, age, active = record

# Access by index
first = record[0]               # "Alice"
second = record[1]              # 30
```

```rust
// Rust — tuples are fixed-size, typed, can hold mixed types
let point: (f64, f64) = (3.0, 4.0);
let (x, y) = point;              // Destructuring (same as Python unpacking)
println!("x={x}, y={y}");        // x=3, y=4  ({x:?} would print 3.0)

// Mixed types
let record: (&str, i32, bool) = ("Alice", 30, true);
let (name, age, active) = record;

// Access by index: a dot, not brackets
let first = record.0;            // "Alice"
let second = record.1;           // 30
# assert_eq!((first, second), (name, age));
# assert!(active);
```

### When to Use Tuples vs Structs

The guidance is the same as for tuple vs `NamedTuple` vs dataclass in Python:

- Two or three values that belong together for a moment, such as `(min, max)` → a tuple is fine
- You would have to remember what `.0` and `.1` mean → use a struct
- It needs methods → use a struct ([Ch. 7](ch07-structs-and-methods.md))

***

## Arrays and Slices

Python's `list` does one job that Rust splits into three: the **array** (fixed size), the
**`Vec`** (growable, next section) and the **slice** (a borrowed view into either of them).

### Python Lists vs Rust Arrays
```python
# Python — lists are dynamic, heterogeneous
numbers = [1, 2, 3, 4, 5]       # Can grow, shrink, hold mixed types
numbers.append(6)
mixed = [1, "two", 3.0]         # Mixed types allowed
zeros = [0] * 10
```

```rust
// Rust — an array has a fixed size and one element type
let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // The size is part of the type!
// numbers.push(6);              // ❌ Arrays can't grow
// let mixed = [1, "two", 3.0];  // ❌ One type only (use an enum, see Ch. 8)
let zeros = [0; 10];             // Ten zeros: [value; count]
# assert_eq!(numbers.len() + zeros.len(), 15);
```

### Slicing: Copy vs View
```python
# Python — slicing a list creates a copy
data = [10, 20, 30, 40, 50]
first_three = data[:3]          # New list: [10, 20, 30]
last_two = data[-2:]            # New list: [40, 50]
reversed_data = data[::-1]      # New list: [50, 40, 30, 20, 10]
```

```rust
// Rust — slicing creates a view (a reference into data)
let data = [10, 20, 30, 40, 50];
let first_three = &data[..3];              // &[i32], view: [10, 20, 30]

// No negative indexing — use .len()
let last_two = &data[data.len() - 2..];    // &[i32], view: [40, 50]

// Reverse: walk backwards and collect into a new Vec
let reversed: Vec<i32> = data.iter().rev().copied().collect();  // copied(): &i32 → i32
# assert_eq!(first_three, [10, 20, 30]);
# assert_eq!(last_two, [40, 50]);
# assert_eq!(reversed, [50, 40, 30, 20, 10]);
```

A slice is a borrow, so the borrowing rules from [Ch. 6](ch06-ownership-and-borrowing.md) apply:
while you hold a slice, nobody can change the data under it.

> **Key insight**: Write function parameters as `&[i32]`, not `&Vec<i32>`. A slice parameter accepts
> an array, a `Vec` or a part of either one.

***

## Vec vs list

`Vec<T>` is Rust's growable, heap-allocated array — the closest equivalent to Python's `list`.
Read `Vec<T>` as `list[T]`: the `T` stands for whatever element type you choose.

### Creating Vectors
```python
# Python — creating lists
numbers = [1, 2, 3]
empty = []
repeated = [0] * 10
from_range = list(range(1, 6))
```

```rust
// Rust — creating vectors
let numbers = vec![1, 2, 3];             // vec! macro (like a list literal)
let empty: Vec<i32> = Vec::new();        // Nothing in it yet, so name the type
let repeated = vec![0; 10];              // [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
let from_range: Vec<i32> = (1..6).collect(); // [1, 2, 3, 4, 5]
# assert_eq!(numbers.len() + empty.len() + repeated.len() + from_range.len(), 18);
```

### Common Operations
```python
# Python — list operations
nums = [1, 2, 3]
nums.append(4)                  # [1, 2, 3, 4]
nums.extend([5, 6])             # [1, 2, 3, 4, 5, 6]
nums.insert(0, 0)               # [0, 1, 2, 3, 4, 5, 6]
last = nums.pop()               # 6, nums = [0, 1, 2, 3, 4, 5]
length = len(nums)              # 6
nums.reverse()                  # In-place reverse
sorted_copy = sorted(nums)      # New sorted list
nums.sort()                     # In-place sort
contains = 3 in nums            # True
index = nums.index(3)           # 3 (ValueError if missing)
```

```rust
// Rust — Vec operations
let mut nums = vec![1, 2, 3];          // `mut`, because we are going to change it
nums.push(4);                          // [1, 2, 3, 4]
nums.extend([5, 6]);                   // [1, 2, 3, 4, 5, 6]
nums.insert(0, 0);                     // [0, 1, 2, 3, 4, 5, 6]
let last = nums.pop();                 // Some(6), nums = [0, 1, 2, 3, 4, 5]
let length = nums.len();               // 6
nums.reverse();                        // In-place reverse
let mut sorted_copy = nums.clone();
sorted_copy.sort();                    // Sort a clone
nums.sort();                           // In-place sort
let contains = nums.contains(&3);      // true
let index = nums.iter().position(|&x| x == 3); // Some(3), or None if missing
# assert_eq!((last, length, contains, index), (Some(6), 6, true, Some(3)));
# assert_eq!(nums, sorted_copy);
```

Forget the `mut` and `nums.push(4)` does not compile: `let` freezes the whole `Vec`, not just the name.

### Reading an Element: `[i]` or `get`

Indexing *panics* (crashes) on a bad index, much like Python's `IndexError`. The gentler way is `get`, which returns an
`Option`, so the compiler makes you think about the missing case:

```python
# Python — check the length yourself
langs = ["Python", "Rust"]
print(langs[0])                 # Python (IndexError if missing)

i = 5
if i < len(langs):
    print(f"found {langs[i]}")
else:
    print("nothing there")      # nothing there
```

```rust
// Rust — get() returns Some(&item) or None
let langs = vec![String::from("Python"), String::from("Rust")];
println!("{}", langs[0]);       // Python (panics if missing)

match langs.get(5) {
    Some(lang) => println!("found {lang}"),  // lang is a &String: a look, not a copy
    None => println!("nothing there"),       // nothing there
}
```

Why `Option<&T>` and not `Option<T>`? The `Vec` owns its items, so `get` only lends you one.
Handing out the item itself would leave a hole in the `Vec`. For the same reason, you cannot move a
`String` out with plain indexing:

```rust
let mut langs = vec![String::from("Python"), String::from("Rust")];
// let first = langs[0];        // ❌ E0507: cannot move out of index of `Vec<String>`
let look = &langs[0];           // ✅ Borrow it
let copy = langs[0].clone();    // ✅ Make your own copy
# assert_eq!(look, &copy);
let taken = langs.remove(0);    // ✅ Really take it out: langs is now ["Rust"]
# assert_eq!(taken, copy);
# assert_eq!(langs, ["Rust"]);
```

Simple `Copy` types such as `i32` don't have this problem: `let n = nums[0];` just copies the number.

### Quick Reference

| Python | Rust | Notes |
|--------|------|-------|
| `lst.append(x)` | `vec.push(x)` | Moves `x` into the `Vec` |
| `lst.extend(other)` | `vec.extend(other)` | Moves `other` (clone it to keep it) |
| `lst.pop()` | `vec.pop()` | Returns `Option<T>` |
| `lst.insert(i, x)` | `vec.insert(i, x)` | |
| `lst.remove(x)` | `vec.iter().position(\|v\| v == &x).map(\|i\| vec.remove(i))` | Removes first match only (use `retain` to remove all) |
| `del lst[i]` | `vec.remove(i)` | Returns the removed element |
| `len(lst)` | `vec.len()` | |
| `x in lst` | `vec.contains(&x)` | |
| `lst.sort()` | `vec.sort()` | Floats need `vec.sort_by(f64::total_cmp)` |
| `sorted(lst)` | Clone, then sort | |
| `lst[i]` | `vec[i]` | Panics if out of bounds; `&vec[i]` for non-`Copy` items |
| `lst[i] if i < len(lst) else default` | `vec.get(i).copied().unwrap_or(default)` | `get` returns `Option<&T>`; use `.cloned()` for `String` |
| `lst[1:3]` | `&vec[1..3]` | Returns a slice (no copy); panics if out of bounds |

***

## Collections Own Their Items

A Python list stores references, so your variable and the list share one object. A Rust collection
takes ownership: pushing a `String` **moves** it, just like passing it to a function in Ch. 6.

```python
# Python — the list and the variable share the object
name = "Alice"
names = []
names.append(name)
print(name, names)              # Alice ['Alice']
```

```rust,compile_fail,E0382
// Rust — push moves the String into the Vec
let name = String::from("Alice");
let mut names = Vec::new();
names.push(name);               // name moves into the Vec
println!("{name} {names:?}");   // ❌ Error: borrow of moved value: `name`
```

If you still need the variable, push a copy: `names.push(name.clone())`. `insert` on a `HashMap`
follows the same rule for both the key and the value.

Loops can move too. A plain `for` over a `Vec` uses the whole `Vec` up:

```rust
let words = vec![String::from("hello"), String::from("world")];

for word in &words {            // Borrow: word is a &String
    println!("{word}");
}
println!("{}", words.len());    // 2 — words is still ours

for word in words {             // Move: word is a String that you now own
    println!("{word}");
}
// println!("{}", words.len()); // ❌ Error: words was moved into the loop
```

So `for word in &words` is your default choice. Use `for word in &mut words` when you want to change the items in place.

***

## HashMap vs dict

`HashMap<K, V>` is Rust's hash map — the partner of Python's `dict`, with one big difference: it has no order.

### Creating HashMaps
```python
# Python — creating dicts
scores = {"Alice": 100, "Bob": 85}
empty = {}
pairs = [("x", 1), ("y", 2)]
from_pairs = dict(pairs)

names = ["a", "b"]
values = [1, 2]
zipped = dict(zip(names, values))
```

```rust
// Rust — creating HashMaps
use std::collections::HashMap;   // Not built in: you have to import it

let scores = HashMap::from([("Alice", 100), ("Bob", 85)]);
let empty: HashMap<String, i32> = HashMap::new();
let pairs = [("x", 1), ("y", 2)];
let from_pairs: HashMap<&str, i32> = pairs.into_iter().collect();

let names = vec!["a", "b"];
let values = vec![1, 2];
let zipped: HashMap<_, _> = names.into_iter().zip(values).collect(); // `_` = work it out for me
# assert_eq!(scores.len() + empty.len() + from_pairs.len(), 4);
# assert_eq!(zipped["b"], 2);
```

### Common Operations
```python
# Python — dict operations
d = {"a": 1, "b": 2}
d["c"] = 3                      # Insert or overwrite
val = d["a"]                    # 1 (KeyError if missing)
val = d.get("z", 0)             # 0 (default if missing)
del d["b"]                      # Remove
exists = "a" in d               # True
keys = list(d.keys())           # ["a", "c"]
values = list(d.values())       # [1, 3]
length = len(d)                 # 2
```

```rust
// Rust — HashMap operations
use std::collections::HashMap;

let mut d = HashMap::from([("a", 1), ("b", 2)]);
d.insert("c", 3);                           // Insert or overwrite
let val = d["a"];                           // 1 (panics if missing)
let val = d.get("z").copied().unwrap_or(0); // 0 (default if missing)
d.remove("b");                              // Remove
let exists = d.contains_key("a");           // true
let keys: Vec<_> = d.keys().collect();      // "a" and "c", in ANY order
let values: Vec<_> = d.values().collect();  // 1 and 3, in ANY order
let length = d.len();                       // 2
# assert_eq!((val, exists, keys.len(), values.len(), length), (0, true, 2, 2, 2));
```

`d["c"] = 3` does not compile in Rust: square brackets only read. Use `insert` to write.

`get` works as it does on a `Vec`: the map keeps the value and lends you a reference, wrapped in an
`Option`. If you only care about the `Some` case, open it with `if let` from
[Ch. 8](ch08-enums-and-pattern-matching.md): `if let Some(score) = scores.get("Alice") { ... }`.

### HashMap Has No Order

A Python `dict` remembers insertion order. A `HashMap` does not, and its order is **random**:
run the same program twice and you can get two different orders. (Each map gets a random hash seed,
which protects servers against attackers who pick colliding keys.)

```python
# Python — insertion order, every time
stock = {"pears": 3, "apples": 7, "figs": 1}
for fruit, count in stock.items():
    print(f"{fruit}: {count}")   # pears, apples, figs
```

```rust
// Rust — a different order from run to run
use std::collections::HashMap;

let stock = HashMap::from([("pears", 3), ("apples", 7), ("figs", 1)]);
for (fruit, count) in &stock {
    println!("{fruit}: {count}");  // figs, pears, apples? Or apples, figs, pears?
}
```

There are two common fixes. Sort the keys when you need them in order, or use a `BTreeMap`, which
always keeps its keys sorted:

```python
# Python — sorted by key
stock = {"pears": 3, "apples": 7, "figs": 1}
for fruit in sorted(stock):
    print(f"{fruit}: {stock[fruit]}")  # apples, figs, pears
```

```rust
use std::collections::{BTreeMap, HashMap};

// Rust — fix 1: collect the keys and sort them
let stock = HashMap::from([("pears", 3), ("apples", 7), ("figs", 1)]);
let mut fruits: Vec<_> = stock.keys().collect();
fruits.sort();
for fruit in fruits {
    println!("{fruit}: {}", stock[fruit]);  // apples, figs, pears
}

// Rust — fix 2: a BTreeMap is always sorted by key
let stock = BTreeMap::from([("pears", 3), ("apples", 7), ("figs", 1)]);
for (fruit, count) in &stock {
    println!("{fruit}: {count}");           // apples, figs, pears
}
```

`BTreeMap` has nearly the same methods as `HashMap`, so switching is often a one-word change. If you
need *insertion* order, as in `dict`, use `IndexMap` from the `indexmap` crate.

> **Key insight**: Never let output or a test depend on `HashMap` order. It may pass today and fail tomorrow.

### The Entry API

Counting and grouping need "get the value, or put a default there first". Python has `defaultdict` and
`setdefault`; Rust has `entry`:

```python
# Python — defaultdict
from collections import defaultdict

words = ["red", "blue", "red"]
word_count = defaultdict(int)
for word in words:
    word_count[word] += 1

print(word_count["red"])         # 2
```

```rust
// Rust — entry() + or_insert()
use std::collections::HashMap;

let words = ["red", "blue", "red"];
let mut word_count: HashMap<&str, i32> = HashMap::new();
for word in words {
    *word_count.entry(word).or_insert(0) += 1;
}

println!("{}", word_count["red"]);  // 2
```

Read that line from the inside out. `entry(word)` finds the slot for the key. `or_insert(0)` fills it if it
is empty, and returns a `&mut i32` that points at the value. The `*` follows that reference, so
`+= 1` changes the number inside the map.

### Quick Reference

| Python | Rust | Notes |
|--------|------|-------|
| `d[key] = val` | `d.insert(key, val)` | Moves both; returns `Option<V>` (old value) |
| `d[key]` | `d[&key]` | Panics if missing |
| `d.get(key)` | `d.get(&key)` | Returns `Option<&V>` |
| `d.get(key, default)` | `d.get(&key).copied().unwrap_or(default)` | `.cloned()` for `String` values |
| `key in d` | `d.contains_key(&key)` | |
| `del d[key]` | `d.remove(&key)` | Returns `Option<V>`, no error if missing |
| `d.keys()` | `d.keys()` | Iterator, random order |
| `d.values()` | `d.values()` | Iterator, random order |
| `d.items()` | `d.iter()` or `&d` in a `for` | Iterator of `(&K, &V)`, random order |
| `len(d)` | `d.len()` | |
| `d.update(other)` | `d.extend(other)` | Moves `other` (clone it to keep it) |
| `defaultdict(int)` | `*d.entry(k).or_insert(0) += 1` | Entry API |
| `d.setdefault(k, v)` | `d.entry(k).or_insert(v)` | Entry API, returns `&mut V` |

***

## HashSet vs set

A `HashSet<T>` is a `HashMap` with keys and no values. Use it for unique items and fast "is it in there?" checks.

```python
# Python — sets
langs = {"python", "rust"}
langs.add("rust")                # Already there: nothing happens
print(len(langs))                # 2
print("rust" in langs)           # True

other = {"rust", "go"}
both = langs & other             # {'rust'}
either = langs | other           # 3 items
only_langs = langs - other       # {'python'}
```

```rust
// Rust — HashSet
use std::collections::HashSet;

let mut langs = HashSet::from(["python", "rust"]);
let is_new = langs.insert("rust");       // false: already there
println!("{}", langs.len());             // 2
println!("{}", langs.contains("rust"));  // true

let other = HashSet::from(["rust", "go"]);
let both = &langs & &other;              // {"rust"} — the `&`s in front borrow both sets
let either = &langs | &other;            // 3 items
let only_langs = &langs - &other;        // {"python"}
# assert!(!is_new);
# assert_eq!((both.len(), either.len(), only_langs.len()), (1, 3, 1));
```

A `HashSet` has the same random order as a `HashMap`, and `BTreeSet` is its sorted twin. To use your own
struct as a key or set item, put `#[derive(PartialEq, Eq, Hash)]` on it. This does not work with `f64`
fields, because a float can be `NaN`, which is not even equal to itself.

### Other Collections

| Python | Rust | Notes |
|--------|------|-------|
| `collections.deque` | `VecDeque<T>` | Fast at both ends |
| `heapq` | `BinaryHeap<T>` | Largest first (`heapq` is smallest first): wrap items in `Reverse` |
| `dict` / `OrderedDict` for its order | `IndexMap` (crate) | Keeps insertion order |
| `sortedcontainers.SortedDict` / `SortedSet` | `BTreeMap<K, V>` / `BTreeSet<T>` | Sorted by key |

All but `IndexMap` live in `std::collections`.

> 📌 **See also**: [Ch. 14 — Closures and Iterators](ch14-closures-and-iterators.md) shows how to filter, transform and collect all of these in one chain.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Word Frequency Counter</strong> (click to expand)</summary>

**Challenge**:

1. Write a function that takes a `&str` sentence and returns a `HashMap<String, usize>` of word frequencies (case-insensitive). In Python this is `Counter(s.lower().split())`.
2. Write a second function that returns the top 3 words as a `Vec<(String, usize)>`: highest count first, and words with the same count in alphabetical order. In Python this is `sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))[:3]`.

**Hint**: A `HashMap` can't be sorted, but a `Vec` can: `counts.into_iter().collect()` turns the map into a `Vec` of pairs. Then `sort_by` takes a function that compares two items. `a.cmp(b)` sorts upwards, `b.cmp(a)` downwards, and `.then(...)` breaks ties.

<details>
<summary>🔑 Solution</summary>

```rust
use std::collections::HashMap;

fn word_frequencies(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let key = word.to_lowercase();
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

fn top_three(counts: HashMap<String, usize>) -> Vec<(String, usize)> {
    let mut pairs: Vec<(String, usize)> = counts.into_iter().collect();
    // .1 is the count (b first = largest first), .0 is the word
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    pairs.truncate(3);           // Keep at most 3; fine if there are fewer
    pairs
}

fn main() {
    let text = "The quick brown fox jumps over the lazy fox";
    let counts = word_frequencies(text);
    println!("{} different words", counts.len());  // 7 different words

    for (word, count) in top_three(counts) {       // counts moves in here
        println!("{word}: {count}");
    }
    // fox: 2
    // the: 2
    // brown: 1
}
```

**Key takeaway**: `entry().or_insert()` is Rust's equivalent of `defaultdict` or `Counter`. The `*` is needed because `or_insert` returns `&mut usize`. Without the tie-break on the word, "fox" and "the" would swap places at random between runs, because the pairs come out of the `HashMap` in random order.

</details>
</details>

***
