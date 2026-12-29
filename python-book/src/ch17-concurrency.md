## No GIL: True Parallelism

> **What you'll learn:** Threads and `move`, scoped threads that borrow your data, `Arc<Mutex<T>>` vs Python `threading.Lock`,
> channels vs `queue.Queue`, parallel loops with Rayon, and how `Send` and `Sync` let the compiler check all of it.
>
> **Difficulty:** 🔴 Advanced

The GIL (Global Interpreter Lock) is Python's biggest limitation for CPU-bound work.
Rust has no GIL — threads run truly in parallel, and the type system prevents data races
at compile time. (This describes Python's default build. The separate
[free-threaded build](https://docs.python.org/3/howto/free-threading-python.html) has no GIL, but no compile-time check either.)

```mermaid
gantt
    title CPU-bound Work: Python Threads vs Rust Threads
    dateFormat X
    axisFormat %s
    section Python (default build)
        Thread 1 :a1, 0, 4
        Thread 2 :a2, 4, 8
        Thread 3 :a3, 8, 12
        Thread 4 :a4, 12, 16
    section Rust (no GIL)
        Thread 1 :b1, 0, 4
        Thread 2 :b2, 0, 4
        Thread 3 :b3, 0, 4
        Thread 4 :b4, 0, 4
```

> **Key insight**: Python threads take turns for CPU work. Rust threads run at the same time: with 4 threads on 4 free cores,
> independent work can go up to 4 times as fast.
>
> 📌 **Prerequisite**: Make sure you're comfortable with [Ch. 6 — Ownership and Borrowing](ch06-ownership-and-borrowing.md) before tackling this chapter. `Arc`, `Mutex`, and move closures all build on ownership concepts.

***

## Starting Threads

### Spawn and Join

You give a thread a function to run, and you wait for it with `join`. In Rust, `join` also hands you the result.

```python
# Python — a thread has no return value, so use an executor
from concurrent.futures import ThreadPoolExecutor


def total(start: int, end: int) -> int:
    return sum(range(start, end))

with ThreadPoolExecutor() as pool:
    low = pool.submit(total, 0, 500)
    high = pool.submit(total, 500, 1000)
    print(low.result() + high.result())  # 499500
```

```rust
// Rust — join() waits, and returns what the closure returned
use std::thread;

fn total(start: u64, end: u64) -> u64 {
    (start..end).sum()
}

fn main() {
    let low = thread::spawn(|| total(0, 500));
    let high = thread::spawn(|| total(500, 1000));

    // join() gives a Result: it is Err if the thread panicked
    println!("{}", low.join().unwrap() + high.join().unwrap());  // 499500
}
```

If `main` ends first, Rust stops the other threads, finished or not. (Python waits for them, unless they are
daemon threads.) So keep the handles, and join them.

### `move` — Give the Thread Its Data

A spawned thread may live longer than the function that started it. So it may not borrow a local variable:

```rust,compile_fail,E0373
use std::thread;

fn main() {
    let names = vec!["Alice", "Bob"];
    let handle = thread::spawn(|| println!("{names:?}"));  // ❌ E0373
    handle.join().unwrap();
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `names`, which is owned by the current function
help: to force the closure to take ownership of `names` (and any other referenced variables), use the `move` keyword
```

The compiler's advice is right. `move` (Ch. 14) makes the closure the owner of what it uses:

```rust
use std::thread;

fn main() {
    let names = vec!["Alice", "Bob"];
    let handle = thread::spawn(move || {
        println!("{names:?}");  // ["Alice", "Bob"]
        names.len()
    });
    println!("{}", handle.join().unwrap());  // 2
    // `names` moved into the thread, so main can no longer use it
}
```

### Scoped Threads — Borrow Instead

Often you only want to split some work and carry on when it is done. `thread::scope` promises that every thread
inside it has finished before the scope ends. So these threads *may* borrow, with no `move` and no copies:

```python
# Python — leaving the `with` block waits for all threads
from concurrent.futures import ThreadPoolExecutor

scores = [90, 72, 84, 61]
with ThreadPoolExecutor() as pool:
    left = pool.submit(sum, scores[:2])   # a slice copies
    right = pool.submit(sum, scores[2:])

print(left.result() + right.result())     # 307
print(scores)                             # [90, 72, 84, 61]
```

```rust
// Rust — leaving the scope waits for all threads
use std::thread;

fn main() {
    let scores = vec![90, 72, 84, 61];

    let total = thread::scope(|s| {
        let left = s.spawn(|| scores[..2].iter().sum::<i32>());   // borrows, no copy
        let right = s.spawn(|| scores[2..].iter().sum::<i32>());
        left.join().unwrap() + right.join().unwrap()
    });

    println!("{total}");     // 307
    println!("{scores:?}");  // ✅ [90, 72, 84, 61] — still ours
}
```

The borrowing rules from Ch. 6 still apply: many threads may read, or one may write.
Two threads that both push to `scores` do not compile (E0499).

> **Key insight**: A *data race* is two threads using the same data at once, without a lock or an atomic,
> while at least one of them writes.
> "Many readers or one writer" rules that out, so the borrow checker prevents data races for free.

***

## Sharing Data That Changes

### A Lock That Owns Its Data

What if several threads really must change the same value? Then you need a lock, in both languages.

```python
# Python — the lock and the list are two separate things
import threading

seen = []
lock = threading.Lock()

def add(item: int) -> None:
    with lock:                # nothing complains if you forget this line
        if item not in seen:
            seen.append(item)

threads = [threading.Thread(target=add, args=(i % 2,)) for i in range(4)]
for t in threads:
    t.start()
for t in threads:
    t.join()
print(sorted(seen))           # [0, 1]
```

```rust
// Rust — the list is INSIDE the lock
use std::sync::Mutex;
use std::thread;

fn main() {
    let seen = Mutex::new(Vec::new());

    thread::scope(|s| {
        for i in 0..4 {
            let seen = &seen;               // a reference, so `move` below won't take the Mutex
            s.spawn(move || {               // `move` because `i` ends with each loop round
                let mut data = seen.lock().unwrap();  // the only way to the list
                if !data.contains(&(i % 2)) {
                    data.push(i % 2);
                }
            });                             // `data` goes out of scope: unlocked
        }
    });

    let mut data = seen.lock().unwrap();
    data.sort();
    println!("{data:?}");                   // [0, 1]
}
```

`lock()` returns a *guard*. It works like a `&mut` to the data, and it unlocks when it goes out of scope.
There is no "forgot the lock", because without `lock()` you cannot reach the list.

### `Arc` — Shared Ownership

Scoped threads can borrow the `Mutex`. Threads from `thread::spawn` cannot, and a value has only one owner. `Arc<T>` solves that:
it puts the value behind a counter of owners, like Python's reference count, and frees it when the last owner is gone.
`Arc::clone` adds an owner. It does not copy the data.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let shared = Arc::new(Mutex::new(Vec::new()));
    let mut handles = vec![];

    for i in 0..4 {
        let shared = Arc::clone(&shared);  // one more owner, same Mutex
        handles.push(thread::spawn(move || {
            shared.lock().unwrap().push(i);
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }

    println!("{:?}", shared.lock().unwrap());  // [0, 1, 2, 3] (order may vary)
}
```

Read `Arc<Mutex<T>>` from the outside in: many owners (`Arc`) of one lock (`Mutex`) around one value (`T`).

### Two Ways to Forget It

What happens without `Arc` and `Mutex`? With a `Vec`, the compiler stops you, because the list has moved:

```rust,compile_fail,E0382
use std::thread;

fn main() {
    let mut items = vec![];
    let handle = thread::spawn(move || items.push(1));  // items moves into the thread
    handle.join().unwrap();
    println!("{}", items.len());  // ❌ E0382: borrow of moved value: `items`
}
```

With a plain integer it compiles! Integers are `Copy`, so `move` gives each thread its own copy:

```rust
use std::thread;

fn main() {
    let mut counter = 0;
    let mut handles = vec![];
    for _ in 0..10 {
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                counter += 1;    // ⚠️ changes this thread's own copy
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("{counter}");       // 0 — the original never changed
}
```

There is no data race here, but there is a bug. The compiler only warns: "value captured by `counter` is never read",
and asks "did you mean to capture by reference instead?" Take that warning seriously.

### What a Lock Does Not Solve

Rust prevents data races, not every concurrency bug. Two threads that wait for each other's lock still hang forever (a *deadlock*),
and so can one thread that locks the same `Mutex` twice. Keep guards short-lived.

A crash is handled differently too. In Python, `with lock:` releases the lock when an exception passes through, and the next
thread carries on, maybe with half-updated data. If a Rust thread **panics** while holding the lock, the `Mutex` becomes *poisoned*, so that you find out:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let data = Arc::new(Mutex::new(vec![1, 2, 3]));
    let data2 = Arc::clone(&data);

    let _ = thread::spawn(move || {
        let mut guard = data2.lock().unwrap();
        guard.push(4);
        panic!("oops!");  // the lock is now poisoned
    }).join();

    if let Err(poisoned) = data.lock() {
        let guard = poisoned.into_inner();  // you can still get the data
        println!("Recovered: {guard:?}");   // Recovered: [1, 2, 3, 4]
    }
}
```

This is why everybody writes `.lock().unwrap()`: if another thread crashed halfway, stop here too.

***

## `Send` and `Sync` in Plain Words

How does the compiler know what is safe? Two traits, which it implements for your types automatically:

| Trait | Means | Not for |
|-------|-------|---------|
| `Send` | "You may give this to another thread" | `Rc<T>` |
| `Sync` | "Several threads may look at this at once" | `Rc<T>`, `Cell<T>`, `RefCell<T>` |

Almost everything is both, including `i32`, `String` and `Vec<i32>`. A struct is `Send` if all its fields are, and the same goes for `Sync`.
The exceptions are mostly the single-threaded tools of [Ch. 15](ch15-lifetimes-and-smart-pointers.md). `Rc` is a cheaper `Arc` whose counter is not safe to share:

```rust,compile_fail,E0277
use std::rc::Rc;
use std::thread;

fn main() {
    let name = Rc::new(String::from("Alice"));
    thread::spawn(move || println!("{name}"));  // ❌ E0277: `Rc<String>` cannot be sent between threads safely
}
```

**The fix**: use `Arc` instead of `Rc`, and `Mutex` instead of `RefCell`.

You will rarely write `Send` or `Sync` yourself, but you will meet them in error messages. Python has no equivalent:
whether an object is safe to share is in its documentation, if you are lucky.

***

## Channels: Send Data Instead of Sharing It

Often you need no lock at all. Let the threads *send* their results to one place. Python has `queue.Queue`,
and Rust has `mpsc::channel`, which gives you a sender and a receiver.

```python
# Python — the threads put, the main thread gets
import threading
from queue import Queue

queue = Queue()

def worker(n: int) -> None:
    queue.put(n * n)

for n in range(1, 4):
    threading.Thread(target=worker, args=(n,)).start()

total = 0
for _ in range(3):         # we count: the queue does not know when the workers are done
    total += queue.get()
print(total)               # 14
```

```rust
// Rust — the threads send, the main thread receives
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();  // tx = transmitter, rx = receiver

    for n in 1..=3 {
        let tx = tx.clone();         // one sender per thread
        thread::spawn(move || tx.send(n * n).unwrap());
    }
    drop(tx);                        // drop our own sender, or the loop never ends

    let mut total = 0;
    for value in rx {                // ends when all senders are gone
        total += value;
    }
    println!("{total}");             // 14
}
```

`mpsc` means "multiple producers, single consumer": many senders, but only **one** receiver.
Sending moves the value, so the sending thread cannot change it afterwards. In Python, both threads would still hold the same object.

***

## Rayon: Parallel Loops

For "do this to every item, on all cores", you do not need to manage threads. In Python you would use processes.
In Rust you add a crate, with `cargo add rayon`, and change one word.

```python
# Python — processes for CPU parallelism
from multiprocessing import Pool


def is_prime(n: int) -> bool:
    return n > 1 and all(n % d for d in range(2, int(n**0.5) + 1))

if __name__ == "__main__":           # needed: each worker imports this file
    with Pool() as pool:
        flags = pool.map(is_prime, range(10_000))
    print(sum(flags))                # 1229
```

```rust
// Rust — .iter() becomes .par_iter()
use rayon::prelude::*;

fn is_prime(n: u64) -> bool {
    n > 1 && (2..=n.isqrt()).all(|d| n % d != 0)
}

fn main() {
    let numbers: Vec<u64> = (0..10_000).collect();

    let one_core = numbers.iter().filter(|n| is_prime(**n)).count();
    let all_cores = numbers.par_iter().filter(|n| is_prime(**n)).count();

    println!("{one_core} {all_cores}");  // 1229 1229
}
```

Rayon divides the items over your cores, and `collect()` keeps them in the original order. The threads share memory,
so nothing is pickled. The compiler still checks the closure: one that changes a shared variable does not compile.

Parallel is not always faster. For small lists or tiny steps, dividing the work costs more than it saves, so measure with `--release`.

***

## Which Tool When?

| Python | Rust | Use it for |
|--------|------|------------|
| `threading.Thread` | `thread::spawn` | A thread that runs on its own |
| `with ThreadPoolExecutor()` | `thread::scope` | Splitting work, then carrying on |
| `multiprocessing.Pool` | `rayon` | The same work on many items |
| `queue.Queue()` | `mpsc::channel()` | Passing data between threads (one receiver) |
| `threading.Lock()` | `Mutex<T>` | One thread at a time |
| none | `RwLock<T>` | Many readers OR one writer |
| `threading.Condition()` | `Condvar` | Waiting until something changes |
| `threading.RLock()` | none in stable `std` | Locking twice in the same thread |
| `threading.local()` | `thread_local!` | One value per thread |
| none | `AtomicU64`, `AtomicBool`, ... | Counters and flags without a lock |

An atomic counter looks like `counter.fetch_add(1, Ordering::Relaxed)`. The `Ordering` says what other threads may assume about
the memory *around* it: `Relaxed` is fine for a plain counter, and `SeqCst` is the strictest, so choose that when in doubt.

Threads are for *computing* at the same time. For *waiting* on many things at once, such as network requests, both languages have
`async`/`await`, and CPU-heavy work blocks the event loop in both. That is the subject of [Ch. 18](ch18-async.md).

---

## 💼 Case Study: Parallel Image Processing Pipeline

A data science team processes thousands of satellite images every night (an illustrative example).
Their Python pipeline uses `multiprocessing.Pool`:

```python
# Python — multiprocessing for CPU-bound image work
from multiprocessing import Pool

from pipeline import classify, detect_edges, load_image  # the team's own code


def process_image(path: str) -> dict:
    edges = detect_edges(load_image(path))
    return {"path": path, "label": classify(edges), "edge_count": len(edges)}

if __name__ == "__main__":
    paths = ["sea.tif", "broken.tif", "city.tif"]
    with Pool() as pool:
        results = pool.map(process_image, paths)  # one bad image: map raises, no results
    print(f"Processed {len(results)} images")
```

**Pain points**: every worker is a full Python process with its own memory, arguments and results are pickled on the way in and out,
and one broken image costs you the whole `map`, unless you catch the error in the worker.

```rust
// Rust — rayon: threads that share memory, and errors as values
use rayon::prelude::*;

# fn load_image(path: &str) -> Result<Vec<u8>, String> {
#     if path == "broken.tif" { Err(format!("{path}: not an image")) } else { Ok(path.bytes().collect()) }
# }
# fn detect_edges(image: &[u8]) -> Vec<u8> { image.to_vec() }
# fn classify(edges: &[u8]) -> String { if edges.len() > 7 { "city".into() } else { "sea".into() } }
struct ImageResult {
    path: String,
    label: String,
    edge_count: usize,
}

fn process_image(path: &str) -> Result<ImageResult, String> {
    let image = load_image(path)?;     // load_image, detect_edges and classify
    let edges = detect_edges(&image);  // are the team's own functions
    Ok(ImageResult {
        path: path.to_string(),
        label: classify(&edges),
        edge_count: edges.len(),
    })
}

fn main() {
    let paths = ["sea.tif", "broken.tif", "city.tif"];

    let results: Vec<_> = paths.par_iter().map(|path| process_image(path)).collect();

    for result in results {
        match result {
            Ok(image) => println!("{}: {} ({} edges)", image.path, image.label, image.edge_count),
            Err(e) => eprintln!("skipped {e}"),  // reported, and the rest carries on
        }
    }
}
```

> **Key lesson**: For CPU-bound parallel work, threads and Rayon replace `multiprocessing`: shared memory, no pickling,
> a `Result` for every image, and a compiler that checks what the threads share.

> 📌 **See also**: [Ch. 14 — Closures and Iterators](ch14-closures-and-iterators.md) for `move` and the iterator methods that Rayon copies.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Thread-Safe Counter</strong> (click to expand)</summary>

**Challenge**: In Python, you might use `threading.Lock` to protect a shared counter. Translate this to Rust: spawn 10 threads, each incrementing a shared counter 1000 times. Print the final value (should be 10000). Use `Arc<Mutex<u64>>`.

<details>
<summary>🔑 Solution</summary>

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                let mut num = counter.lock().unwrap();
                *num += 1;
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final count: {}", *counter.lock().unwrap());  // 10000
}
```

**Key takeaway**: `Arc<Mutex<T>>` is Rust's equivalent of Python's `lock = threading.Lock()` + shared variable, but in Rust the threads *cannot* change
the shared value without it. Watch out for the one trap: a plain integer is copied into each thread, and you print 0.

**Bonus**: With `thread::scope` you can drop the `Arc`. And if each thread counts for itself and returns its number through `join()`, you can drop the `Mutex` too.

</details>
</details>

***
