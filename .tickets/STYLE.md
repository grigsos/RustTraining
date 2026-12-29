# House style (measured from the original)

- Opening block on every chapter except ch00: `> **What you'll learn:** ...` then `> **Difficulty:** 🟢/🟡/🔴 ...`.
- Rhythm: short prose (1-3 sentences), a Python block starting `# Python — ...`, then a Rust block starting `// Rust — ...`, then a table or a `> **Key insight**:` quote.
- `***` between major sections. `> 📌 **See also**: [Ch. N — Title](file.md)` for links.
- A chapter ends with a generated `## Practice` list (from `exercises/PLAN.txt`). Only ch18 and ch19 also have an exercise in the text, in `<details><summary><strong>🏋️ Exercise: ...` with a nested solution.
- Teaching comments sit inside the code at line ends. Direct "you", plain words, light humour, no essays.
- One Mermaid diagram per chapter at most, unless it already has more.
- New features that are not core go in at most two boxes at the end of the chapter:

> **🆕 Modern Corner: `let-else` (Rust 1.65+)**
>
> Like Python's `if user is None: return`, but the compiler makes sure you really do exit:
> ```rust
> let Some(user) = find_user(id) else {
>     return Err("no such user".into());
> };
> ```
