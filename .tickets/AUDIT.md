# Audit ticket

Read-only: write ONLY your findings file, `.tickets/findings/chNN.md`. Never edit the book.
1. Read `.tickets/FACTS.md`, `.tickets/STYLE.md` and your chapter in full. Never open `mermaid.min.js` or other chapters in full.
2. Use the evidence before researching. In EVIDENCE: `rust-snippets.txt` (names are chapter_line), `ruff.txt`, `ty.txt`. Undefined names in fragments are not bugs, and some errors are intentional demos. In REFDOCS: official release notes; grep them. Search the web only if those cannot settle a point.
3. Prove claims: compile or run a minimal case in your own temp folder. Python: `uv run --no-project --python 3.15`; Rust: edition 2024.
4. Look for: wrong or misleading statements, outdated versions/idioms, non-compiling code, wrong comments about output, and places where a beginner would get stuck.

Findings file, at most 120 lines:
- A table: ID | line | severity (wrong / outdated / improve) | problem | proposed fix | proof (command result or source) | other chapters affected
- `## Keep`: what works and must not be touched (3 bullets at most)
- `## Rebuild ideas`: at most 5, each with why it helps a Python developer learn Rust. Say if a section should move, split or merge.
No padding: a short list is a good result. Final reply: at most 10 lines, with counts by severity and the top 3 findings.
