"""Turns exercises/topics into pages: lesson, then each exercise with its hints. Used by tools/play.py.

The pages are plain mdBook pages. tools/play/exercises.js adds the editor and the Check button.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TOPICS = REPO / "exercises" / "topics"
OUT = REPO / "site" / "exercises"
ORDER = [
    "basics", "types-and-strings", "control-flow", "collections", "enums", "ownership", "modules", "error-handling",
    "traits-and-generics", "conversions", "closures-and-iterators", "concurrency", "unsafe-and-testing",
    "python-patterns", "idioms", "capstone",
]
BOOK_TOML = """[book]
title = "Rust exercises for Python Programmers"
language = "en"
[rust]
edition = "2024"
[output.html]
default-theme = "light"
preferred-dark-theme = "ayu"
no-section-label = true
[output.html.playground]
editable = true
runnable = false
"""


def coloured(block: re.Match[str]) -> str:
    """The starter files mark all their examples as `text`; tell Python and Rust apart."""
    code = block[1]
    rust = re.search(r"\bfn \w+|\blet (mut )?\w+|::|;$", code, re.MULTILINE)
    python = re.search(r"^\s*(def|class|import|from|for|if|with|try|return|print|@)\b|^\s*\w+ = ", code, re.MULTILINE)
    language = "rust,ignore" if rust else "python" if python else "text"
    return f"```{language}\n{code}```"


def task(source: str) -> tuple[str, str]:
    """The `//!` comment on top of a starter file, as (title, Markdown)."""
    lines = []
    for line in source.splitlines():
        if not line.startswith("//!"):
            break
        lines.append(line[3:].removeprefix(" "))
    title = re.sub(r"^Exercise \d+:\s*", "", lines[0]).rstrip(".") if lines else "Exercise"
    body = "\n".join(line for line in lines[1:] if not line.startswith("Run: "))
    body = re.sub(r"^```text\n(.*?)^```", coloured, body, flags=re.MULTILINE | re.DOTALL)
    return title[:1].upper() + title[1:], body.strip()


def page(topic: str) -> str:
    folder = TOPICS / topic
    lesson, _, hints = (folder / "README.md").read_text().partition("\n## Hints\n")
    lesson = re.sub(r"^Run one with `cargo .*\n(?:\S.*\n)*\n?", "", lesson, flags=re.MULTILINE)
    parts = [lesson.rstrip(), ""]
    for file in sorted((folder / "src").glob("ex[0-9][0-9].rs")):
        number = file.stem[2:]
        title, body = task(file.read_text())
        parts += [f"## Exercise {number}: {title}", "", body, ""]
        parts += [f'<div class="play-exercise" data-topic="{topic}" data-exercise="{file.stem}"></div>', ""]
        for found in re.finditer(
            rf"<details><summary>{number}: (hint \d+)</summary>\n(.*?)\n</details>", hints, re.DOTALL
        ):
            parts += [f'<details class="play-hint" hidden><summary>{found[1].capitalize()}</summary>', found[2], "</details>", ""]
    return "\n".join(parts) + "\n"


def main() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp, "src")
        src.mkdir()
        Path(tmp, "book.toml").write_text(BOOK_TOML)
        summary = ["# Summary", "", "[How it works](README.md)", ""]
        intro = [
            "# Exercises", "",
            "Pick a topic, read the short lesson, and write your code in the page. **Check** saves it and runs the tests.", "",
            "Stuck? **💡 Hint** opens one hint at a time, starting with the one that fits your mistake.", "",
            "Your code is saved in `exercises/topics/<topic>/src/`, so you can use your own editor and `./ex` too.", "",
        ]
        for number, topic in enumerate(ORDER, 1):
            text = page(topic)
            name = text.split("\n", 1)[0].lstrip("# ").split(":")[0]
            Path(src, f"{topic}.md").write_text(text)
            summary.append(f"- [{number}. {name}]({topic}.md)")
            intro.append(f"{number}. [{name}]({topic}.md)")
        Path(src, "SUMMARY.md").write_text("\n".join(summary) + "\n")
        Path(src, "README.md").write_text("\n".join(intro) + "\n")
        env = os.environ | {"PATH": f"{Path.home() / '.cargo' / 'bin'}{os.pathsep}{os.environ.get('PATH', '')}"}
        built = subprocess.run(
            ["mdbook", "build", "--dest-dir", f"{tmp}/out", tmp], env=env, capture_output=True, text=True, check=False
        )
        if built.returncode:
            print(built.stderr, file=sys.stderr)
            return 1
        shutil.rmtree(OUT, ignore_errors=True)
        shutil.copytree(f"{tmp}/out", OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
