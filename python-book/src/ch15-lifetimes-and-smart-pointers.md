## Lifetimes and Smart Pointers

> **What you'll learn:** Why a struct that holds a reference needs `'a` (and why you usually want to own the data instead),
> what `'static` means, and the four tools for when one owner is not enough: `Box`, `Rc`, `RefCell` and `Weak`.
>
> **Difficulty:** 🔴 Advanced

In Python every name is a shared reference, and every object may point at every other object. You never had to
choose. In Rust the default is one owner, and everything else is a choice you write down in the type.
This chapter is about those choices. You will not need them every day, so it is fine to come back later.

### A Struct That Borrows

In [Ch. 6](ch06-ownership-and-borrowing.md) you gave the compiler a name, `'a`, to link the result of a function to its inputs.
A struct that holds a reference needs the same. Leave it out, and the compiler asks for it:

```rust,compile_fail,E0106
struct Excerpt {
    text: &str,   // ❌ E0106: missing lifetime specifier
}
```

Why does it care? The struct does not own the text. Somebody else does, and the struct must not outlive it.

```python
# Python — the object keeps the text alive, so there is nothing to say
from dataclasses import dataclass


@dataclass
class Excerpt:
    text: str

    def word_count(self) -> int:
        return len(self.text.split())


article = "Rust is fast. It is also strict."
excerpt = Excerpt(article[:13])
print(excerpt.text, excerpt.word_count())  # Rust is fast. 3
```

```rust
// Rust — 'a says: "an Excerpt is only usable while the text it borrows is alive"
struct Excerpt<'a> {
    text: &'a str,
}

impl Excerpt<'_> {   // '_ = "there is a lifetime here, I don't need its name"
    fn word_count(&self) -> usize {
        self.text.split_whitespace().count()
    }
}

let article = String::from("Rust is fast. It is also strict.");
let excerpt = Excerpt { text: &article[..13] };  // no copy: it points into article
println!("{} {}", excerpt.text, excerpt.word_count());  // Rust is fast. 3
# assert_eq!(excerpt.word_count(), 3);
```

You never fill in `'a` yourself. The compiler does that each time you build an `Excerpt`, and then checks the owner:

```rust,compile_fail,E0505
# struct Excerpt<'a> { text: &'a str }
let article = String::from("Rust is fast. It is also strict.");
let excerpt = Excerpt { text: &article[..13] };
drop(article);                // ❌ E0505: cannot move out of `article` because it is borrowed
println!("{}", excerpt.text); // excerpt still points into it
```

### Own the Data First

One `'a` spreads. Every struct that contains an `Excerpt` needs a lifetime too, and so does every struct that contains
that one. So when you translate a Python class, start with a struct that owns its data:

```rust
struct Excerpt {
    text: String,   // our own copy: no lifetime, no questions
}

fn load() -> Excerpt {
    let article = String::from("Rust is fast. It is also strict.");
    Excerpt { text: article[..13].to_string() }  // article is freed here, and that is fine
}

println!("{}", load().text);  // Rust is fast.
```

| Your struct... | Field type |
|----------------|------------|
| is stored, returned or kept for a while | `String`, `Vec<T>` (start here) |
| is a short-lived view on data that somebody else holds, like a parser | `&'a str`, `&'a [T]` |

> **For Python developers**: Fighting with `'a` in your own structs is usually a sign that the struct should own its data.
> Copying a short string is cheap. Borrow later, if you measure that the copy matters.

### `'static` — Valid for the Whole Program

Text literals are built into the program file, so a reference to one can never go stale. That lifetime has a name:

```rust
fn level(score: i32) -> &'static str {  // borrows from no input, only from the program itself
    if score >= 80 { "pass" } else { "fail" }
}

println!("{}", level(90));  // pass
```

You will also meet it as a **bound**, `T: 'static`, for example in the errors of `thread::spawn` ([Ch. 17](ch17-concurrency.md)).
There it does not mean "lives forever". It means "holds no borrowed data that could expire". An owned
`String` or `Vec<i32>` always passes:

```rust
fn keep<T: 'static>(_value: T) {}

keep(String::from("owned"));  // ✅ owns its data
keep("literal");              // ✅ built into the program
// let name = String::from("Alice");
// keep(&name);               // ❌ E0597: `name` does not live long enough
```

If the compiler suggests adding `'static` to one of your references, it is rarely what you want. Pass an owned value instead.

***

## Smart Pointers

A *smart pointer* is a struct that points to a value and also manages it. When it is dropped, it cleans up.
With `Box` and `Rc` you can work almost as if you had the value itself: `folder.name` works on a `Folder` and on a `Box<Folder>`.
The trait behind that is `Deref`. (`RefCell` and `Weak` make you ask first, as you will see.)

We build one example in four steps: folders on a disk. This is the Python version, and it does everything at once:

```python
# Python — every name and every attribute is a shared reference
from dataclasses import dataclass


@dataclass
class Folder:
    name: str
    parent: Folder | None = None

    def path(self) -> str:
        if self.parent is None:
            return self.name
        return f"{self.parent.path()}/{self.name}"


home = Folder("home")
docs = Folder("docs", home)
pics = Folder("pics", home)  # two folders share one parent
home.name = "greg"  # and both see the change
print(docs.path(), pics.path())  # greg/docs greg/pics
```

In Rust, each of those abilities is a separate tool, and step 4 adds one more:

| Step | We want | Tool |
|------|---------|------|
| 1 | a folder that contains a folder | `Box<T>` |
| 2 | two folders with the same parent | `Rc<T>` |
| 3 | to rename that shared parent | `RefCell<T>` |
| 4 | a parent that also knows its children | `Weak<T>` |

### Step 1: `Box` — A Type That Contains Itself

The obvious struct does not compile:

```rust,compile_fail,E0072
struct Folder {
    name: String,
    parent: Option<Folder>,  // ❌ E0072: recursive type `Folder` has infinite size
}
```

A struct holds its fields directly, not pointers to them. So a `Folder` would need room for a `Folder`, which needs
room for a `Folder`, and so on. You met `Box` in [Ch. 12](ch12-traits-and-generics.md), and it helps here for the same reason: a pointer has a fixed size.

```rust
struct Folder {
    name: String,
    parent: Option<Box<Folder>>,  // a pointer: always the same size
}

impl Folder {
    fn path(&self) -> String {
        match &self.parent {
            Some(parent) => format!("{}/{}", parent.path(), self.name),
            None => self.name.clone(),
        }
    }
}

let home = Folder { name: String::from("home"), parent: None };
let docs = Folder { name: String::from("docs"), parent: Some(Box::new(home)) };
println!("{}", docs.path());  // home/docs
# assert_eq!(docs.path(), "home/docs");
```

A `Vec<Folder>` field would compile without a `Box`, because a `Vec` already keeps its items on the heap.

### Step 2: `Rc` — Several Owners

A `Box` has one owner, like any other value. So the second child is a problem:

```rust,compile_fail,E0382
# struct Folder { name: String, parent: Option<Box<Folder>> }
let home = Box::new(Folder { name: String::from("home"), parent: None });
let docs = Folder { name: String::from("docs"), parent: Some(home) };
let pics = Folder { name: String::from("pics"), parent: Some(home) };  // ❌ E0382: use of moved value: `home`
```

`Rc<T>` means *reference counted*, and it works like CPython's own counter. `Rc::clone` adds an owner without copying
the folder, and the last owner to go frees it.

```python
# Python — the interpreter counts for you
import sys

home = ["home"]
docs = {"parent": home}
pics = {"parent": home}
print(sys.getrefcount(home) - 1)  # 3 (minus one for the call itself)
del pics
print(sys.getrefcount(home) - 1)  # 2
```

```rust
// Rust — you ask for counting, with Rc
use std::rc::Rc;

struct Folder {
    name: String,
    parent: Option<Rc<Folder>>,
}

let home = Rc::new(Folder { name: String::from("home"), parent: None });
let docs = Folder { name: String::from("docs"), parent: Some(Rc::clone(&home)) };
let pics = Folder { name: String::from("pics"), parent: Some(Rc::clone(&home)) };
println!("{}", Rc::strong_count(&home));  // 3: home, docs and pics
drop(pics);
println!("{}", Rc::strong_count(&home));  // 2
# assert_eq!(Rc::strong_count(&home), 2);
# assert!(docs.parent.is_some() && docs.name == "docs" && home.name == "home");
```

`Rc` is for one thread only. Its thread-safe twin is `Arc` ([Ch. 17](ch17-concurrency.md)).

### Step 3: `RefCell` — Changing What You Share

Now rename the shared parent. `Rc` refuses, because it only hands out `&T`. With many owners there may be many readers,
and Ch. 6 said: many readers or one writer, never both.

```rust,compile_fail,E0594
# use std::rc::Rc;
# struct Folder { name: String }
let mut home = Rc::new(Folder { name: String::from("home") });
home.name = String::from("greg");  // ❌ E0594: cannot assign to data in an `Rc`
```

`RefCell<T>` keeps that rule, but checks it **while the program runs** instead of at compile time. You ask for access:
`.borrow()` to read, `.borrow_mut()` to write.

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Folder {
    name: String,
    parent: Option<Rc<RefCell<Folder>>>,
}

impl Folder {
    fn path(&self) -> String {
        match &self.parent {
            Some(parent) => format!("{}/{}", parent.borrow().path(), self.name),
            None => self.name.clone(),
        }
    }
}

let home = Rc::new(RefCell::new(Folder { name: String::from("home"), parent: None }));
let docs = Folder { name: String::from("docs"), parent: Some(Rc::clone(&home)) };
let pics = Folder { name: String::from("pics"), parent: Some(Rc::clone(&home)) };

home.borrow_mut().name = String::from("greg");  // `home` itself is not even `mut`
println!("{} {}", docs.path(), pics.path());    // greg/docs greg/pics
# assert_eq!(docs.path(), "greg/docs");
```

This now does what the Python version did. Read the type from the outside in: many owners (`Rc`) of one
checked cell (`RefCell`) around one `Folder`.

> **Key insight**: `Rc<RefCell<T>>` is Python's normal object model: shared and changeable. In Python you get it
> everywhere without asking. In Rust you ask for it, in the few places that need it.

### The Price: A Panic Instead of a Compile Error

`RefCell` is not "anything goes". Break the rule, and the program compiles and then panics:

```rust,should_panic
use std::cell::RefCell;

let scores = RefCell::new(vec![70, 80]);
let mut mine = scores.borrow_mut();
let mut yours = scores.borrow_mut();  // 💥 panics here: `mine` is still in use
mine.push(90);
yours.push(100);
```

The message (shortened):

```text
thread 'main' panicked at src/main.rs:
RefCell already borrowed
```

Two `.borrow()` calls at once are fine. A `.borrow_mut()` next to any other borrow is not. **The fix** is to keep each borrow short:

```rust
use std::cell::RefCell;

let scores = RefCell::new(vec![70, 80]);
scores.borrow_mut().push(90);   // the borrow ends with this line
{
    let mut mine = scores.borrow_mut();
    mine.push(100);
}                               // ...and this one at the closing brace
println!("{:?}", scores.borrow());  // [70, 80, 90, 100]
```

Notice the difference with `&mut`: a plain borrow ends at its last use, but a `RefCell` borrow you keep in a variable
ends when that variable is dropped. If you cannot be sure that nobody else is using the value, `.try_borrow_mut()` returns a `Result` instead of panicking.

### Step 4: `Weak` — Breaking a Cycle

Finally, `home` should know its children. Now parent and child point at each other, and counting alone
can never free them. CPython has a garbage collector for exactly this case. `Rc` has none.

```python
# Python — the garbage collector finds the cycle
import gc
from dataclasses import dataclass, field


@dataclass
class Folder:
    name: str
    parent: Folder | None = None
    children: list[Folder] = field(default_factory=list)

    def __del__(self) -> None:
        print("freed", self.name)


home = Folder("home")
docs = Folder("docs", parent=home)
home.children.append(docs)
del home, docs  # prints nothing yet: they still point at each other
gc.collect()  # freed home, freed docs
```

```rust
// Rust — nobody finds the cycle: this LEAKS
use std::cell::RefCell;
use std::rc::Rc;

struct Folder {
    name: String,
    parent: Option<Rc<RefCell<Folder>>>,
    children: Vec<Rc<RefCell<Folder>>>,
}

impl Drop for Folder {   // runs when a Folder is freed, like __del__
    fn drop(&mut self) {
        println!("freed {}", self.name);
    }
}

let home = Rc::new(RefCell::new(Folder { name: String::from("home"), parent: None, children: vec![] }));
let docs = Rc::new(RefCell::new(Folder { name: String::from("docs"), parent: None, children: vec![] }));
docs.borrow_mut().parent = Some(Rc::clone(&home));
home.borrow_mut().children.push(Rc::clone(&docs));
println!("{} {}", Rc::strong_count(&home), Rc::strong_count(&docs));  // 2 2
# assert!(docs.borrow().parent.is_some());
# assert_eq!((Rc::strong_count(&home), Rc::strong_count(&docs)), (2, 2));
// The end: both counts drop to 1, never to 0. "freed" is never printed.
```

A leak is not *unsafe*: nothing points to freed memory. But a long-running program slowly fills up.

```text
Rc both ways:                        Weak on the way up:

  home ══owns══→ docs                  home ══owns══→ docs
  home ←══owns══ docs                  home ←--knows-- docs

  each waits for the other             home goes → docs goes
```

**The fix**: decide who owns whom. A parent owns its children, and a child only *knows* its parent. `Weak<T>` is a
pointer that does not count as an owner. The folder may be gone, so `.upgrade()` gives you an `Option<Rc<T>>`:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Folder {
    name: String,
    parent: Weak<RefCell<Folder>>,        // knows, does not own
    children: Vec<Rc<RefCell<Folder>>>,   // owns
}

impl Folder {
    fn new(name: &str) -> Rc<RefCell<Folder>> {
        Rc::new(RefCell::new(Folder {
            name: name.to_string(),
            parent: Weak::new(),          // points to nothing yet
            children: Vec::new(),
        }))
    }

    fn path(&self) -> String {
        match self.parent.upgrade() {     // is the parent still there?
            Some(parent) => format!("{}/{}", parent.borrow().path(), self.name),
            None => self.name.clone(),
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        println!("freed {}", self.name);
    }
}

fn add_child(parent: &Rc<RefCell<Folder>>, child: Rc<RefCell<Folder>>) {
    child.borrow_mut().parent = Rc::downgrade(parent);  // Rc → Weak
    parent.borrow_mut().children.push(child);
}

fn main() {
    let home = Folder::new("home");
    let docs = Folder::new("docs");
    add_child(&home, Rc::clone(&docs));

    println!("{}", docs.borrow().path());     // home/docs
    println!("{}", Rc::strong_count(&home));  // 1: docs does not count
#     assert_eq!((docs.borrow().path().as_str(), Rc::strong_count(&home)), ("home/docs", 1));

    drop(home);                               // freed home
    println!("{}", docs.borrow().path());     // docs — upgrade() returned None
#     assert_eq!(docs.borrow().path(), "docs");
}                                             // freed docs
```

Here `docs` outlives `home` only because `main` is an owner of it too. Python has the same idea in its `weakref` module.

***

## Which One Do I Need?

Start at the top, and stop at the first row that fits:

| I need... | Use | Python analogy | Borrow rules checked |
|-----------|-----|----------------|----------------------|
| one owner, others only look | `T` and `&T` | (no equivalent) | compile time |
| a recursive type, or a `dyn Trait` | `Box<T>` | every attribute is a pointer | compile time |
| several owners, read-only | `Rc<T>` | a shared tuple | compile time |
| to change a value behind a `&` | `RefCell<T>` | normal mutation | run time, panics |
| several owners who change it | `Rc<RefCell<T>>` | any normal object | run time, panics |
| to point back without owning | `Weak<T>` | `weakref.ref` | `upgrade()` gives an `Option` |
| several **threads** as owners | `Arc<T>`, or `Arc<Mutex<T>>` to change it | an object and a `threading.Lock` | the lock makes others wait |

Before you reach for `Rc<RefCell<T>>`, try something simpler: keep all items in one `Vec`, and let them refer to each other by
index. A `parent: Option<usize>` has no lifetime, no counter and no panic from a double borrow.

> 📌 **See also**: [Ch. 17 — Concurrency](ch17-concurrency.md) covers `Arc<Mutex<T>>` for multi-threaded shared state.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: The Shared Shopping List</strong> (click to expand)</summary>

**Challenge**: Translate this Python program. Alice and Bob share one list, and the reminder must not keep that list alive:

```python
import weakref
from dataclasses import dataclass, field


@dataclass
class ShoppingList:
    items: list[str] = field(default_factory=list)


@dataclass
class Person:
    shopping: ShoppingList

    def add(self, item: str) -> None:
        self.shopping.items.append(item)


def remind(ref: weakref.ref[ShoppingList]) -> str:
    shopping = ref()
    return "no list" if shopping is None else f"{len(shopping.items)} to buy"


shared = ShoppingList()
reminder = weakref.ref(shared)
alice, bob = Person(shared), Person(shared)
del shared
alice.add("milk")
bob.add("bread")
print(alice.shopping.items)  # ['milk', 'bread']
print(remind(reminder))  # 2 to buy
del alice, bob
print(remind(reminder))  # no list
```

**Hint**: a `Vec<String>` can play the part of `ShoppingList`. Which wrapper gives two owners? Which one lets them change it?

<details>
<summary>🔑 Solution</summary>

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

type Shared = Rc<RefCell<Vec<String>>>;  // a short name for a long type

struct Person {
    shopping: Shared,
}

impl Person {
    fn add(&self, item: &str) {  // &self is enough: the RefCell does the checking
        self.shopping.borrow_mut().push(item.to_string());
    }
}

fn remind(list: &Weak<RefCell<Vec<String>>>) -> String {
    match list.upgrade() {
        Some(list) => format!("{} to buy", list.borrow().len()),
        None => String::from("no list"),
    }
}

fn main() {
    let shared: Shared = Rc::new(RefCell::new(Vec::new()));
    let reminder = Rc::downgrade(&shared);
    let alice = Person { shopping: Rc::clone(&shared) };
    let bob = Person { shopping: shared };  // the last one can simply be moved in

    alice.add("milk");
    bob.add("bread");
    println!("{:?}", alice.shopping.borrow());  // ["milk", "bread"]
    println!("{}", remind(&reminder));          // 2 to buy
#     assert_eq!(remind(&reminder), "2 to buy");

    drop(alice);
    drop(bob);                                  // the last owner goes, and the list with it
    println!("{}", remind(&reminder));          // no list
#     assert_eq!(remind(&reminder), "no list");
}
```

**Key takeaway**: Each wrapper answers one question. `Rc`: who owns it? Everybody who holds one. `RefCell`: who may change it? One at a time, checked at run time. `Weak`: who only wants to know whether it is still there?

</details>
</details>

***
