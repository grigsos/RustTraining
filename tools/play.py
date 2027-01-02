#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Opens the book with working Run buttons, and the exercises with Check and Hint. Python runs with uv, Rust with your own compiler.

    uv run tools/play.py            build the book if needed, serve it, open the browser
    uv run tools/play.py --no-open  the same without opening the browser

Works offline. Stop it with Ctrl+C.

The time shown is the example's own: it starts when your code starts, not when you click.
Compiling, starting Python and the scan macOS does on every new program are left out.

This program runs code, so it is careful about who may ask:
it listens on this computer only, and /run, /exercise, /quick and /mark need a secret that only the served pages contain.
"""

import argparse
import hmac
import json
import os
import re
import secrets
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
import webbrowser
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import NamedTuple

import build_exercises
import mistakes
import progress
import quick

REPO = Path(__file__).resolve().parent.parent
BOOK = REPO / "site" / "python-book-2026"
EXERCISES = REPO / "exercises"
ASSETS = REPO / "tools" / "play"
SECONDS = 20
MAX_OUTPUT = 200_000
MAX_CODE = 200_000
WRAPPER = "#![allow(unused)]\nfn main() {\n"  # what mdBook puts around an example without main
TOKEN = secrets.token_urlsafe(32)
ENV = os.environ | {
    "PATH": f"{Path.home() / '.cargo' / 'bin'}{os.pathsep}{os.environ.get('PATH', '')}",
    "PYTHONUNBUFFERED": "1",
}
ENV.pop("VIRTUAL_ENV", None)


class Crates:
    """Compiler flags for the crates the book uses (serde, tokio, ...), found in the background."""

    def __init__(self) -> None:
        self.flags: list[str] = []
        self.starter: list[str] = []
        self.folder = tempfile.TemporaryDirectory(prefix="book-tools-", ignore_cleanup_errors=True)
        self.done = threading.Event()
        threading.Thread(target=self._find, daemon=True).start()

    def _find(self) -> None:
        starter = f"{self.folder.name}/started.o"
        try:
            subprocess.run(["cc", "-O1", "-c", str(ASSETS / "started.c"), "-o", starter], capture_output=True, check=True)
            self.starter = [f"-Clink-arg={starter}"]
        except (OSError, subprocess.CalledProcessError):
            print("Note: times of Rust examples will include the start of the program.")
        try:
            manifest = REPO / "tools" / "snippet-deps" / "Cargo.toml"
            build = subprocess.run(
                ["cargo", "build", "-q", "--offline", "--message-format=json", "--manifest-path", str(manifest)],
                env=ENV, capture_output=True, check=True,
            )
            found = subprocess.run(
                [sys.executable, str(REPO / "tools" / "dep_flags.py")],
                input=build.stdout, capture_output=True, check=True,
            )
            self.flags = found.stdout.decode().splitlines()
        except (OSError, subprocess.CalledProcessError):
            print("Note: examples that use crates such as serde will not run (crates not built).")
        finally:
            self.done.set()


def find_python() -> str:
    """A Python 3.15 with pydantic and pytest, made by uv once. Calling it directly saves uv's start-up on every click."""
    python = ASSETS / ".venv" / "bin" / "python"
    if python.exists():
        return str(python)

    def uv(*command: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(["uv", *command], env=ENV, capture_output=True, text=True, check=False)

    plain = uv("python", "find", "--no-project", "3.15")
    if plain.returncode:
        sys.exit("uv has no Python 3.15 yet. Run this once, with internet: uv python install 3.15")
    made = uv("venv", "--quiet", "--python", plain.stdout.strip(), str(ASSETS / ".venv"))
    if made.returncode == 0 and uv("pip", "install", "--quiet", "--python", str(python), "pydantic", "pytest").returncode == 0:
        return str(python)
    shutil.rmtree(ASSETS / ".venv", ignore_errors=True)
    print("Note: examples that use pydantic or pytest will not run (they could not be installed).")
    return plain.stdout.strip()


class Result(NamedTuple):
    ok: bool
    out: str
    seconds: float


def limited(command: list[str], folder: str, limit: float, cwd: Path | None = None, most: int = MAX_OUTPUT) -> Result:
    """Runs a command; stops it (and everything it started) after a time or output limit."""
    log, started = Path(folder) / ".output", Path(folder) / ".started"
    started.unlink(missing_ok=True)
    env = ENV | {"PLAY_STARTED": str(started), "PYTHONPATH": str(ASSETS), "PYTHONDONTWRITEBYTECODE": "1"}
    stopped: list[str] = []
    finished = threading.Event()
    with log.open("wb") as out:
        begin = time.clock_gettime(time.CLOCK_MONOTONIC)
        process = subprocess.Popen(
            command, cwd=cwd or folder, env=env, start_new_session=True,
            stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT,
        )

        def kill_all() -> None:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass

        def watch() -> None:
            give_up = time.monotonic() + limit
            while not finished.wait(0.05):
                if time.monotonic() > give_up:
                    stopped.append(f"\n[stopped after {limit:.0f} seconds]")
                elif log.stat().st_size > most:
                    stopped.append("\n[stopped: too much output]")
                if stopped:
                    return kill_all()

        watcher = threading.Thread(target=watch, daemon=True)
        watcher.start()
        process.wait()  # nothing else happens in this thread, so the end time is exact
        end = time.clock_gettime(time.CLOCK_MONOTONIC)
        finished.set()
        watcher.join()
        kill_all()  # also ends helpers the example left behind
    try:
        begin = float(started.read_text())
    except (OSError, ValueError):
        pass
    text = log.read_bytes()[:most].decode(errors="replace")
    return Result(process.returncode == 0 and not stopped, text + "".join(stopped), end - begin)


def run_python(code: str, folder: str, python: str) -> dict[str, object]:
    Path(folder, "example.py").write_text(code)
    command = [python, "example.py"]
    if re.search(r"^def test_", code, re.MULTILINE):
        command = [python, "-m", "pytest", "-q", "--color=no", "-p", "no:cacheprovider", "example.py"]
    ran = limited(command, folder, SECONDS)
    return {"ok": ran.ok, "out": ran.out.replace(f"{os.path.realpath(folder)}/", ""), "ran": ran.seconds}


def run_rust(code: str, folder: str, crates: Crates, fast: bool) -> dict[str, object]:
    test = "#[test]" in code or "#[tokio::test]" in code
    if test and code.startswith(WRAPPER):  # tests inside a function are never run, so undo mdBook's wrapping
        code = code.removeprefix(WRAPPER).rstrip().removesuffix("}")
    Path(folder, "main.rs").write_text(code)
    crates.done.wait(120)
    built = limited(
        ["rustc", "--edition=2024", "--color=never", "-Cdebuginfo=0", *(["-O"] if fast else []), *(["--test"] if test else []),
         *crates.starter, *crates.flags, "main.rs", "-o", "example"],
        folder, 60,
    )
    if not built.ok:
        return {"ok": False, "out": built.out}
    ran = limited(["./example"], folder, SECONDS)
    return {"ok": ran.ok, "out": ran.out, "ran": ran.seconds, "built": built.seconds}


one_check = threading.Lock()  # cargo works on one check at a time
one_file = threading.Lock()  # short, so that saving never waits for a check


def exercise(ask: dict[str, object], folder: str) -> dict[str, object]:
    """Opens, saves or checks one exercise. The file on disk is the only copy, so ./ex and an editor see the same code."""
    topic, name = str(ask["topic"]), str(ask["exercise"])
    if topic not in build_exercises.ORDER or not re.fullmatch(r"ex\d\d", name):
        raise ValueError(topic)
    home = EXERCISES / "topics" / topic
    file = home / "src" / f"{name}.rs"
    if ask["do"] == "answer":
        return {"code": without_header((home / "solutions" / f"{name}.rs").read_text())}
    with one_file:
        disk = file.read_text()
        header = disk[: len(disk) - len(without_header(disk))]
        if ask["do"] == "open":
            return {"code": disk[len(header):], "first": header.count("\n") + 1}
        code = str(ask["code"])
        if disk[len(header):] not in (code, ask["before"]):
            return {"changed": disk[len(header):]}  # edited elsewhere: the page asks which one to keep
        if disk != header + code:
            draft = file.with_suffix(".rs.new")
            draft.write_text(header + code)
            draft.replace(file)
        if ask["do"] == "save":
            return {}
    with one_check:
        result = check(topic, name, header + code, folder)
    progress.record(exercise=f"{topic} {int(name[2:])}", did="check", result=result["state"])
    return result


def without_header(source: str) -> str:
    """The code below the `//!` comment, which the page already shows as text."""
    return re.sub(r"\A(//!.*\n)+\n*", "", source)


def check(topic: str, name: str, source: str, folder: str) -> dict[str, object]:
    command = ["cargo", "test", "--offline", "-p", topic, "--features", f"solutions,mine-{name}", "--test", name]
    built = limited([*command, "--no-run", "--message-format=json"], folder, 120, cwd=EXERCISES, most=5_000_000)
    if not built.ok:
        errors = mistakes.compiler_errors(built.out, name)
        own = list(mistakes.functions(source))
        where = next((int(str(e["line"])) for e in errors if e["line"]), 0)
        before = mistakes.functions("\n".join(source.splitlines()[:where]))
        uses = [n for n in own if n in before][-1:]
        return {"state": "compile", "errors": errors, "uses": uses, "out": "" if errors else built.out[-3000:]}
    ran = limited(command, folder, 10, cwd=EXERCISES)
    results = mistakes.test_results(ran.out, (EXERCISES / "topics" / topic / "tests" / f"{name}.rs").read_text(), source)
    if ran.ok:
        return {"state": "done", "tests": results}
    return {"state": "tests", "tests": results, "nudge": mistakes.explain_tests(results), "out": "" if results else ran.out[-3000:]}


def quick_exercise(ask: dict[str, object]) -> dict[str, object]:
    """Opens, saves or checks a quick exercise. Your code and a small log stay in exercises/my-answers, which git ignores."""
    chapter, do = str(ask["chapter"]), ask["do"]
    if chapter not in quick.chapters():
        raise ValueError(chapter)
    exercises = quick.load(chapter)
    mine = progress.MINE
    if do == "open":
        book = build_exercises.plan()
        at = next(i for i, c in enumerate(book) if c.number == int(chapter[2:]))
        after = book[at + 1] if at + 1 < len(book) else None
        states = progress.exercises(progress.events())
        shown = []
        for e in exercises:
            file = mine / f"{chapter}-{e['id']}.rs"
            start = e.get("start") or e["code"]
            code = file.read_text() if e["kind"] != "predict" and file.exists() else start
            shown.append({k: e.get(k) for k in ("title", "kind", "task", "options", "hint", "rule", "step")} | {
                "start": start, "code": code, "about": quick.section(chapter, e),
                "state": states.get(f"{chapter} {e['id']}", {}).get("state", ""), "why": states.get(f"{chapter} {e['id']}", {}).get("why", "")})
        return {
            "number": book[at].number, "title": book[at].title, "file": book[at].file[:-3] + ".html", "exercises": shown, "intro": quick.intro(chapter),
            "next": {"number": after.number, "file": after.file[:-3] + ".html"} if after else None,
        }
    number = int(str(ask["number"]))
    if not 1 <= number <= len(exercises):
        raise ValueError(number)
    e = exercises[number - 1]
    mine.mkdir(exist_ok=True)
    result: dict[str, object] = {}
    if "code" in ask and e["kind"] != "predict":
        (mine / f"{chapter}-{e['id']}.rs").write_text(str(ask["code"]))
    if do == "save":
        return result
    if do == "check":
        with Handler.one_at_a_time:
            result = quick.predict(e, int(str(ask["choice"]))) if e["kind"] == "predict" else quick.check(e, str(ask["code"]))
    elif do == "answer":
        result = {"code": e["answer"]}
    elif do != "log":
        raise ValueError(do)
    note = {"exercise": f"{chapter} {e['id']}", "did": ask.get("what", do)}
    if do == "check":
        note |= {"result": result["state"], "title": result.get("title", "")} | {k: ask[k] for k in ("code", "choice") if k in ask}
    if not (do == "answer" and ask.get("solved")):  # looking at our answer after your own is no help
        progress.record(**note)
    return result


def mark(ask: dict[str, object]) -> dict[str, object]:
    """Notes that you read a chapter, or want to read a section again."""
    what, value = str(ask["what"]), str(ask["value"])
    if what in ("read", "unread") and re.fullmatch(r"ch\d\d", value):
        progress.record(**{what: value})
    elif what in ("bookmark", "unbookmark") and re.fullmatch(r"/ch[\w-]+\.html#[\w-]+", value):
        progress.record(**{what: value, "title": str(ask.get("title", ""))[:200]})
    else:
        raise ValueError(what)
    return progress.overview()


class Handler(SimpleHTTPRequestHandler):
    crates: Crates
    python: str
    own_hosts: set[str]
    one_at_a_time = threading.Semaphore(4)

    def _is_own(self) -> bool:
        # The Host check stops other sites that point their name at this computer.
        return self.headers.get("Host", "") in self.own_hosts

    def translate_path(self, path: str) -> str:
        if path.startswith("/exercises/"):
            original, self.directory = self.directory, str(build_exercises.OUT)
            try:
                return super().translate_path(path.removeprefix("/exercises"))
            finally:
                self.directory = original
        return super().translate_path(path)

    def do_GET(self) -> None:
        if not self._is_own():
            return self.send_error(403)
        if self.path.split("?")[0] in ("/play.js", "/play.css", "/exercises.js", "/quick.js", "/quick.css"):
            name = self.path.split("?")[0].lstrip("/")
            kind = "text/javascript" if name.endswith(".js") else "text/css"
            return self._send((ASSETS / name).read_bytes(), kind)
        if found := re.fullmatch(r"/quick/(ch\d\d)\.html", self.path.split("?")[0]):
            if found[1] not in quick.chapters():
                return self.send_error(404)
            scripts = [next(build_exercises.OUT.glob(f"{name}-*.js")).name for name in ("ace", "mode-rust", "theme-dawn", "theme-tomorrow_night")]
            page = (ASSETS / "quick.html").read_text(encoding="utf-8")
            page = page.replace("ACE", f'<meta name="play-token" content="{TOKEN}">' + "".join(f'<script src="/exercises/{s}"></script>' for s in scripts))
            return self._send(page.encode(), "text/html; charset=utf-8")
        if self.path.split("?")[0] == "/progress.html":
            return self._send(progress.page().encode(), "text/html; charset=utf-8")
        if self.path.split("?")[0] == "/progress.json":
            return self._send(json.dumps(progress.overview()).encode(), "application/json")
        file = Path(self.translate_path(self.path))
        if file.is_dir():
            file /= "index.html"
        if file.suffix == ".html" and file.is_file():
            script = "exercises" if self.path.startswith("/exercises/") else "play"
            extra = (
                f'<meta name="play-token" content="{TOKEN}">'
                '<link rel="stylesheet" href="/play.css">'
                f'<script defer src="/{script}.js"></script></head>'
            )
            page = file.read_text(encoding="utf-8").replace("</head>", extra, 1)
            return self._send(page.encode(), "text/html; charset=utf-8")
        super().do_GET()

    def do_POST(self) -> None:
        origin = self.headers.get("Origin", "").removeprefix("http://")
        token = self.headers.get("X-Play-Token", "")
        if (
            self.path not in ("/run", "/exercise", "/quick", "/mark")
            or not self._is_own()
            or origin not in self.own_hosts
            or not hmac.compare_digest(token.encode(), TOKEN.encode())
        ):
            return self.send_error(403)
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if not 0 < size <= MAX_CODE:
                return self.send_error(413)
            ask = json.loads(self.rfile.read(size))
            if self.path == "/exercise":
                with tempfile.TemporaryDirectory(prefix="book-", ignore_cleanup_errors=True) as folder:
                    return self._send(json.dumps(exercise(ask, folder)).encode(), "application/json")
            if self.path == "/quick":
                return self._send(json.dumps(quick_exercise(ask)).encode(), "application/json")
            if self.path == "/mark":
                return self._send(json.dumps(mark(ask)).encode(), "application/json")
            language, code = ask["language"], str(ask["code"])
        except (ValueError, KeyError, TypeError, IndexError):
            return self.send_error(400)
        with self.one_at_a_time, tempfile.TemporaryDirectory(prefix="book-", ignore_cleanup_errors=True) as folder:
            if language == "python":
                answer = run_python(code, folder, self.python)
            elif language == "rust":
                answer = run_rust(code, folder, self.crates, ask.get("fast") is True)
            else:
                return self.send_error(400)
        self._send(json.dumps(answer).encode(), "application/json")

    def _send(self, body: bytes, kind: str) -> None:
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, format: str, *args: object) -> None:
        pass


def main() -> None:
    parser = argparse.ArgumentParser(description="Opens the book with working Run buttons.")
    parser.add_argument("--port", type=int, default=3015)
    parser.add_argument("--no-open", action="store_true", help="do not open the browser")
    args = parser.parse_args()
    if not (BOOK / "index.html").exists():
        subprocess.run([str(REPO / "tools" / "build_offline.sh")], check=True)

    if build_exercises.main():
        print("Note: the exercise pages could not be built. ./ex in the exercises folder still works.")
    Handler.own_hosts = {f"127.0.0.1:{args.port}", f"localhost:{args.port}"}
    try:
        server = ThreadingHTTPServer(
            ("127.0.0.1", args.port), lambda *a: Handler(*a, directory=str(BOOK))
        )
    except OSError:
        sys.exit(f"Port {args.port} is busy. Is the book already open? Otherwise try --port {args.port + 1}")
    Handler.python = find_python()
    Handler.crates = Crates()
    url = f"http://127.0.0.1:{args.port}/"
    print(f"The book is at {url}\nThe exercises are at {url}exercises/index.html\nStop with Ctrl+C.", flush=True)
    if not args.no_open:
        webbrowser.open(url)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print()


if __name__ == "__main__":
    main()
