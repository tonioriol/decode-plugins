"""Append this client's explicitly configured projects before starting memory search."""
import json
import os
from pathlib import Path
import sqlite3
import sys


def decode_projects():
    if sys.platform == "darwin":
        base = Path.home() / "Library/Application Support"
    else:
        base = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config")
    storage = base / "Code/User/globalStorage/ultra.decode"
    state = storage / "config/global-state.json"
    if state.is_file():
        yield from json.loads(state.read_bytes()).get("addedProjects", [])
    db = storage / "history.db"
    if db.is_file():
        with sqlite3.connect(db.as_uri() + "?mode=ro", uri=True) as conn:
            for row in conn.execute("SELECT DISTINCT json_extract(record, '$.workspace') FROM tasks "
                                    "WHERE listed=1 AND json_type(record, '$.workspace')='text'"):
                yield row[0]


config, launcher, *args = sys.argv[1:]
projects = set(Path(config).read_text().splitlines())
if "@decode" in projects:
    projects.remove("@decode")
    projects.update(decode_projects())
for project in sorted(p for p in projects if isinstance(p, str) and os.path.isabs(p)):
    args.extend(["--project", project])
os.execv(launcher, [launcher, *args])
