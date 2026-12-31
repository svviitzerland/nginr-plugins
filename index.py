#!/usr/bin/env python3
"""Check index.json: every file it names is the one that was reviewed.

  python3 index.py          download and check all of them
  python3 index.py DIR      print an entry for each .wasm in DIR
"""

import hashlib
import json
import pathlib
import sys
import urllib.request

HOME = "https://github.com/svviitzerland/nginr-plugins"
RELEASES = f"{HOME}/releases/download"


def number(b, i):
    n = shift = 0
    while True:
        n |= (b[i] & 127) << shift
        shift += 7
        i += 1
        if b[i - 1] < 128:
            return n, i


def about(b):
    """The section named `nginr`."""
    assert b[:8] == b"\0asm\1\0\0\0", "not WebAssembly"
    i = 8
    while i < len(b):
        kind = b[i]
        size, i = number(b, i + 1)
        if kind == 0:
            n, j = number(b, i)
            if b[j : j + n] == b"nginr":
                return json.loads(b[j + n : i + size])
        i += size
    raise ValueError("it does not describe itself")


def setup(name):
    """Where its guide is. The folder has to be here, or the link on the website is dead."""
    folder = "ui" if name == "ui" else f"plugins/{name}"
    return f"{HOME}/tree/main/{folder}"


def entry(b, url):
    a = about(b)
    return {
        "name": a["name"],
        "version": a["version"],
        "about": a["about"],
        "hosts": a["hosts"],
        "url": url,
        "sha256": hashlib.sha256(b).hexdigest(),
        "setup": setup(a["name"]),
    }


if len(sys.argv) > 1:
    for f in sorted(pathlib.Path(sys.argv[1]).glob("*.wasm")):
        b = f.read_bytes()
        a = about(b)
        url = f"{RELEASES}/{a['name']}-{a['version']}/{a['name']}.wasm"
        print(json.dumps(entry(b, url), indent=2))
    sys.exit()

plugins = json.load(open("index.json"))["plugins"]
names = [p["name"] for p in plugins]
assert names == sorted(set(names)), "names have to be sorted and may be there only once"
for p in plugins:
    assert p["url"].startswith("https://"), p["name"]
    b = urllib.request.urlopen(p["url"], timeout=60).read()
    want = entry(b, p["url"])
    diff = {k for k in want.keys() | p.keys() if k not in ("repo", "setup") and want.get(k) != p.get(k)}
    assert not diff, f"{p['name']}: {diff} differ from the file"
    assert p["setup"].startswith("https://github.com/"), f"{p['name']}: setup"
    here = p["setup"].removeprefix(f"{HOME}/tree/main/")
    if here != p["setup"]:
        assert pathlib.Path(here, "README.md").is_file(), f"{p['name']}: no guide in {here}"
    else:
        urllib.request.urlopen(p["setup"], timeout=60)
    print("ok", p["name"], p["version"], "reaches", ", ".join(p["hosts"]))
