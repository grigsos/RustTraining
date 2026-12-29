# Tickets

One ticket owns one file, so tickets in the same wave can run at the same time.

| Wave | Tickets | Blocked by |
|---|---|---|
| A. Audit (read-only) | ch00+ch01, ch02 ... ch17, one findings file each | nothing |
| X. Offline exercises | one per folder in `exercises/topics` | nothing; independent of the book |
| Gate | findings and new outline approved by the reader | A |
| B. Foundation edits | getting started, crates, concurrency, FFI | Gate |
| C. Parallel edits | all other chapters | B |
| D. Last edits | optional free-threading chapter, capstone, ch00 index | C |
| E. In-order pass | one agent, first chapter to last, fixes references | D |
| F. Review | accuracy, then blind style test | E |

Editors record changes that affect other chapters in `CHANGELOG.md` instead of editing those files.
