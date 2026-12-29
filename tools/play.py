#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# ///
"""Opens the book with working Run buttons. Python runs with uv, Rust with your own compiler.

    uv run tools/play.py            build the book if needed, serve it, open the browser
    uv run tools/play.py --no-open  the same without opening the browser

Works offline. Stop it with Ctrl+C.

The time shown is the example's own: it starts when your code starts, not when you click.
Compiling, starting Python and the scan macOS does on every new program are left out.

This program runs code, so it is careful about who may ask:
it listens on this computer only, and /run needs a secret that only the served pages contain.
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

REPO = Path(__file__).resolve().parent.parent
BOOK = REPO / "site" / "python-book-2026"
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


def limited(command: list[str], folder: str, limit: float) -> Result:
    """Runs a command; stops it (and everything it started) after a time or output limit."""
    log, started = Path(folder) / ".output", Path(folder) / ".started"
    started.unlink(missing_ok=True)
    env = ENV | {"PLAY_STARTED": str(started), "PYTHONPATH": str(ASSETS), "PYTHONDONTWRITEBYTECODE": "1"}
    stopped: list[str] = []
    finished = threading.Event()
    with log.open("wb") as out:
        begin = time.clock_gettime(time.CLOCK_MONOTONIC)
        process = subprocess.Popen(
            command, cwd=folder, env=env, start_new_session=True,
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
                elif log.stat().st_size > MAX_OUTPUT:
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
    text = log.read_bytes()[:MAX_OUTPUT].decode(errors="replace")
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


class Handler(SimpleHTTPRequestHandler):
    crates: Crates
    python: str
    own_hosts: set[str]
    one_at_a_time = threading.Semaphore(4)

    def _is_own(self) -> bool:
        # The Host check stops other sites that point their name at this computer.
        return self.headers.get("Host", "") in self.own_hosts

    def do_GET(self) -> None:
        if not self._is_own():
            return self.send_error(403)
        if self.path.split("?")[0] in ("/play.js", "/play.css"):
            name = self.path.split("?")[0].lstrip("/")
            kind = "text/javascript" if name.endswith(".js") else "text/css"
            return self._send((ASSETS / name).read_bytes(), kind)
        file = Path(self.translate_path(self.path))
        if file.is_dir():
            file /= "index.html"
        if file.suffix == ".html" and file.is_file():
            extra = (
                f'<meta name="play-token" content="{TOKEN}">'
                '<link rel="stylesheet" href="/play.css"><script defer src="/play.js"></script></head>'
            )
            page = file.read_text(encoding="utf-8").replace("</head>", extra, 1)
            return self._send(page.encode(), "text/html; charset=utf-8")
        super().do_GET()

    def do_POST(self) -> None:
        origin = self.headers.get("Origin", "").removeprefix("http://")
        token = self.headers.get("X-Play-Token", "")
        if (
            self.path != "/run"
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
            language, code = ask["language"], str(ask["code"])
        except (ValueError, KeyError, TypeError):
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
    print(f"The book is at {url}\nStop with Ctrl+C.", flush=True)
    if not args.no_open:
        webbrowser.open(url)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print()


if __name__ == "__main__":
    main()
