# Exercise review, as a Python developer new to Rust

I solved 23 of the 79 exercises, in 11 of the 16 topics, starting from the starter, lesson and hints. I made typical Python mistakes on purpose first.
I read every lesson, starter and test. Everything ran in a copy; the original folder is unchanged.

## The direct answer

**Are solutions easy to find?** Partly. Every exercise has its own answer file, with short comments. But:
- The main guide says `solutions/ex01.rs`. The real place is `topics/<topic>/solutions/ex01.rs`.
- How to run an answer (`--features solutions`) was missing from the main guide. Someone added it while I was reviewing.
- Nothing explains how to compare your code with the answer.

**Are they granular?** By file, yes: one exercise, one test file, one answer file. By task, no: there are 240 functions to write in 79 files.

| Functions in one file | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|
| Number of files | 2 | 24 | 30 | 18 | 3 | 1 | 1 |

I would keep this. The functions in a file belong together, and most are one to eight lines long.

**Can one function be checked while the others are still `todo!()`?** Yes. The main guide now shows how (also added during my review):

    cargo test --offline -p basics --test ex03 formats_a_clock

- You need the name of the test, not of the function. The function name works for only 90 of the 240.
- A name that matches nothing prints a green `ok. 0 passed`, which looks like success.
- About 200 of the 240 functions have a test that uses no other unfinished function. The rest are mostly in `modules` 03-04 and `python-patterns` 02-04.

**Are they easy to run?** They run offline: I blocked the network and built from nothing. The commands are long (up to 58 characters).
The biggest problem: **a compile error in one exercise blocks all five in that topic.** With a mistake in `basics` ex03, ex01 no longer runs, and you see errors from a file you are not working on.

## Real errors

| Where | Problem |
|---|---|
| `topics/conversions/README.md:95` | In a formatted preview the hint shows `line.parse::()?`. The `<Order>` part disappears, because it is read as a web page tag. |
| 10 topic guides | 134 hints show raw backticks in a formatted preview, for the same reason. |
| `topics/basics/README.md:67-96`, `topics/types-and-strings/README.md:66-100` | All three hints open with one click, so you see the near-answer at once. The main guide says to open them one at a time. |
| `topics/idioms/README.md:34` | Says you will see "unused variable" on unfinished exercises. That warning is now switched off, so nothing is shown. |
| `topics/basics/README.md:9` | "Warnings go away as you do." There are no warnings any more. |
| `README.md:21` and `:25` | Incomplete paths to the exercises and answers (see above). |
| `topics/collections/README.md:92` | Following the hint with a plain `HashMap::new()` does not compile ("type annotations needed"). The hint must give the type. |
| `topics/capstone/README.md:6` and `:49` | Says the stages can be done in any order. But `src/ex05.rs` contains the answers to stage 01 (lines 83-100) and part of stage 04 (line 39). It only warns about stage 02. |

I found no wrong tests. All 79 answers pass, and all 79 starters compile and fail as intended.

## How helpful the messages are

**Very good, no change needed:** a missing `mut`, a stray `;`, `and`/`or`, `append` instead of `push`, using a moved value, forgetting `move`, a missing `Box::new`, `if minutes < 0` on a `u32`. The compiler usually shows the exact fix.
The test messages are good too, such as "do not start from 0 degrees".

**Confusing:**
- `eggs // 6` compiles, because `//` starts a comment. The test then says 20 instead of 3.
- `n ^ 2` compiles too, and gives 7 for 5.
- `f"..."` makes the compiler suggest a space after the `f`, which does not help.
- For `"Ticket #{number}"` the compiler suggests `.to_string()`. That compiles, but prints the braces.
- `let hour = h.parse()...?` without a type gives five errors about a type called `!`. This was the worst message I met (`error-handling` ex03).
- `left` and `right` in a failed test are never explained. Left is yours, right is expected.
- Forgetting `drop(tx)` in `concurrency` ex04 waits forever. The exercise does warn about this.

## The learning path

- **Difficulty** rises smoothly up to `conversions`. `ownership` is well placed and uses the real error messages.
- **The one real jump is capstone 05**: one function with seven commands, and most tests need two or more of them. You cannot check `add` alone.
- **Not taught before it is needed:** `max_by_key` and `sort_by(...).then(...)` in capstone 03; `filter_map` and `flat_map` in idioms 02. They appear only in the hints.
- **Repetition:** the ticket price exercise is in both `basics` 04 and `control-flow` 01. That is fine as practice.
- **Hints:** the first two are well judged. The third is often the full answer, which is fine for a last hint.
- **Opening an answer by accident** is easy: quick open (Cmd+P) for "ex01" lists 16 answers among 48 files. In the folder tree they are clearly separate.
- **Progress** is not visible anywhere.

## Before the flight, in this order

All of this is built and tested, as two patches in `/private/tmp/claude-501/s/454495988659/scratchpad/`.
They touch no `src/exNN.rs`, test or answer file, so work already started is safe. That folder is temporary, so apply them today, from the repository root:

    git apply /private/tmp/claude-501/s/454495988659/scratchpad/exercise-changes.patch
    git apply /private/tmp/claude-501/s/454495988659/scratchpad/exercise-readme.patch

The second one holds only item 3. The main guide was being edited while I worked, so if that patch no longer fits, copy the "How it works" section by hand from `changed/README.md` in that folder.

1. **Add a small script, `exercises/ex`.** It uses only bash and cargo, and never writes to exercise files.
   - `./ex basics 3` checks one exercise. `./ex basics 3 clock` runs only the tests that use `clock`.
   - `./ex basics` and `./ex` show progress. All topics take about 25-45 seconds the first time, then about 5.
   - `./ex answer basics 3` shows your code next to the answer.
   - A test that waits forever is stopped after 30 seconds.
   - Seven functions (`fmt`, `from_str`) cannot be picked by name, because the tests use them indirectly. The script says so.
2. **Let each exercise be checked on its own.** Each topic's `Cargo.toml` gets one switch per exercise (`mine-ex01 = []` and so on), and `src/lib.rs` uses it. The script then combines your file with the answers for the other four, so their errors no longer block you. The old commands still work.
3. **Rewrite "How it works" in `exercises/README.md`:** full paths, the commands above, what `left` and `right` mean, how to park a function, and a four-line table of Python habits that give confusing errors.
4. **Repair the hints in all 16 topic guides.** Every hint gets its own fold and displays correctly. The wording is the same.
5. **Correct five sentences:** `basics`, `idioms`, `collections` and `capstone` as listed above, plus a note about the `!` error in `error-handling`.
6. **Add `exercises/.vscode/settings.json`,** which hides the answers from search and Cmd+P.

How I tested it:
- With both patches applied to a fresh copy, `check.sh` passes for all 16 topics.
- `./ex` reports 0 done on untouched starters, and 79 of 79 when the answers are copied in.
- It gave the right result with a broken neighbour file, an endless test, Ctrl+C and no network.
- I could not try item 6 in the editor itself.

Without the patch, these three facts help most: put `todo!()` back in any function that does not compile, `left` is yours, and answers are in `topics/<topic>/solutions/`.

## Later

1. Split the capstone 05 tests so each command can be checked alone, or split the function into two stages.
2. Teach `max_by_key`, `sort_by` and `filter_map` in the `closures-and-iterators` lesson, with one small exercise.
3. In `idioms`, put the clumsy code in real files. Today you must remove `//! ` from every line before Clippy can check it.
4. Name tests after the function they check (`clock_pads_with_zeros`), so the plain cargo command also works by function name.
5. Give each topic one "find the bug" exercise. The two in `ownership` were the most instructive ones I did.
