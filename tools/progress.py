"""Your progress: what you read, what you solved, and what you should do again.

tools/play.py writes every attempt to exercises/my-answers/log.jsonl. This turns that log into
exercises/my-answers/PROGRESS.md, and into the page /progress.html. Git ignores that folder.
What you write under "My notes" in PROGRESS.md is never touched.

    python3 tools/progress.py     write PROGRESS.md again and show it
"""

import html
import json
import re
import threading
import time
from typing import Any

import build_exercises
import quick

MINE = build_exercises.REPO / "exercises" / "my-answers"
LOG = MINE / "log.jsonl"
PAGE = MINE / "PROGRESS.md"
NOTES = "\n## My notes\n"
ICONS = {"done": "✅", "again": "🔁", "started": "🟡", "": "⬜"}
lock = threading.Lock()


def record(**entry: object) -> None:
    """Adds one line to the log, and brings PROGRESS.md up to date."""
    with lock:
        MINE.mkdir(exist_ok=True)
        with LOG.open("a") as log:
            log.write(json.dumps({"time": time.strftime("%Y-%m-%d %H:%M:%S")} | entry) + "\n")
        write()


def events() -> list[dict[str, Any]]:
    if not LOG.exists():
        return []
    lines = LOG.read_text().splitlines()
    return [json.loads(line) for line in lines if line.endswith("}")]


def day(text: str) -> str:
    return time.strftime("%d %b", time.strptime(text, "%Y-%m-%d %H:%M:%S")).lstrip("0")


def exercises(log: list[dict[str, Any]]) -> dict[str, dict[str, Any]]:
    """For each exercise: its state (done, again or started), why, when, and the number of checks."""
    found: dict[str, dict[str, Any]] = {}
    helped: dict[str, str] = {}  # what helped you since the last time you solved it
    for e in log:
        if "exercise" not in e:
            continue
        key, did = e["exercise"], e["did"]
        now = found.setdefault(key, {"state": "started", "why": "", "checks": 0, "when": ""})
        now["when"] = day(e["time"])
        if did == "answer":
            helped[key] = "you opened the answer"
        elif did == "again":
            now |= {"state": "again", "why": "you marked it"}
        elif did == "not again":
            now |= {"state": "done" if now.get("solved") else "started", "why": ""}
        elif did == "check":
            now["checks"] += 1
            if e["result"] == "done":
                why = helped.pop(key, "")
                now |= {"state": "again" if why else "done", "why": why, "solved": True}
            elif "choice" in e and now["state"] != "done":
                helped[key] = "your first guess was wrong"
    return found


def reading(log: list[dict[str, Any]]) -> tuple[dict[str, str], dict[str, str]]:
    """Chapters you read (with the day), and sections to read again (address: title)."""
    read: dict[str, str] = {}
    again: dict[str, str] = {}
    for e in log:
        if "read" in e:
            read[e["read"]] = day(e["time"])
        elif "unread" in e:
            read.pop(e["unread"], None)
        elif "bookmark" in e:
            again[e["bookmark"]] = e["title"]
        elif "unbookmark" in e:
            again.pop(e["unbookmark"], None)
    return read, again


def keys() -> list[tuple[build_exercises.Chapter, list[tuple[build_exercises.Exercise, str]]]]:
    """Every chapter with its exercises and their names in the log."""
    result = []
    for c in build_exercises.plan():
        ids = [e["id"] for e in quick.load(f"ch{c.number:02}")] if c.exercises and c.exercises[0].topic.startswith("ch") else []
        result.append((c, [(e, f"{e.topic} {ids[i]}" if ids else f"{e.topic} {e.number}") for i, e in enumerate(c.exercises)]))
    return result


def overview() -> dict[str, Any]:
    """Everything the pages need."""
    log = events()
    solved, (read, again) = exercises(log), reading(log)
    chapters = []
    for c, todo in keys():
        rows = []
        for e, key in todo:
            state = solved.get(key, {"state": "", "why": "", "checks": 0, "when": ""})
            link = e.link if e.link.startswith("/") else "/exercises/" + e.link.replace(".md", ".html")
            rows.append({"name": f"{e.topic} {e.number}", "title": e.about, "link": link, **state})
        name = f"ch{c.number:02}"
        chapters.append({"name": name, "title": f"{c.number}. {c.title}", "link": f"/{c.file[:-3]}.html", "read": read.get(name, ""), "exercises": rows})
    return {"chapters": chapters, "again": [{"link": k, "title": v} for k, v in again.items()]}


def sections(data: dict[str, Any]) -> tuple[list[dict[str, Any]], str, str]:
    """What to do again, and what comes next (title and link)."""
    again = [x for c in data["chapters"] for x in c["exercises"] if x["state"] == "again"]
    for c in data["chapters"]:
        if not c["read"] and not any(x["state"] for x in c["exercises"]):
            return again, f"Read {c['title']}", c["link"]
        for x in c["exercises"]:
            if x["state"] in ("", "started"):
                return again, f"Exercise {x['name']}: {x['title']}", x["link"]
    return again, "Nothing: you did everything!", "/"


def write() -> str:
    data = overview()
    again, then, _ = sections(data)
    lines = [
        "# My progress", "",
        "Written by `tools/play.py` after everything you do. Your own text under \"My notes\" stays.", "",
        "✅ done · 🔁 do it again · 🟡 started · ⬜ not yet", "",
        f"**Next:** {then}", "", "## Do again", "",
        *(f"- 🔁 `{x['name']}` {x['title']} ({x['why']}, {x['when']})" for x in again),
        *(f"- 🔖 Read again: {x['title']}" for x in data["again"]),
        *([] if again or data["again"] else ["Nothing."]), "",
        "## All chapters", "", "| Chapter | Read | Exercises |", "|---------|------|-----------|",
    ]
    for c in data["chapters"]:
        marks = " ".join(f"{x['name'].removeprefix(c['name']).strip()}{ICONS[x['state']]}" for x in c["exercises"])
        lines.append(f"| {c['title']} | {'✅ ' + c['read'] if c['read'] else '⬜'} | {marks or '–'} |")
    notes = PAGE.read_text().partition(NOTES)[2] if PAGE.exists() else "\n"
    text = "\n".join(lines) + "\n" + NOTES + notes
    MINE.mkdir(exist_ok=True)
    draft = PAGE.with_suffix(".new")
    draft.write_text(text)
    draft.replace(PAGE)
    return text


def page() -> str:
    """The same as a web page, with links."""
    data = overview()
    again, then, link = sections(data)
    esc = html.escape

    def item(x: dict[str, Any], note: str = "") -> str:
        return f'<a href="{esc(x["link"])}" title="{esc(x["title"])}">{ICONS[x["state"]]} {esc(x["name"])} {esc(x["title"])}</a>{esc(note)}'

    redo = [f"<li>{item(x, f' ({x["why"]}, {x["when"]})')}</li>" for x in again]
    redo += [f'<li><a href="{esc(x["link"])}">🔖 Read again: {esc(x["title"])}</a></li>' for x in data["again"]]
    rows = "".join(
        f'<tr><td><a href="{esc(c["link"])}">{esc(c["title"])}</a></td><td>{"✅ " + esc(c["read"]) if c["read"] else "⬜"}</td>'
        f'<td>{"<br>".join(item(x) for x in c["exercises"]) or "–"}</td></tr>'
        for c in data["chapters"])
    notes = PAGE.read_text().partition(NOTES)[2].strip() if PAGE.exists() else ""
    return f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>My progress</title><link rel="stylesheet" href="/quick.css"></head><body class="page">
<header><a href="/index.html">📖 Book</a><strong>My progress</strong><nav id="dots"></nav><a href="/exercises/index.html">All exercises</a></header>
<article><p><strong>Next:</strong> <a href="{esc(link)}">{esc(then)} →</a></p>
<h2>Do again</h2>{f"<ul>{''.join(redo)}</ul>" if redo else "<p>Nothing right now. Exercises come here when you needed the answer, guessed wrong first, or marked them yourself.</p>"}
<h2>All chapters</h2><p>✅ done · 🔁 do it again · 🟡 started · ⬜ not yet</p>
<table><tr><th>Chapter</th><th>Read</th><th>Exercises</th></tr>{rows}</table>
<h2>My notes</h2><pre>{esc(notes) or "(none yet)"}</pre><p>Write them in <code>{esc(re.sub("^.*/exercises/", "exercises/", str(PAGE)))}</code>.</p></article></body></html>"""


if __name__ == "__main__":
    print(write())
