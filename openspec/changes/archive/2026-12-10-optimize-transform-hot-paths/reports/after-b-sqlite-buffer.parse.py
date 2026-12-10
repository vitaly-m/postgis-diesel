#!/usr/bin/env python3
"""Parse criterion --quick logs (r1..r6 per state) into per-cell medians (ns)
with fast/slow mode clustering (known bimodality, D5/exp2)."""
import json
import re
from pathlib import Path

LOG = Path.home() / ".hermes/profiles/developer/cache/scratch/breport"
UNIT_NS = {"ns": 1.0, "us": 1000.0, "µs": 1000.0, "ms": 1e6, "s": 1e9}
BLOCK = re.compile(
    r"(?m)^([A-Za-z0-9_/]+)[ \t]*\n?[ \t]*time:\s*\[([\d.]+) (\S+) ([\d.]+) (\S+) ([\d.]+) (\S+)\]",
)

def parse(path):
    out = {}
    if not path.exists():
        return out
    for m in BLOCK.finditer(path.read_text(errors="replace")):
        bench = m.group(1)
        med = float(m.group(4)) * UNIT_NS[m.group(5)]
        out[bench] = med  # median point estimate
    return out

def median(xs):
    xs = sorted(xs)
    n = len(xs)
    return xs[n // 2] if n % 2 else (xs[n // 2 - 1] + xs[n // 2]) / 2

def main():
    cells = {}  # cell -> state -> [run medians]
    for group in ("ewkb", "sql"):
        for state in ("after", "before"):
            for r in range(1, 7):
                for bench, med in parse(LOG / f"{group}_{state}_r{r}.log").items():
                    cells.setdefault(f"{group}/{bench}", {}).setdefault(state, []).append(med)
    result = {}
    for cell, states in sorted(cells.items()):
        pooled = sorted(states["after"] + states["before"])
        # biggest ratio gap → mode split (expected ~3x per exp2)
        gap, split = 0.0, None
        for i in range(len(pooled) - 1):
            lo, hi = pooled[i], pooled[i + 1]
            if lo > 0 and hi / lo > gap:
                gap, split = hi / lo, i
        thr = pooled[split] * 1.5 if (split is not None and gap >= 2.0) else None
        row = {"runs": {s: [round(x, 3) for x in v] for s, v in states.items()}}
        for state, v in states.items():
            row[f"{state}_median_all"] = round(median(v), 3)
            if thr is not None:
                fast = [x for x in v if x <= thr]
                slow = [x for x in v if x > thr]
                if fast:
                    row[f"{state}_median_fast"] = round(median(fast), 3)
                if slow:
                    row[f"{state}_median_slow"] = round(median(slow), 3)
                row["mode_split_ratio"] = round(gap, 2)
        result[cell] = row
    print(json.dumps(result, indent=1))

if __name__ == "__main__":
    main()
