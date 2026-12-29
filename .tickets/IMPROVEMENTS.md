# Making the book more interactive: independent review (2026-12-29)

Measured on the original 17 chapters (old numbers, before the rewrite). "Tested" means I ran it. "Read" means it comes from a source.

## What works today

| Fact | How I know |
|---|---|
| All 142 Rust blocks get a Run button. The 79 Python blocks get none. | Tested |
| **The Run button uses Rust 2015.** `book.toml` sets no edition, and mdBook then sends 2015. `async fn`, `use rayon::...` and let chains fail. | Tested on the live playground |
| About 90 of 142 Run buttons compile. The other 50 or so show an error the reader did not cause. | Tested: local compiler for all, plus the playground for 10 blocks that use crates |
| Of the 88 that compile without crates, only 38 print anything. The rest say "No output". | Tested |
| `editable = true` is set, but no block is tagged `editable`, so nothing can be edited. The editor (370 KB) loads for nothing. | Tested |
| Without internet every Run button disappears, with no message. | Tested |
| The playground has Rust 1.101, edition 2024 and 533 crates: tokio, serde, reqwest, rayon, clap, thiserror, anyhow, chrono, csv. Not pyo3, mockall or dirs. Its programs have no internet access. | Tested |
| Offline exercises: one per file, one solution per file, one test command each. Good already, but no chapter links to them. | Read |

Why Rust blocks fail alone: a name defined in an earlier block (most common), a crate the playground lacks,
six blocks tagged `rust` that are plain text (old ch03, ch04, ch07 twice, ch15, ch16), and real mistakes.
Python: 51 of 79 run alone on 3.15, and only 15 of those print something. One (ch01) never ends, so a time limit is needed.

## Ranked ideas

| # | Idea | Value | Effort | Works offline? | Risk |
|---|---|---|---|---|---|
| 1 | Saved real output behind Run, and "Try the ❌ line" shows the real compiler error | Very high | Medium | Yes, fully, even from a double-clicked file | Outputs go stale unless CI re-records them |
| 2 | "Predict first" questions, 2-3 per chapter | Very high | Medium (writing) | Yes, plain `<details>` | Weak questions; ask why, not only whether |
| 3 | Fix the Run button: edition 2024, and every block complete | High | One line, plus rewrite care | No: playground only. Fallback: idea 1 or the local server | Low |
| 4 | Edit and run, Rust and Python | High | Medium | With the local server, yes. On the website, Rust needs internet | A local server runs code: see the safety notes |
| 5 | Python / Rust / Both switch | Medium-high | Low | Yes | Hiding one side by default would hurt comparison |
| 6 | Link each chapter to its offline exercises | High | Very low | Yes | Links break when chapters move; check them in CI |
| 7 | `rustdo` grows by one small step per chapter | High | High | Yes, with cargo | Every chapter then depends on the one before |
| 8 | Three "remember this?" questions from earlier chapters at each chapter start | Medium-high | Low | Yes | Repetitive if longer than three |
| 9 | "Open in Playground" link (also gives Clippy and Miri) | Medium | Very low | No. Fallback: copy button | None |
| 10 | "I finished this chapter" tick, kept in the browser | Low-medium | Low | Yes, per browser and address | Lost when browser data is cleared |

## Top 5 in detail

### 1. Saved output, and real errors
- A build step runs every block and stores what it really printed. Run shows it at once, labelled "saved output, rustc 1.101".
- The book already marks failing lines as `// println!("{s1}");  // ❌ Error: value used after move`. The step switches such a
  line on and saves the real error, and the reader gets a button for it. **No Markdown changes.** Reading errors is the skill Python developers miss most.
- It is also a fact checker. It found 17 such lines. 14 fail for the stated reason. Three do not:
  - old ch08 `user.age` "field is private" **compiles**, because the snippet has no separate module;
  - old ch10 `total_area(&[&Dog {}])` fails because `Dog` is not defined, not because of the trait;
  - old ch16 `items.push` inside the loop fails because `item` is not defined.
- For the real thing, make it an `xtask` command in Rust, commit the result, and let CI fail when it differs.
  Leave out or label blocks whose output changes per run (timings, thread order, HashMap order).

### 2. Predict first
- Format: a `> **🔮 Predict first**: ...` quote, a short block, then `<details>` with the answer. It reads well on GitHub.
- Evidence (read): quizzes in the official Rust book had 62,526 readers. Ownership was a common point to give up, and the best
  questions asked **why** code fails. Fixing the text around hard questions raised scores by about 20% on average (arXiv 2401.01257).
- Best places: ownership, `String` length, integer overflow, closures in a loop (Python prints `[2, 2, 2]`), match exhaustiveness.

### 3. Fix the Run button
- Add `[rust]` and `edition = "2024"` to `book.toml`. Tested: blocks then carry `edition2024`.
- Tag plain text as `text`. Tag intended failures `rust,compile_fail`, and blocks that cannot run alone `rust,no_run` (hides the button) or `ignore`.
- Give each block its own setup. mdBook hides lines that start with `# ` on the site, but GitHub shows them, so use few.
- End most blocks with a `println!`, or Run has nothing to show.

### 4. Edit and run
- Website: Rust through the playground, Python through Pyodide 314.0.8. That is **Python 3.14.2, not 3.15**, so `lazy import` and
  `frozendict` fail there. Size: about 6 MB to download, 13 MB on disk, and it can be hosted with the book (tested).
- Offline: the local server now being built is the better answer, because it uses the real 3.15 and the real rustc.
- Safety notes for that server, since any website you visit can send requests to 127.0.0.1:
  - accept only its own `Host` and `Origin`, require a JSON content type, and never send `Access-Control-Allow-Origin: *`;
  - ideally add a random token to the served pages; limit time and output size; kill the whole process group on timeout;
  - run each block in a fresh temporary folder, with `python -I`.
- The page should ask once whether the server is there and otherwise show saved output, so one build serves both places.

### 5. Python / Rust switch
- Default is **Both**, so the book looks as it does now. The choice is remembered and applies to every example.
- Its best use is practice: choose Python, write the Rust in your head, then flip.
- A pair is found automatically when a Rust block directly follows a Python block: 45 pairs today. Another 25 have only a heading
  between them. In the rewrite, put them directly together where it reads well.

## Not worth it
- **Compiling Rust in the browser.** rubrc is a pre-release, has no external crates, and needs special server headers that GitHub
  Pages does not let you set. rubri ships a Miri build whose file name dates it to June 2024, and tens of MB of files.
- **mdbook-tabs or mdbook-langtabs.** Both support mdBook 0.5 (read), but they need markers in the Markdown that look like noise on GitHub.
- **mdbook-quiz.** Questions live in separate files, so GitHub readers lose them. Version 0.5.0 exists; I did not test it with mdBook 0.5.4.
- **mdbook-admonish, mdbook-exercises.** The current versions still depend on mdBook 0.4.
- **Points, streaks, badges, accounts.** They reward clicking, and accounts need a server.
- **AI chat in the page.** Needs a server and a key, and is useless on a plane.
- **Full Jupyter or marimo pages.** A different book, and centred on Python.
- **A service worker for offline reading.** The cloned repository already does this, and stale caches are hard to debug.

## The prototype (old chapter 7)

Folder: `/private/tmp/claude-501/s/454495988659/scratchpad/work-interactive` (temporary: copy what you want to keep).
- View: `open /private/tmp/claude-501/s/454495988659/scratchpad/work-interactive/prototype/book/ch07-ownership-and-borrowing.html`
- To edit and run Python in Chrome, serve it instead: `python3 -m http.server -b 127.0.0.1 -d <that folder>/prototype/book 8123`
- Parts: `prototype/snippets.js` (188 lines), `snippets.css` (22), `tools/record.py` (makes `snippet-outputs.js`), `tools/test.py`.
- Markdown changes: two blocks retagged as `text`, one "Predict first" box, one link to the offline exercises. Nothing else.

**How it was checked.** An automated test drove Chromium, Firefox and WebKit in four situations: from a file and from localhost, each with and
without outside connections. 96 of 108 checks passed: saved output, real error, switch, remembered choice, editing, undo.
The 12 failures are all one check, "no script errors". The errors reported are the diagram bug below and failed requests. The original page shows both (tested in Chromium).
I also looked at two screenshots in the light theme.

| Edited code runs | Chromium | Firefox | WebKit |
|---|---|---|---|
| Rust, internet | yes | yes | yes |
| Rust, no internet | no, shows how to run it locally | same | same |
| Python, localhost, no internet | yes | yes | yes |
| Python, double-clicked file, internet | **no** (worker is blocked) | yes | yes |

**Not checked:** GitHub Pages itself, the real Safari app, phones, dark themes, screen readers, printing, other chapters, and the 15-second stop for endless loops.
Offline was simulated by blocking outside addresses. The recorder uses macOS `sandbox-exec`, so CI on Linux needs another way to isolate code.

## mdBook behaviours that got in the way
- **Existing bug:** `mermaid-init.js` looks for `ayu`, `light` and so on, but mdBook 0.5 names them `mdbook-theme-ayu`. It throws an
  error on page load, and switching theme does not redraw the diagrams. Fix: add the `mdbook-theme-` prefix.
- mdBook wraps code without `fn main` in hidden lines. Remove elements with class `boring` before comparing or editing.
- Arrow keys turn the page, even inside an editable block. Stop key events there (done in the prototype).
- Every page with Rust blocks contacts play.rust-lang.org on load, before anyone presses Run.
- Compiler line numbers are two higher than the reader sees, because of the hidden lines. The prototype does not correct this.
- `src/pyodide` is copied into the site as it is. That makes self-hosting easy, but adds 13 MB to the repository.
- Side finding: the sidebar says "7. 7. Ownership", because mdBook adds a number and `SUMMARY.md` has one too.

## Sources
arxiv.org/abs/2401.01257, pyodide.org (changelog, "Downloading and deploying"), play.rust-lang.org (`/meta/crates`, `/meta/versions`),
github.com/oligamiq/rubrc, github.com/LyonSyonII/rubri, crates.io (mdbook-* dependency lists), rust-lang.github.io/mdBook.
