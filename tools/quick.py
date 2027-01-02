"""The quick exercises: runs your code, compares it with the answer on hundreds of inputs, and picks a fitting hint.

Used by tools/play.py. On its own it checks that every exercise, and every prepared hint, works:

    python3 tools/quick.py [ch03 ...]
"""

import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

import mistakes

FOLDER = Path(__file__).resolve().parent.parent / "exercises" / "quick"
BOOK = FOLDER.parent.parent / "python-book" / "src"
STEPS = ("till", "read", "check", "total", "report")
SECONDS = 5
ENV = os.environ | {"PATH": f"{Path.home() / '.cargo' / 'bin'}{os.pathsep}{os.environ.get('PATH', '')}"}
Exercise = dict[str, Any]

# Compares the functions. Lines for us start with \x01, so text that your code prints cannot be mistaken for them.
COMPARE = r"""
#![allow(warnings)]
#[path = "mine.rs"] mod mine;
#[path = "answer.rs"] mod answer;
MODULES
use std::panic::{catch_unwind, set_hook, AssertUnwindSafe};
use std::sync::Mutex;
type In = INPUT;
static WHY: Mutex<String> = Mutex::new(String::new());

struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0
    }
    fn int(&mut self, low: i64, high: i64) -> i64 {
        let width = (high - low + 1) as u64;
        let edge = (self.next() % 3).min(width - 1) as i64;
        match self.next() % 8 { 0 => low + edge, 1 => high - edge, _ => low + (self.next() % width) as i64 }
    }
    fn u32(&mut self, low: i64, high: i64) -> u32 { self.int(low, high) as u32 }
    fn i32(&mut self, low: i64, high: i64) -> i32 { self.int(low, high) as i32 }
    fn bool(&mut self) -> bool { self.next() % 2 == 0 }
    fn list(&mut self, longest: i64, low: i64, high: i64) -> Vec<i32> {
        let n = self.int(0, longest); (0..n).map(|_| self.i32(low, high)).collect()
    }
    fn amounts(&mut self, longest: i64, low: i64, high: i64) -> Vec<u32> {
        self.list(longest, low, high).into_iter().map(|n| n as u32).collect()
    }
    fn pick(&mut self, from: &[&str]) -> String { from[(self.next() % from.len() as u64) as usize].to_string() }
    fn messy(&mut self) -> String {  // a status as a till writes it
        let word = self.pick(&["paid", "failed", "open", "PAID", "Failed", "Paid", "FAILED", "OPEN"]);
        let (before, after) = (self.pick(&["", "", " ", "  "]), self.pick(&["", "", " ", "\t"]));
        format!("{before}{word}{after}")
    }
    fn day(&mut self) -> String {  // one order per line
        let n = self.int(0, 5);
        (0..n).map(|_| { let id = self.int(1, 99); let mut s = self.messy(); if self.int(0, 9) == 5 { s = "unpaid".into(); }
            let (before, note) = (self.pick(&["", "", " "]), self.pick(&["", "no sugar", "card failed"]));
            format!("{before}{id};{note};{}", s.trim_start()) }).collect::<Vec<_>>().join("\n")
    }
    fn word(&mut self) -> String {
        let n = self.int(0, 9); (0..n).map(|_| char::from(b'a' + self.int(0, 25) as u8)).collect()
    }
}
fn run(f: fn(In) -> String, input: &In) -> Result<String, String> {
    let input = input.clone();
    catch_unwind(AssertUnwindSafe(|| f(input))).map_err(|_| WHY.lock().unwrap().clone())
}
fn same(a: &Result<String, String>, b: &Result<String, String>) -> bool {
    if a == b { return true; }
    let number = |r: &Result<String, String>| r.as_ref().ok()?.parse::<f64>().ok();
    match (number(a), number(b)) {  // 0.1 + 0.2 is not exactly 0.3, and that is not your mistake
        (Some(x), Some(y)) => (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.0),
        _ => false,
    }
}
fn say(kind: &str, parts: &[String]) { println!("\n\u{1}{kind}\u{2}{}", parts.join("\u{2}").replace('\n', "\u{3}")); }
fn show(input: &In) -> Vec<String> { let i = input.clone(); vec![SHOW] }

fn main() {
    set_hook(Box::new(|info| {
        let text = info.payload_as_str().unwrap_or("panic").to_string();
        *WHY.lock().unwrap() = text;
    }));
    let mut r = Random(0x9E3779B97F4A7C15);
    let mut inputs: Vec<In> = vec![ALSO];
    for _ in 0..300 { inputs.push(RANDOM); }
    let wrong: Vec<fn(In) -> String> = vec![WRONG];
    let mut fits = vec![true; wrong.len()];
    let mut worst: Option<(usize, Vec<String>)> = None;
    let mut passed = 0;
    for input in &inputs {
        let want = run(answer::__run, input);
        say("try", &show(input));
        let got = run(mine::__run, input);
        for (k, f) in wrong.iter().enumerate() {
            if fits[k] && !same(&run(*f, input), &got) { fits[k] = false; }
        }
        if same(&got, &want) { passed += 1; continue; }
        let mut line = show(input);
        let size = line.join("").replace("true", "true..").len();  // show the simplest case
        if worst.as_ref().is_none_or(|w| size < w.0) {
            let stopped = got.is_err();
            line.insert(0, want.unwrap_or_default());
            line.insert(0, got.unwrap_or_else(|e| e));
            line.insert(0, stopped.to_string());
            worst = Some((size, line));
        }
    }
    say("passed", &[passed.to_string(), inputs.len().to_string()]);
    if let Some((_, line)) = worst { say("bad", &line); }
    for (k, fit) in fits.iter().enumerate() { if *fit { say("fits", &[k.to_string()]); } }
}
"""


def load(chapter: str) -> list[Exercise]:
    with (FOLDER / f"{chapter}.toml").open("rb") as file:
        exercises: list[Exercise] = tomllib.load(file)["exercise"]
    for e in exercises:
        e["id"] = re.sub(r"[^a-z0-9]+", "-", e["title"].lower()).strip("-")
        for field in ("start", "answer", "code"):
            if field in e:
                e[field] = e[field].lstrip("\n")
    return exercises


def intro(chapter: str) -> str:
    """What happens in the café's system in this chapter."""
    with (FOLDER / f"{chapter}.toml").open("rb") as file:
        return str(tomllib.load(file)["intro"])


def section(chapter: str, e: Exercise) -> tuple[str, str]:
    """The part of the book an exercise is about: its title and its address."""
    chapter = e.get("about_chapter", chapter)
    file = next(BOOK.glob(f"{chapter}-*.md"))
    text = re.sub(r"^```.*?^```", "", file.read_text(), flags=re.MULTILINE | re.DOTALL)
    if not re.search(rf"^#+ {re.escape(e['about'])}$", text, re.MULTILINE):
        raise ValueError(f"{file.name} has no section \"{e['about']}\"")
    anchor = re.sub(r"[^\w\- ]", "", e["about"].lower()).replace(" ", "-")
    return e["about"].replace("`", ""), f"/{file.stem}.html#{anchor}"


def chapters() -> list[str]:
    return sorted(f.stem for f in FOLDER.glob("ch[0-9][0-9].toml"))


def rustc(main: str, folder: str) -> list[dict[str, Any]] | None:
    """Compiles; gives the errors, or None when there are none."""
    done = subprocess.run(
        ["rustc", "--edition=2024", "--error-format=json", "-Awarnings", "-Cdebuginfo=0", main, "-o", "program"],
        cwd=folder, env=ENV, capture_output=True, text=True, timeout=60, check=False)
    if done.returncode == 0:
        return None
    messages = [json.loads(line) for line in done.stderr.splitlines() if line.startswith("{")]
    return [m for m in messages if m["level"] == "error" and m["spans"]]


def run(folder: str) -> tuple[str, int | None]:
    """The output and the exit code, or None if it had to be stopped."""
    with Path(folder, "out").open("wb") as out:
        process = subprocess.Popen(["./program"], cwd=folder, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT)
        try:
            code: int | None = process.wait(SECONDS)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
            code = None
    with Path(folder, "out").open("rb") as file:
        return file.read(300_000).decode(errors="replace"), code


def squeeze(text: str) -> str:
    return re.sub(r"\s+", "", text)


def without_comments(code: str) -> str:
    return re.sub(r"//(?!=).*", "", code)  # `//=` is a Python habit, not a comment


def predict(e: Exercise, choice: int) -> dict[str, Any]:
    """Runs the program for real, so that you see it, not only read it."""
    with tempfile.TemporaryDirectory(prefix="quick-", ignore_cleanup_errors=True) as folder:
        Path(folder, "mine.rs").write_text(e["code"])
        errors = rustc("mine.rs", folder)
        if errors is not None:
            outcome, proof = "error", errors[0]["rendered"].rstrip()
        else:
            output, code = run(folder)
            outcome, proof = ("prints" if code == 0 else "panic"), output.rstrip()
    return {"state": "done" if choice == e["correct"] else "wrong", "text": e["whys"][choice], "proof": proof, "outcome": outcome}


def explain(errors: list[dict[str, Any]], e: Exercise, code: str) -> dict[str, Any]:
    first = mistakes.explain_error(errors[0], "mine.rs")
    hint, line = first["hint"], first["line"]
    if line > code.count("\n") + 1 or not line:
        line = 0
        if "call" in e:
            hint = "Your function was changed on the outside. Keep its name, its parameters and its result type as they were."
    for known in e.get("errors", []):
        if known["error"] == first["code"] and re.search(known.get("needs", ""), without_comments(code)):
            hint = known["hint"]
            break
    else:
        if hint == mistakes.NO_IDEA:
            # No code means a typing error. Otherwise the exercise's own question says more than a general remark.
            hint = "" if first["code"] else f"Rust could not read this as code. Look at line {line}, and at the end of the line before it."
    return {"state": "compile", "title": first["message"], "line": line, "proof": first["text"], "help": first["help"], "hint": hint}


def check(e: Exercise, code: str) -> dict[str, Any]:
    if squeeze(without_comments(code)) == squeeze(without_comments(e["start"])) and e["kind"] == "write":
        return {"state": "todo", "title": "Nothing written yet."}
    for line in e.get("keep", []):
        if squeeze(line) not in squeeze(without_comments(code)):
            return {"state": "wrong", "title": "Please leave this line as it was:", "proof": line, "hint": "Solve it in the other lines."}
    with tempfile.TemporaryDirectory(prefix="quick-", ignore_cleanup_errors=True) as folder:
        result = check_program(e, code, folder) if "prints" in e else check_function(e, code, folder)
    if result["state"] == "done":
        for note in e.get("notes", []):
            text = without_comments(code)
            if ("has" in note and re.search(note["has"], text)) or ("missing" in note and not re.search(note["missing"], text)):
                result["note"] = note["say"]
                break
    return result


def check_program(e: Exercise, code: str, folder: str) -> dict[str, Any]:
    Path(folder, "mine.rs").write_text(code)
    errors = rustc("mine.rs", folder)
    if errors is not None:
        return explain(errors, e, code)
    output, status = run(folder)
    if status is None:
        return {"state": "wrong", "title": "It never ends.", "hint": "Look for a loop whose condition never becomes false."}
    if status:
        return {"state": "wrong", "title": "It compiles, but stops with an error.", "proof": output.strip()}
    if output.strip() != e["prints"].strip():
        return {"state": "wrong", "title": "It runs, but prints something else.",
                "proof": f"yours:\n{output.strip() or '(nothing)'}\n\nwanted:\n{e['prints'].strip()}",
                "hint": mistakes.difference(output.strip(), e["prints"].strip()).strip()}
    return {"state": "done", "title": "Right!", "proof": output.strip()}


def check_function(e: Exercise, code: str, folder: str) -> dict[str, Any]:
    tail = f'\npub fn __run(i: {e["input"]}) -> String {{ format!("{{:?}}", {e["call"]}) }}\n'
    wrong = e.get("wrong", [])
    Path(folder, "mine.rs").write_text(code + tail)
    Path(folder, "answer.rs").write_text(e["answer"] + tail)
    for k, w in enumerate(wrong):
        Path(folder, f"wrong{k}.rs").write_text(w["code"] + tail)
    parts = {
        "MODULES": "\n".join(f"mod wrong{k};" for k in range(len(wrong))),
        "INPUT": e["input"], "ALSO": e.get("also", ""), "RANDOM": e["random"],
        "WRONG": ", ".join(f"wrong{k}::__run" for k in range(len(wrong))),
        "SHOW": ", ".join(f'format!("{{:?}}", i.{k})' for k in range(len(e["names"]))),
    }
    Path(folder, "main.rs").write_text(re.sub(r"\b(" + "|".join(parts) + r")\b", lambda m: parts[m[1]], COMPARE))
    errors = rustc("main.rs", folder)
    if errors is not None:
        return explain(errors, e, code)
    output, status = run(folder)
    facts: dict[str, list[list[str]]] = {}
    for line in output.splitlines():
        if line.startswith("\x01"):
            kind, *values = line[1:].replace("\x03", "\n").split("\x02")
            facts.setdefault(kind, []).append(values)

    def call(values: list[str]) -> str:
        return ", ".join(f"{name} = {value}" for name, value in zip(e["names"], values, strict=True))

    if status is None or "passed" not in facts:
        last = call(facts["try"][-1]) if "try" in facts else "the first input"
        return {"state": "wrong", "title": f"For {last} it never ends." if status is None else f"For {last} the whole program crashes.",
                "hint": "Follow your loop for this input. What has to change in every round, so that it ends?"}
    passed, tried = facts["passed"][0]
    if "bad" not in facts:
        return {"state": "done", "title": f"Right, for all {tried} inputs!"}
    stopped, got, want, *values = facts["bad"][0]
    title = f"For {call(values)} " + (f"your code stops: {got}." if stopped == "true" else f"you get {got}, and it should be {want}.")
    result = {"state": "wrong", "title": title, "proof": f"{passed} of {tried} inputs were right."}
    known = mistakes.find(mistakes.PANICS, got) if stopped == "true" else None
    fits = [wrong[int(f[0])] for f in facts.get("fits", [])]
    fits = [w for w in fits if re.search(w.get("needs", ""), without_comments(code))]
    if fits:
        result["hint"] = fits[0]["hint"]
    elif known:
        result["hint"] = known[0]
    return result


def problems(chapter: str, number: int, e: Exercise) -> list[str]:
    """What is wrong with the exercise itself. Nothing, if all is well."""
    found: list[str] = []

    def expect(what: str, ok: bool, saw: object = "") -> None:
        if not ok:
            found.append(f"{chapter} {number} ({e['title']}): {what} {saw}")

    expect("more than 50 words", len(e["task"].split()) <= (60 if "10 minutes" in e["title"] else 50))
    expect("unknown step", e["step"] in STEPS)
    try:
        section(chapter, e)
    except ValueError as error:
        expect("", False, error)
    expect("no hint or rule", bool(e["hint"] and e["rule"]))
    if e["kind"] == "predict":
        r = predict(e, e["correct"])
        expect("the real result is different:", r["outcome"] == e["outcome"], r)
        expect("not one reason per option", len(e["whys"]) == len(e["options"]))
        return found
    r = check(e, e["answer"])
    expect("the answer fails:", r["state"] == "done" and "note" not in r, r)
    r = check(e, e["start"])
    expect("the start already passes", r["state"] != "done", r)
    for w in e.get("wrong", []):
        r = check(e, w["code"])
        expect("a wrong answer gets another hint:", r["state"] == "wrong" and r.get("hint") == w["hint"], (w["code"], r))
    for w in e.get("errors", []):
        r = check(e, w["code"])
        expect("an error gets another hint:", r["state"] == "compile" and r.get("hint") == w["hint"], (w["code"], r))
    for w in e.get("notes", []):
        r = check(e, w["code"])
        expect("no note:", r["state"] == "done" and r.get("note") == w["say"], (w["code"], r))
    return found


def main() -> int:
    jobs = [(c, n, e) for c in (sys.argv[1:] or chapters()) for n, e in enumerate(load(c), 1)]
    with ThreadPoolExecutor(4) as pool:
        bad = [p for found in pool.map(lambda job: problems(*job), jobs) for p in found]
    print("\n".join(bad) if bad else f"{len(jobs)} quick exercises are fine, with all their hints")
    return len(bad)


if __name__ == "__main__":
    sys.exit(main())
