#!/usr/bin/env python3
"""List declarations missing the full Rust Doc pattern (SQL: line + doc test).

Usage: list_missing_doc_pattern.py <file.rs> [...]

Walks each file, finds `fn st_*` declarations, collects the contiguous `///`
doc block above each (skipping `#[...]` attribute lines), and prints
`<path>:<fn>` when the doc block lacks a `SQL:` line or a `let _expr` doc
test. The full pattern is the wave-2 documentation policy (design D7):
behavior description + `SQL: <name>.` + an executable doc test that only
builds the expression.
"""
import re
import sys


def missing(path):
    with open(path) as fh:
        lines = fh.read().split("\n")
    out = []
    for i, line in enumerate(lines):
        m = re.search(r"^\s*fn (st_[a-z0-9_]+)", line)
        if not m:
            continue
        j = i - 1
        while j >= 0 and lines[j].strip().startswith("#["):
            j -= 1
        doc = []
        while j >= 0 and lines[j].strip().startswith("///"):
            doc.append(lines[j])
            j -= 1
        block = "\n".join(doc)
        if "SQL:" not in block or "let _expr" not in block:
            out.append(m.group(1))
    return out


if __name__ == "__main__":
    for path in sys.argv[1:]:
        for name in missing(path):
            print(f"{path}:{name}")