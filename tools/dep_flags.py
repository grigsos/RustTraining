"""Prints the rustdoc flags that let snippets use the crates in snippet-deps.

Reads `cargo build --message-format=json`, so it does not depend on where Cargo keeps its files.
"""
import json
import os
import sys
import tomllib

here = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(here, "snippet-deps", "Cargo.toml"), "rb") as f:
    wanted = {name.replace("-", "_") for name in tomllib.load(f)["dependencies"]}

folders, externs = set(), {}
for line in sys.stdin:
    msg = json.loads(line)
    if msg.get("reason") != "compiler-artifact":
        continue
    name = msg["target"]["name"].replace("-", "_")
    for path in msg["filenames"]:
        if path.endswith((".rlib", ".dylib", ".so")):
            folders.add(os.path.dirname(path))
            if name in wanted and path.endswith(".rlib"):
                externs[name] = path

if missing := wanted - externs.keys():
    sys.exit(f"no library found for: {', '.join(sorted(missing))}")
for folder in sorted(folders):
    print(f"-Ldependency={folder}")
for name, path in sorted(externs.items()):
    print(f"--extern={name}={path}")
