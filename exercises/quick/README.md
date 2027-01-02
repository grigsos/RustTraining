# Quick exercises

One file per chapter. `tools/play.py` shows them, one per screen. `python3 tools/quick.py` checks them all.

Rules: one new idea each, one to three minutes, at most 50 words to read and 10 lines to write.
Only use what the book has explained so far.

Every exercise is a piece of the same program: the nightly job of a company with twelve cafés. Tills send lines such as
`1042;no sugar;paid`, and the job reads, checks, adds up and reports them. Money is in whole cents. The task says what the
result is for. If you cannot say that in a few words, it is the wrong exercise.

- `intro` (once per file): what happens to the nightly job in this chapter. Shown before the first check, and above the chapter's Practice list.
- `step`: where in the job it belongs: `till`, `read`, `check`, `total` or `report`.
- `about`: the heading in the chapter that explains it (`about_chapter` if it is in another chapter).
- Do not change a `title` later: saved answers and progress hang on it.

- `kind = "predict"`: `code`, `options`, `correct` (counted from 0), `whys` (one per option), `outcome` (`prints`, `error` or `panic`).
- `kind = "fix"` or `"write"`: `start` and `answer`, checked in one of two ways:
  - `prints`: the program's output. `keep`: lines that must stay.
  - `input` (a tuple type), `names`, `call` and `random`: your function is compared with the answer on hundreds of inputs. `also`: inputs that must be included.
- `hint`: a question. `rule`: the idea behind it. Neither shows the answer.
- `wrong`: typical wrong answers. If your code behaves the same on every input, you get that hint (`needs`: only if the code matches this pattern).
- `errors`: typical compile errors, by error code. `notes`: the result is right, but the idea was skipped (`has`/`missing`: a pattern in the code).

Every `wrong`, `errors` and `notes` entry has `code` that triggers it, so the check proves that the hint appears.
