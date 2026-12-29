# Concurrency

## Mini-lesson

A **thread** is a separate line of work inside your program. Several threads can make progress
at the same time. The catch: if two of them change the same data at once, you get a "data race".
Rust refuses to compile code with a data race. (It cannot catch every mistake: two threads can
still wait for each other forever, or do things in an order you did not expect.)

**Scoped threads** may borrow local data, because the scope waits for them before it ends.

```rust
let numbers = vec![1, 2, 3];
thread::scope(|s| {
    s.spawn(|| println!("{numbers:?}"));
    s.spawn(|| println!("{}", numbers.len()));
}); // both threads are finished here
```

**`thread::spawn`** starts a thread with no time limit, so it must own its data: write `move`.
`join` waits for it and returns its result (`unwrap` panics if the thread panicked).

```rust
let handle = thread::spawn(move || numbers.len()); // `numbers` now belongs to the thread
let length = handle.join().unwrap();
```

**`Arc<Mutex<T>>`** is for data that several spawned threads change. `Arc` is a shared owner
(it counts how many owners exist). `Mutex` is a lock around the value.

```rust
let total = Arc::new(Mutex::new(0));
let for_thread = Arc::clone(&total);              // one more owner, same value
thread::spawn(move || *for_thread.lock().unwrap() += 5).join().unwrap();
println!("{}", *total.lock().unwrap());           // 5
```

You cannot reach the value without calling `lock`, and it unlocks by itself when the value
returned by `lock` goes out of scope. `lock` gives an error if a thread panicked while holding it.

**Channels** pass messages from one thread to another, like `queue.Queue`, with one receiver.

```rust
let (tx, rx) = mpsc::channel();
thread::spawn(move || tx.send("hello").unwrap());
for message in rx {                               // ends when every sender is dropped
    println!("{message}");
}
```

**rayon** does the thread work for you: change `iter()` to `par_iter()`. Use it for heavy
calculations; on tiny lists like the ones here it is only practice, not a speed-up.

## Exercises

Run one with `cargo test --offline -p concurrency --test ex01` (then `ex02`, and so on).
The tests check the results, not how you got them, so check yourself that you used the tool.

| # | Topic | Level |
|---|-------|-------|
| 01 | `thread::scope` | gentle |
| 02 | `spawn`, `join`, `move` | easy |
| 03 | `Arc<Mutex<T>>` | medium |
| 04 | Channels | medium |
| 05 | rayon `par_iter` | gentle |

## Hints

<details><summary>01: hint 1</summary>

Write <code>thread::scope(|s| { ... })</code>. Its last line is the result.

</details>

<details><summary>01: hint 2</summary>

Inside, <code>let a = s.spawn(|| ...);</code> starts a thread. Start both before joining.

</details>

<details><summary>01: hint 3</summary>

End with <code>(a.join().unwrap(), b.join().unwrap())</code>. Sum with <code>.iter().sum::&lt;u32&gt;()</code>.

</details>

<details><summary>02: hint 1</summary>

<code>thread::spawn(move || ...)</code> already returns the handle.

</details>

<details><summary>02: hint 2</summary>

Make a <code>Vec</code> of handles first, then loop over it and join each one.

</details>

<details><summary>02: hint 3</summary>

Loop with <code>for word in words</code>, so each thread can own its <code>String</code>.

</details>

<details><summary>03: hint 1</summary>

Clone the <code>Arc</code> inside the loop, before <code>thread::spawn</code>.

</details>

<details><summary>03: hint 2</summary>

<code>let mut left = stock.lock().unwrap();</code> then test and change <code>*left</code>. Return a <code>bool</code>.

</details>

<details><summary>03: hint 3</summary>

After joining: <code>let mut result = guests.lock().unwrap().clone();</code> and <code>result.sort();</code>

</details>

<details><summary>04: hint 1</summary>

<code>tx.send(value).unwrap();</code> sends. <code>rx.iter().collect()</code> receives everything.

</details>

<details><summary>04: hint 2</summary>

Create the channel with <code>mpsc::channel()</code> and give each thread a <code>tx.clone()</code>.

</details>

<details><summary>04: hint 3</summary>

Call <code>drop(tx);</code> after the loop, or the receiver waits forever.

</details>

<details><summary>05: hint 1</summary>

Add <code>use rayon::prelude::*;</code> at the top of the file.

</details>

<details><summary>05: hint 2</summary>

Write it with <code>iter()</code> first if you like, then change it to <code>par_iter()</code>.

</details>

<details><summary>05: hint 3</summary>

Useful endings: <code>.collect()</code>, <code>.filter(...).count()</code>, <code>.map(...).sum()</code>.

</details>
