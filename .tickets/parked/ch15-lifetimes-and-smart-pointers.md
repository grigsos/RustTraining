# Parked for Ch. 15 (Lifetimes and Smart Pointers)

Moved out of the old ch07 (now ch06), unchanged. The old chapter never had text on struct lifetimes or `'static`:
Ch. 15 must write both (findings/ch07.md, 12). Known mistakes to fix here: findings 5 (`RefCell` follows the same
borrow rules, checked while running, and panics) and 14 (no reason shown for `Box`, `Rc` is read-only, `Weak` never
shown, `Arc` needs `Mutex` to change data). Keep: the `Rc<RefCell<T>>` = Python object model insight.
Ch. 6 now teaches returned references, "no name needed for one input", and the minimal `longest`.

## Smart Pointers

For cases where single ownership is too restrictive, Rust provides smart pointers.
These are closer to Python's reference model — but explicit and opt-in.

```rust
// Box<T> — heap allocation with single owner (like Python's normal allocation)
let boxed = Box::new(42);  // Heap-allocated i32

// Rc<T> — reference counted (like Python's refcount!)
use std::rc::Rc;
let shared = Rc::new(vec![1, 2, 3]);
let clone1 = Rc::clone(&shared);  // Increment refcount
let clone2 = Rc::clone(&shared);  // Increment refcount
// All three point to the same Vec. When all are dropped, Vec is freed.
// Similar to Python's reference counting, but Rc does NOT handle cycles —
// use Weak<T> to break cycles (Python's GC handles cycles automatically)

// Arc<T> — atomic reference counting (Rc for multi-threaded code)
use std::sync::Arc;
let thread_safe = Arc::new(vec![1, 2, 3]);
// Use Arc when sharing across threads (Rc is single-threaded)

// RefCell<T> — runtime borrow checking (like Python's "anything goes" model)
use std::cell::RefCell;
let cell = RefCell::new(42);
*cell.borrow_mut() = 99;  // Mutable borrow at runtime (panics if double-borrowed)
```

### When to Use Each

| Smart Pointer | Python Analogy | Use Case |
|---------------|----------------|----------|
| `Box<T>` | Normal allocation | Large data, recursive types, trait objects |
| `Rc<T>` | Python's default refcount | Shared ownership, single-threaded |
| `Arc<T>` | Thread-safe refcount | Shared ownership, multi-threaded |
| `RefCell<T>` | Python's "just mutate it" | Interior mutability (escape hatch) |
| `Rc<RefCell<T>>` | Python's normal object model | Shared + mutable (graph structures) |

> **Key insight**: `Rc<RefCell<T>>` gives you Python-like semantics (shared, mutable data)
> but you have to opt in explicitly. Rust's default (owned, moved) is faster and avoids
> the overhead of reference counting. For graph-like structures with cycles, use `Weak<T>`
> to break reference loops — unlike Python, Rust's `Rc` has no cycle collector.

> 📌 **See also**: [Ch. 17 — Concurrency](ch17-concurrency.md) covers `Arc<Mutex<T>>` for multi-threaded shared state.


## Old lifetimes introduction (Ch. 6 has a corrected version)

### Lifetimes — A Brief Introduction
```rust
// Lifetimes answer: "How long does this reference live?"
// Usually the compiler infers them. You rarely write them explicitly.

// Simple case — compiler handles it:
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
// The compiler knows: the returned &str lives as long as the input &str

// When you need explicit lifetimes (rare):
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}
// 'a says: "the return value lives as long as both inputs"
```

> **For Python developers**: Don't worry about lifetimes initially. The compiler will
> tell you when you need them, and 95% of the time it infers them automatically.
> Think of lifetime annotations as hints you give the compiler when it can't figure
> out the relationships on its own.

