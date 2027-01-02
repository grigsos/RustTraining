"""Turns exercises/topics into pages: lesson, then each exercise with its hints. Used by tools/play.py.

    --write   copy exercises/PLAN.txt into the chapters' Practice sections and exercises/README.md
    --check   say whether those copies are up to date

The pages are plain mdBook pages. tools/play/exercises.js adds the editor and the Check button.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import NamedTuple

import quick

REPO = Path(__file__).resolve().parent.parent
TOPICS = REPO / "exercises" / "topics"
OUT = REPO / "site" / "exercises"
PLAN = REPO / "exercises" / "PLAN.txt"
BOOK = REPO / "python-book" / "src"
ORDER = [
    "collections", "enums", "error-handling", "modules",
    "traits-and-generics", "conversions", "closures-and-iterators", "unsafe-and-testing", "concurrency",
    "ownership", "python-patterns", "idioms", "capstone",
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


class Exercise(NamedTuple):
    topic: str
    number: int
    about: str  # from the table in the topic's README
    level: str

    @property
    def link(self) -> str:
        if self.topic.startswith("ch"):  # a quick exercise
            return f"/quick/{self.topic}.html#{self.number}"
        return f"{self.topic}.md#ex{self.number:02}"


class Chapter(NamedTuple):
    number: int
    title: str
    file: str
    part: str
    ends_part: bool
    exercises: list[Exercise]


def plan() -> list[Chapter]:
    """All chapters of the book, with the exercises that belong to them. Stops if an exercise is missing or listed twice."""
    about: dict[tuple[str, int], Exercise] = {}
    for topic in ORDER:
        table = (TOPICS / topic / "README.md").read_text().partition("\n## Exercises\n")[2].partition("\n## ")[0]
        for row in re.finditer(r"^\|\s*\D*?0(\d)\D*?\|(.*)\|(.*)\|$", table, re.MULTILINE):
            about[topic, int(row[1])] = Exercise(topic, int(row[1]), row[2].strip(), row[3].strip())
    todo: dict[int, list[Exercise]] = {}
    for chapter in quick.chapters():
        todo[int(chapter[2:])] = [Exercise(chapter, n, e["title"], e["kind"]) for n, e in enumerate(quick.load(chapter), 1)]
    for line in PLAN.read_text().splitlines():
        if line and not line.startswith("#"):
            chapter, topic, *numbers = line.split()
            todo.setdefault(int(chapter[2:]), []).extend(about.pop((topic, int(n))) for n in numbers)
    if about:
        sys.exit(f"Not in {PLAN.name}: {', '.join(f'{t} {n}' for t, n in about)}")
    chapters: list[Chapter] = []
    part = ""
    for line in (BOOK / "SUMMARY.md").read_text().splitlines():
        if line.startswith("# Part"):
            part = line[2:]
            if chapters:
                chapters[-1] = chapters[-1]._replace(ends_part=True)
        elif found := re.match(r"- \[(\d+)\. (.*)\]\((.*)\)", line):
            number = int(found[1])
            chapters.append(Chapter(number, found[2], found[3], part, False, todo.pop(number, [])))
    if todo:
        sys.exit(f"{PLAN.name} names chapters that do not exist: {sorted(todo)}")
    return chapters


def practice(chapter: Chapter, chapters: list[Chapter]) -> str:
    """The last section of a chapter."""
    if chapter.exercises[0].topic.startswith("ch"):
        how = (f"**The nightly job.** {quick.intro(chapter.exercises[0].topic)}\n\n"
               f"{len(chapter.exercises)} quick exercises, one to three minutes each. Start with the first: each one is a piece of "
               "[the same system](ch00-introduction.md#the-system-you-work-on).")
        kind = "Kind"
    else:
        how = ("Do these now, while the chapter is fresh. Click one if you opened the book with `tools/play.py`, "
               f"or check yourself with `./ex ch{chapter.number:02}` in the `exercises` folder "
               "([how it works](ch00-introduction.md#how-to-use-this-book)).")
        kind = "Level"
    lines = [
        "***", "", "## Practice", "",
        how, "",
        f"| Exercise | What you practise | {kind} |", "|----------|-------------------|-------|",
        *(f"| `{e.topic} {e.number}` | {e.about} | {e.level} |" for e in chapter.exercises), "",
    ]
    if chapter.ends_part:
        name = chapter.part.partition(" — ")[0]
        first = next(c.number for c in chapters if c.part == chapter.part and c.exercises)
        if first != chapter.number:
            lines += [f"> **End of {name}.** Did you skip an exercise of Ch. {first}–{chapter.number}? This is a good moment to go back to it.", ""]
    return "\n".join(lines)


def readme_table(chapters: list[Chapter]) -> str:
    lines = ["| After chapter | Do |", "|---------------|----|"]
    for c in chapters:
        if c.exercises:
            if c.exercises[0].topic.startswith("ch"):
                lines.append(f"| {c.number}. {c.title} | {len(c.exercises)} quick ones, in the browser |")
                continue
            topics: dict[str, list[str]] = {}
            for e in c.exercises:
                topics.setdefault(e.topic, []).append(str(e.number))
            lines.append(f"| {c.number}. {c.title} | " + ", ".join(f"`{t}` {' '.join(n)}" for t, n in topics.items()) + " |")
    return "\n".join(lines)


def copies(chapters: list[Chapter]) -> dict[Path, str]:
    """Every file that repeats the plan, as it should be."""
    files = {}
    for c in chapters:
        text = (BOOK / c.file).read_text()
        body = text.partition("\n***\n\n## Practice\n")[0].rstrip()
        if c.exercises:
            body = re.sub(r"\n(\*\*\*|---)$", "", body).rstrip() + "\n\n" + practice(c, chapters)
        files[BOOK / c.file] = body.rstrip() + "\n"
    readme = REPO / "exercises" / "README.md"
    files[readme] = re.sub(
        r"(<!-- plan -->\n).*?(<!-- end of plan -->)", lambda m: m[1] + readme_table(chapters) + "\n" + m[2],
        readme.read_text(), flags=re.DOTALL)
    return files


def page(topic: str, chapters: list[Chapter]) -> str:
    folder = TOPICS / topic
    lesson, _, hints = (folder / "README.md").read_text().partition("\n## Hints\n")
    lesson = re.sub(r"^Run one with `cargo .*\n(?:\S.*\n)*\n?", "", lesson, flags=re.MULTILINE)
    parts = [lesson.rstrip(), ""]
    for file in sorted((folder / "src").glob("ex[0-9][0-9].rs")):
        number = file.stem[2:]
        title, body = task(file.read_text())
        after, following = position(topic, int(number), chapters)
        parts += [f'<div id="{file.stem}"></div>', "", f"## Exercise {number}: {title}", ""]
        parts += [f'<p class="play-when">📖 Do this after <a href="/{after.file[:-3]}.html">Ch. {after.number}: {after.title}</a></p>', "", body, ""]
        parts += [f'<div class="play-exercise" data-topic="{topic}" data-exercise="{file.stem}" {following}></div>', ""]
        for found in re.finditer(
            rf"<details><summary>{number}: (hint \d+)</summary>\n(.*?)\n</details>", hints, re.DOTALL
        ):
            parts += [f'<details class="play-hint" hidden><summary>{found[1].capitalize()}</summary>', found[2], "</details>", ""]
    return "\n".join(parts) + "\n"


def position(topic: str, number: int, chapters: list[Chapter]) -> tuple[Chapter, str]:
    """The chapter an exercise belongs to, and what comes after it, as attributes for the page."""
    for i, chapter in enumerate(chapters):
        for j, e in enumerate(chapter.exercises):
            if (e.topic, e.number) == (topic, number):
                if j + 1 < len(chapter.exercises):
                    then = chapter.exercises[j + 1]
                    return chapter, f'data-next="{then.link.replace(".md", ".html")}" data-label="Next: {then.topic} {then.number}"'
                if i + 1 < len(chapters):
                    book = chapters[i + 1]
                    return chapter, f'data-next="/{book.file[:-3]}.html" data-label="Back to the book: Ch. {book.number}"'
                return chapter, ""
    raise KeyError(topic, number)


def main() -> int:
    chapters = plan()
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp, "src")
        src.mkdir()
        Path(tmp, "book.toml").write_text(BOOK_TOML)
        summary = ["# Summary", "", "[How it works](README.md)", ""]
        intro = [
            "# Exercises", "",
            "Finish a chapter of the book, then do its exercises while it is fresh. You can solve them with what you have read so far.", "",
            "Each topic starts with a short lesson. Write your code in the page: **Check** saves it and runs the tests.", "",
            "Stuck? **💡 Hint** opens one hint at a time, starting with the one that fits your mistake.", "",
            "Your code is saved in `exercises/topics/<topic>/src/`, so you can use your own editor and `./ex` too.", "",
        ]
        for number, topic in enumerate(ORDER, 1):
            text = page(topic, chapters)
            name = text.split("\n", 1)[0].lstrip("# ").split(":")[0]
            Path(src, f"{topic}.md").write_text(text)
            summary.append(f"- [{number}. {name}]({topic}.md)")
        part = ""
        for c in chapters:
            if c.part != part:
                part = c.part
                intro += [f"## {part}", ""]
            intro += [f"### After [Ch. {c.number}: {c.title}](/{c.file[:-3]}.html)", ""]
            intro += [f"- [{e.topic} {e.number}]({e.link}): {e.about} *({e.level})*" for e in c.exercises]
            if not c.exercises:
                own = "\n## Exercises\n" in (BOOK / c.file).read_text()
                intro.append("The exercise is in the chapter itself." if own else "Nothing to do here: read on.")
            intro.append("")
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


def sync(write: bool) -> int:
    old = [path for path, text in copies(plan()).items() if path.read_text() != text]
    for path in old:
        print(f"{'updated' if write else 'out of date'}: {path.relative_to(REPO)}")
        if write:
            path.write_text(copies(plan())[path])
    return 0 if write else len(old)


if __name__ == "__main__":
    sys.exit(sync(write="--write" in sys.argv) if sys.argv[1:] else main())
