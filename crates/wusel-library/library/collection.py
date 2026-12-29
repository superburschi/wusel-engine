#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes which maps of a collection the game may load: su-s4.txt.

    python3 -I library/collection.py [commit]

Only for collections whose publisher said yes (`files` in known-sources.toml).
Asks GitHub for the state of the project at that commit, by default the one in
known-sources.toml, and for its index there. No map is loaded: every line has a
number over place and SHA-256 of a file, and its size. The numbers alone name
no map, and the game compares them with the index it reads. The small picture of
its land is loaded, for its own SHA-256 and size at the end of the line; with
PICTURES=<folder> they are kept there, to look at them.

Before a newer commit goes into known-sources.toml somebody looks at what is
new in it: who added it, whether a text in it says that it must not be passed
on, and whether it belongs to the game itself.
"""

import hashlib
import json
import os
import re
import sys
import tomllib
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import unquote

HERE = Path(__file__).resolve().parent
SOURCE = "su-s4"
# maps whose author or text says something else; by their SHA-256
LEFT_OUT = set()
# those that come with the game in its folder for maps by players
SHIPPED = {l for l in (HERE / "shipped.txt").read_text().splitlines() if not l.startswith("#")}
# those of the games themselves
OFFICIAL = {l.removeprefix("file ") for l in (HERE / "official.txt").read_text().splitlines() if l.startswith("file ")}
HEAD = """\
# Maps of the collection that were checked and may be loaded from it: a number over
# place and hash of each, and its size; then hash and size of the picture of its land.
# Written by collection.py for the state
# {commit}
"""


def load(url):
    request = urllib.request.Request(url, headers={"User-Agent": "collection.py"})
    with urllib.request.urlopen(request, timeout=60) as answer:
        return answer.read()


def ask(url):
    return json.loads(load(url))


def picture(url):
    """Hash and size of a PNG of a sensible size; "" if it is something else."""
    try:
        data = load(url)
    except OSError as e:
        print(f"{url}: {e}")
        return ""
    side = lambda at: int.from_bytes(data[at : at + 4], "big")
    if data[:8] != b"\x89PNG\r\n\x1a\n" or not (0 < side(16) <= 4096 and 0 < side(20) <= 4096 and len(data) <= 8 << 20):
        return ""
    name = hashlib.sha256(data).hexdigest()
    if folder := os.environ.get("PICTURES"):
        (Path(folder) / f"{name}.png").write_bytes(data)
    return f" {name} {len(data)}"


def escaped(text):
    """As `escaped` in src/collections.rs."""
    good = lambda b: 0x21 <= b <= 0x7E and chr(b) not in "\"'<>\\`^{|}#"
    return "".join(chr(b) if good(b) else f"%{b:02X}" for b in text.strip().encode())


def main():
    known = tomllib.loads((HERE / "known-sources.toml").read_text())["source"]
    source = next(s for s in known if s["id"] == SOURCE)
    project, commit = re.fullmatch(r"https://raw\.githubusercontent\.com/([^/]+/[^/]+)/([0-9a-f]{40})/", source["files"]["at"]).groups()
    commit = sys.argv[1] if len(sys.argv) > 1 else commit
    before, index = re.fullmatch(rf"(https://raw\.githubusercontent\.com/{project}/[^/]+/)(.+)", source["index"]).groups()
    tree = ask(f"https://api.github.com/repos/{project}/git/trees/{commit}?recursive=1")
    if tree["truncated"]:
        sys.exit("GitHub did not tell all files")
    sizes = {f["path"]: f["size"] for f in tree["tree"] if f["type"] == "blob"}
    lines, missing = {}, []
    for line in ask(f"https://raw.githubusercontent.com/{project}/{commit}/{index}"):
        url, sha256 = escaped(line["map_url"]), line["map_sha256"].lower()
        place = url.removeprefix(before)
        size = sizes.get(unquote(place))
        if place == url or not size:
            missing.append(line["map_url"])
        elif sha256 not in LEFT_OUT | SHIPPED | OFFICIAL:
            its = escaped(line["preview_url"]).removeprefix(before)
            key = hashlib.sha256(f"{place} {sha256}".encode()).hexdigest()
            lines[f"{key} {size}"] = f"https://raw.githubusercontent.com/{project}/{commit}/{its}" if unquote(its) in sizes else None
    with ThreadPoolExecutor(8) as pool:
        pictures = list(pool.map(lambda url: picture(url) if url else "", lines.values()))
    lines = [line + its for line, its in zip(lines, pictures)]
    (HERE / f"{SOURCE}.txt").write_text(HEAD.format(commit=commit) + "\n".join(sorted(lines)) + "\n")
    print(f"{len(lines)} maps, {pictures.count('')} without a picture, {len(missing)} not found")


if __name__ == "__main__":
    main()
