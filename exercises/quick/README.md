# Quick exercises

One file per chapter. `tools/play.py` shows them, one per screen. `python3 tools/quick.py` checks them all.

Rules: one new idea each, one to three minutes, at most 50 words to read and 10 lines to write.
Only use what the book has explained so far.

- `kind = "predict"`: `code`, `options`, `correct` (counted from 0), `whys` (one per option), `outcome` (`prints`, `error` or `panic`).
- `kind = "fix"` or `"write"`: `start` and `answer`, checked in one of two ways:
  - `prints`: the program's output. `keep`: lines that must stay.
  - `input` (a tuple type), `names`, `call` and `random`: your function is compared with the answer on hundreds of inputs. `also`: inputs that must be included.
- `hint`: a question. `rule`: the idea behind it. Neither shows the answer.
- `wrong`: typical wrong answers. If your code behaves the same on every input, you get that hint.
- `errors`: typical compile errors, by error code. `notes`: the result is right, but the idea was skipped (`has`/`missing`: a pattern in the code).

Every `wrong`, `errors` and `notes` entry has `code` that triggers it, so the check proves that the hint appears.
