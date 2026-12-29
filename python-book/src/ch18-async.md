## Async/Await: Waiting for Many Things at Once

> **What you'll learn:** How Rust futures differ from Python coroutines, why you need a runtime such as tokio,
> `join!` vs `gather`, `tokio::spawn` vs `create_task`, `JoinSet` vs `TaskGroup`, timeouts and cancelling,
> how not to block the runtime, and when plain threads are the better choice.
>
> **Difficulty:** 🔴 Advanced

[Ch. 17](ch17-concurrency.md) was about *computing* at the same time. This chapter is about *waiting* at the same time.
A program that calls 100 web services spends nearly all its time waiting, and it does not need 100 threads for that.

The good news: you know the words already. `async` and `await` mean the same in both languages. Three things differ:

- **Rust ships no runtime.** Python has `asyncio` in the standard library. In Rust you add a crate, usually [tokio](https://tokio.rs).
- **`await` comes last.** You write `fetch(url).await`, so it chains well with `?`: `fetch(url).await?`.
- **Tasks can run on several threads.** `asyncio` runs one event loop on one thread. Tokio by default uses one worker thread per CPU core.

> 📌 **Prerequisite**: `move` closures ([Ch. 14](ch14-closures-and-iterators.md)) and threads ([Ch. 17](ch17-concurrency.md)). Both come back here.

***

## Your First Async Program

Add tokio to your project with `cargo add tokio -F full`. (`full` switches on nearly all its parts, which is fine while you learn.)

In the examples, a short sleep plays the part of a slow network, so you can run them offline.

```python
# Python — asyncio.run starts the event loop
import asyncio


async def fetch(name: str) -> str:
    await asyncio.sleep(0.1)  # pretend this is the network
    return f"{name}: ok"


async def main() -> None:
    print(await fetch("users"))  # users: ok


asyncio.run(main())
```

```rust
// Rust — #[tokio::main] starts the runtime
use std::time::Duration;
use tokio::time::sleep;

async fn fetch(name: &str) -> String {
    sleep(Duration::from_millis(100)).await;  // pretend this is the network
    format!("{name}: ok")
}

#[tokio::main]
async fn main() {
    println!("{}", fetch("users").await);     // users: ok
}
```

Rust's `main` cannot be async by itself, because somebody has to run it. `#[tokio::main]` writes a normal `main` for you
that starts the runtime and hands it your code. It is `asyncio.run(main())` in one line.

### Futures Do Nothing Until Awaited

Calling an `async fn` does not run it. You get a *future*: a value that describes the work. Python's coroutines behave the same way.

```python
# Python — calling gives a coroutine, awaiting runs it
import asyncio


async def greet() -> None:
    print("hello")


async def main() -> None:
    greeting = greet()  # prints nothing
    print("before")
    await greeting  # now it runs


asyncio.run(main())  # before, hello
```

```rust
// Rust — calling gives a future, awaiting runs it
async fn greet() {
    println!("hello");
}

#[tokio::main]
async fn main() {
    let greeting = greet();   // prints nothing
    println!("before");
    greeting.await;           // now it runs
}                             // before, hello
```

What if you forget the `await`? Python warns you while the program runs ("coroutine 'greet' was never awaited").
Rust warns you when you compile. And if you wanted the result, the types do not match, so it does not compile at all:

```rust,compile_fail,E0308
async fn score() -> u32 {
    90
}

#[tokio::main]
async fn main() {
    let points: u32 = score();  // ❌ E0308: expected `u32`, found future
    println!("{points}");
}
```

The compiler even gives you the fix: "consider `await`ing on the `Future`".

> **Key insight**: `.await` means "pause *me* until this is ready, and let others run meanwhile".
> It does not start anything in the background. Two awaits in a row are still one after the other.

***

## `join!` — Wait for Several Things Together

To overlap the waiting, hand all the futures over at once. Python has `gather`, and tokio has `join!`:

```python
# Python — gather
import asyncio
import time


async def fetch(name: str) -> str:
    await asyncio.sleep(0.2)
    return f"{name}: ok"


async def main() -> None:
    start = time.perf_counter()
    users, orders = await asyncio.gather(fetch("users"), fetch("orders"))
    print(users, orders)  # users: ok orders: ok
    print(f"{time.perf_counter() - start:.1f}s")  # 0.2s, not 0.4s


asyncio.run(main())
```

```rust
// Rust — join!
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn fetch(name: &str) -> String {
    sleep(Duration::from_millis(200)).await;
    format!("{name}: ok")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (users, orders) = tokio::join!(fetch("users"), fetch("orders"));
    println!("{users} {orders}");                       // users: ok orders: ok
    println!("{:.1}s", start.elapsed().as_secs_f64());  // 0.2s, not 0.4s
}
```

`join!` gives you a tuple, so the results may have different types. If your futures return a `Result`, use `tokio::try_join!`:
it stops at the first `Err`, and you can put a `?` behind it.

`join!` stays inside *one* task: the futures take turns, and may borrow your local variables. That is perfect for waiting. It does not use more CPU cores.

***

## `tokio::spawn` — Start a Task in the Background

`tokio::spawn` is the twin of `create_task`. You do not have to `await` it to get it going, and you can collect its result later.
One difference: an asyncio task first runs when your code reaches its next `await`. A tokio task may start at once, on another thread:

```python
# Python — create_task
import asyncio


async def report(name: str) -> int:
    await asyncio.sleep(0.1)
    return len(name)


async def main() -> None:
    task = asyncio.create_task(report("Alice"))
    print("working on something else")
    print(await task)  # 5


asyncio.run(main())
```

```rust
// Rust — tokio::spawn
use std::time::Duration;
use tokio::time::sleep;

async fn report(name: String) -> usize {
    sleep(Duration::from_millis(100)).await;
    name.len()
}

#[tokio::main]
async fn main() {
    let task = tokio::spawn(report("Alice".to_string()));
    println!("working on something else");
    println!("{}", task.await.unwrap());  // 5 (Err if the task panicked)
}
```

It looks like `thread::spawn`, and it has the same two rules, for the same reasons:

- **The task must own its data**, because it may outlive the function that started it. That is why `report` takes a `String`.
- **Its data must be `Send`**, because tokio may move a task to another thread while it waits. So use `Arc`, not `Rc`.

Break the first rule and you get an old friend from Ch. 17:

```rust,compile_fail,E0373
#[tokio::main]
async fn main() {
    let name = String::from("Alice");
    let task = tokio::spawn(async { println!("{name}") });  // ❌ E0373: async block may outlive the current function
    task.await.unwrap();
}
```

`async { ... }` is an *async block*: a future without a function. The fix is the same as for threads: write `async move { ... }`.

***

## `JoinSet` — A Group of Tasks

`join!` needs to know the number of futures when you write the code. For a list of any length, Python has `TaskGroup`, and tokio has `JoinSet`:

```python
# Python — TaskGroup (3.11+)
import asyncio


async def fetch(name: str, seconds: float) -> str:
    await asyncio.sleep(seconds)
    return f"{name}: ok"


async def main() -> None:
    jobs = [("slow", 0.2), ("fast", 0.1)]
    async with asyncio.TaskGroup() as group:  # waits for all tasks at the end
        tasks = [group.create_task(fetch(name, s)) for name, s in jobs]

    for task in tasks:
        print(task.result())  # slow, then fast: our own order


asyncio.run(main())
```

```rust
// Rust — JoinSet
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::sleep;

async fn fetch(name: &str, millis: u64) -> String {
    sleep(Duration::from_millis(millis)).await;
    format!("{name}: ok")
}

#[tokio::main]
async fn main() {
    let mut set = JoinSet::new();
    for (name, millis) in [("slow", 200), ("fast", 100)] {
        set.spawn(fetch(name, millis));  // &str is fine here: literals are 'static (Ch. 15)
    }

    while let Some(result) = set.join_next().await {
        println!("{}", result.unwrap());  // fast, then slow: whoever finishes first
    }
}
```

Two differences to remember:

- **Order.** `join_next` gives you results as they finish. If you need to know which is which, return the name together with the result.
- **Errors.** When a task in a `TaskGroup` fails, Python cancels the others. A `JoinSet` hands you the error, and you decide.
  If you leave the function, with `?` for example, the set is dropped, and that cancels every task still in it.

***

## Timeouts and Cancelling

Never wait forever for a network. In Python a timeout raises an exception. In Rust it is, of course, a `Result`:

```python
# Python — asyncio.timeout (3.11+)
import asyncio


async def slow() -> str:
    await asyncio.sleep(5)
    return "done"


async def main() -> None:
    try:
        async with asyncio.timeout(0.1):
            print(await slow())
    except TimeoutError:
        print("too slow")  # too slow


asyncio.run(main())
```

```rust
// Rust — tokio::time::timeout
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn slow() -> String {
    sleep(Duration::from_secs(5)).await;
    "done".to_string()
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_millis(100), slow()).await {
        Ok(answer) => println!("{answer}"),
        Err(_) => println!("too slow"),  // too slow
    }
}
```

After a timeout the future is *dropped*, and a dropped future simply stops at the `.await` where it was. No exception runs through it,
as `CancelledError` does in Python. Its variables are cleaned up as usual, so files close and locks open.

A **spawned** task is different. Dropping its handle does not stop it: you only lose the way to its result. To stop it, say so:

```rust
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let task = tokio::spawn(async {
        sleep(Duration::from_secs(5)).await;
        println!("never printed");
    });

    task.abort();                          // like task.cancel()
    let error = task.await.unwrap_err();
    println!("{}", error.is_cancelled());  // true
}
```

When `main` returns, the runtime shuts down and stops the tasks that are still waiting. So await the ones you care about.

***

## Never Block the Runtime

A task can only make room for others at an `.await`. Code that computes for a long time, or that sleeps with `std::thread::sleep`,
keeps its worker thread busy, and other tasks wait. It is the same mistake as `time.sleep` in `asyncio`.
Tokio has a separate group of threads for such work. (Work that has started there cannot be cancelled: a `timeout` only stops *waiting* for it.)

```python
# Python — to_thread moves blocking work out of the event loop
import asyncio
import time


def old_library_call() -> int:
    time.sleep(0.2)  # blocks its thread
    return 42


async def main() -> None:
    answer, _ = await asyncio.gather(
        asyncio.to_thread(old_library_call),
        asyncio.sleep(0.2),  # runs at the same time
    )
    print(answer)  # 42


asyncio.run(main())
```

```rust
// Rust — spawn_blocking moves blocking work off the async workers
use std::time::Duration;

fn old_library_call() -> u32 {
    std::thread::sleep(Duration::from_millis(200));  // blocks its thread
    42
}

#[tokio::main]
async fn main() {
    let (answer, _) = tokio::join!(
        tokio::task::spawn_blocking(old_library_call),
        tokio::time::sleep(Duration::from_millis(200)),  // runs at the same time
    );
    println!("{}", answer.unwrap());                     // 42
}
```

| Inside async code, avoid | Use instead |
|--------------------------|-------------|
| `std::thread::sleep` | `tokio::time::sleep(...).await` |
| `std::fs::read_to_string` on big or slow files | `tokio::fs::read_to_string(...).await` |
| `reqwest::blocking` | `reqwest::get(...).await` |
| A blocking library | `tokio::task::spawn_blocking` |
| Heavy computing | Rayon (Ch. 17), or `spawn_blocking` for a single job |
| A `std::sync::Mutex` guard kept across an `.await` | Unlock first, or use `tokio::sync::Mutex` |

> **Key insight**: The compiler checks that your tasks share data safely. It does *not* check that they never block.
> If an async program is strangely slow, look for blocking calls first.

***

## A Real Request

Here is everything together, with real web pages. You need `cargo add reqwest` as well.

```python
# Python — aiohttp and TaskGroup
import asyncio

import aiohttp


async def page_size(session: aiohttp.ClientSession, url: str) -> int:
    async with session.get(url) as response:
        return len(await response.text())


async def main() -> None:
    urls = ["https://example.com", "https://www.rust-lang.org"]
    async with aiohttp.ClientSession() as session, asyncio.TaskGroup() as group:
        tasks = {url: group.create_task(page_size(session, url)) for url in urls}

    for url, task in tasks.items():
        print(f"{url}: {task.result()} characters")


asyncio.run(main())
```

```rust,no_run
// Rust — reqwest and JoinSet
use tokio::task::JoinSet;

async fn page_size(client: reqwest::Client, url: &str) -> Result<usize, reqwest::Error> {
    let body = client.get(url).send().await?.text().await?;
    Ok(body.chars().count())
}

#[tokio::main]
async fn main() {
    let client = reqwest::Client::new();
    let mut set = JoinSet::new();
    for url in ["https://example.com", "https://www.rust-lang.org"] {
        let client = client.clone();  // cheap: the clones share their connections
        set.spawn(async move { (url, page_size(client, url).await) });
    }

    while let Some(joined) = set.join_next().await {
        match joined {
            Ok((url, Ok(size))) => println!("{url}: {size} characters"),
            Ok((url, Err(e))) => eprintln!("{url}: {e}"),  // no connection, for example (a 404 page is still Ok)
            Err(e) => eprintln!("task failed: {e}"),       // the task panicked
        }
    }
}
```

In the Rust version, one failed page does not stop the others: each task brings back its own `Result`.
In the Python version, an exception in one task cancels the rest of the group.

***

## Threads or Async?

| Your program... | Use |
|-----------------|-----|
| computes a lot | Threads or Rayon (Ch. 17) |
| waits for a few things | Threads. They are simpler, and need no runtime |
| waits for hundreds of things, such as connections | Async |
| uses a library that is async, such as `axum` or `sqlx` | Async |
| is a small script or command-line tool | Neither, until you need it |

| Python | Rust | Use it for |
|--------|------|------------|
| `asyncio.run(main())` | `#[tokio::main]` | Starting the runtime |
| `asyncio.gather(a, b)` | `tokio::join!(a, b)` | A fixed number of futures |
| `asyncio.create_task(f())` | `tokio::spawn(f())` | A task in the background |
| `asyncio.TaskGroup()` | `JoinSet` | Any number of tasks |
| `asyncio.timeout(1)` | `tokio::time::timeout(...)` | Giving up after a while |
| `task.cancel()` | `handle.abort()` | Stopping a task |
| `asyncio.to_thread(f)` | `spawn_blocking(f)` | Blocking code |
| `asyncio.Queue()` | `tokio::sync::mpsc` | Passing data between tasks (one receiver) |

As in Python, async spreads: only async code can `.await`, so the callers of an `async fn` tend to become async too.
Keep your calculations in normal functions, and use async at the edges, where the waiting happens.

> 📌 **See also**: The companion [Async Rust Training](https://microsoft.github.io/RustTraining/async-book/) goes deeper into async patterns.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: The Cheapest Shop</strong> (click to expand)</summary>

**Challenge**: Ask three shops for a price, all at the same time. Give each shop at most 200 ms, and skip the ones that are too slow.
Print every answer, then the cheapest shop. The whole program should take about 0.2 seconds.

Use this function, and these shops (name, delay, price): `("Corner", 50, 12)`, `("Mega", 100, 9)`, `("Sleepy", 5000, 1)`.

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn ask_price(delay_ms: u64, price: u32) -> u32 {
    sleep(Duration::from_millis(delay_ms)).await;
    price
}
# #[tokio::main]
# async fn main() { assert_eq!(ask_price(1, 12).await, 12); }
```

**Hint**: Spawn one task per shop in a `JoinSet`, and put the `timeout` inside the task.

<details>
<summary>🔑 Solution</summary>

```rust
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

async fn ask_price(delay_ms: u64, price: u32) -> u32 {
    sleep(Duration::from_millis(delay_ms)).await;
    price
}

#[tokio::main]
async fn main() {
    let shops = [("Corner", 50, 12), ("Mega", 100, 9), ("Sleepy", 5000, 1)];

    let mut set = JoinSet::new();
    for (name, delay_ms, price) in shops {
        set.spawn(async move {
            let answer = timeout(Duration::from_millis(200), ask_price(delay_ms, price)).await;
            (name, answer)  // the name travels with the answer
        });
    }

    let mut prices = Vec::new();
    while let Some(joined) = set.join_next().await {
        match joined.unwrap() {
            (name, Ok(price)) => {
                println!("{name}: {price}");
                prices.push((name, price));
            }
            (name, Err(_)) => println!("{name}: too slow"),
        }
    }

    if let Some((name, price)) = prices.iter().min_by_key(|(_, price)| *price) {
        println!("Cheapest: {name} at {price}");
    }
}
// Corner: 12
// Mega: 9
// Sleepy: too slow
// Cheapest: Mega at 9
```

**Key takeaway**: The timeouts overlap too, because each one lives in its own task. If you `await` the shops one by one in a loop, the
times add up: 50 + 100 + 200 ms.

**Bonus**: What changes if `ask_price` itself returns a `Result`? (You get a `Result` inside a `Result`: the outer one for the timeout,
the inner one for the shop.)

</details>
</details>

***
