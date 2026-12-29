# Edit ticket

You own ONE chapter file and rewrite it. Do not edit any other file, except where your ticket says so.
Read first: `.tickets/FACTS.md`, `.tickets/STYLE.md`, `.tickets/OUTLINE.md`, your findings file (old chapter and line numbers), and your chapter in full. Never open `mermaid.min.js`.

## Goal
The same book, corrected and clearer. A reader of the old edition should not notice a new author.
- Keep good text as it is. Change what the findings, the outline or a clear teaching need call for.
- Fix every "wrong" and "outdated" finding. Take the "improve" ones that help a beginner. If you reject one, say why in your reply.
- Findings can be mistaken. Check surprising claims yourself, and quote sources only in context.
- The reader knows Python and wants to learn Rust. Do not use an idea before it is taught in the NEW order; if you must, add one short comment such as "`&` = just looking, see Ch. 6".
- Length: about the same as before. A chapter that was split off may grow to stand alone (about 300-450 lines).
- No speed or company numbers without a source. Do not invent any.

## Format
- Chapter opening, dividers, exercises, key insights and "See also" as in STYLE.md. At most two Modern Corner boxes, and none is fine.
- Put each Python block directly before its Rust counterpart, with nothing between them, whenever they show the same thing (a Python/Rust switch may be added later).
- Links use the new numbers and file names. Link only to files that exist in `python-book/src`; for a chapter that does not exist yet, write "Ch. 15" without a link.
- Every Rust block must pass the checker. Prefer complete, runnable examples. Hide setup with lines starting `# `. Intended errors: ```rust,compile_fail,E0382 (use the real code). ```rust,no_run for network or files. ```rust,ignore only as a last resort.
- Python must be valid on 3.15 and pass `ruff check`, except where an error is the point.

## Done when
`tools/check_book.sh <your file name without .md>` prints ok for your chapter (cargo is in ~/.cargo/bin, not on PATH). Two known broken links in ch00 belong to its editor.
You have run the Python examples whose output you show.
No git commands that change state. Temp files go only in your own temp folder.
Final reply, at most 12 lines: main changes, findings rejected and why, changes other chapters need, checker output.
