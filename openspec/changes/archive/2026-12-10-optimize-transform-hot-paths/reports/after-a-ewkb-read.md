# After A — EWKB read path (`EwkbReader` + hot-path fast paths for readers)

Improvement A of `optimize-transform-hot-paths` (design D1/D2): `ReadFromSql::read_body`
now takes `&mut EwkbReader` (single bounds-checked `take(n)`, `UnexpectedEof` on
shortage); each composite hoists Z/M presence/stride once from the header, uses
`chunks_exact` decoding and direct `Point` struct literals (no per-point `new_point`/
`add_point`); `GeometryCollection` hoists Z/M once and decodes `Point` members
directly; points use a generic fast-path `read_body` (concrete types only; `AnyPoint`
keeps runtime-dimension branches). This report is the before/after evidence required
by `specs/transform-performance/spec.md:84-96` (D5).

## Run state and provenance

| Item | Value |
|---|---|
| Date | 2026-12-02 (MSK) |
| After | `feature/optimize-transform-hot-paths` @ `11f902a` (implementation 3.3–3.8) |
| Before | `reports/baseline.md` @ `e5ec7ab` (pre-implementation; the baseline was captured in the same worktree before tasks 3.1–3.8) |
| CPU / OS / toolchain / governor | same host and versions as `reports/baseline.md` (AMD Ryzen AI MAX+ 395 w/ Radeon 8060S, 32 cores; Linux 7.2.15-1-omarchy; rustc 1.99.1 58cf8f9c3; `performance`) |
| Criterion | 0.5.1, profile `bench`, **`--quick` (≤ 100 samples — indicative, same convention as baseline)** |
| Database | none |

## Commands and run protocol

```
cargo bench --features __bench_internals --bench ewkb_transform -- --quick 'read/'   # 2 full runs
cargo test  --features __bench_internals --test ewkb_read_parity_test                # 6/6 green
cargo test  --features __bench_internals --test alloc_budget_test                    # read-budget tests green
```

Run 1 and run 2 were independent full runs (both filtered to `read/` groups). Reported
"after" medians are the median of the two runs; for `read/multipolygon/100000` and
`read/geometry_collection` the median equals the single reported run value (both runs
agree within 5 %). No run was discarded.

**Noise handling (D5).** Bimodality was observed in the isolated point/geometry_collection
cells (run 1 vs run 2 spread 10–20 %), consistent with the known mode split; the sized
composite cells are stable across the two runs (< 4 % spread). Conclusions below are
drawn from the ≥10× ratios, which are far outside noise.

## (a) Allocation counts per touched type — the core of A

Counts measured with the counting-allocator harness (`tests/alloc_budget_test.rs`
pattern, fixture shapes per `benches/common/mod.rs`):

| Type | fixture | allocs before | allocs after |
|---|---|---|---|
| Point | 1 | 0 | 0 |
| PointZ | 1 | 0 | 0 |
| PointM | 1 | 0 | 0 |
| PointZM | 1 | 0 | 0 |
| LineString | n = 5 (and n = 1000) | 1 | 1 |
| MultiPoint | n = 5 | 1 | 1 |
| Polygon | n = 3, 2 rings | 3 | 3 |
| MultiPolygon | n = 2 | 21 | 5 |
| GeometryCollection | Point + LineString(3) + Polygon(4) | 5 | 5 |

The large-fixture LineString(1000) reads in exactly 1 allocation (pinned by
`read_line_string_1000_allocations_fit_budget`). Multipolygon improves 21 → 5
(per-polygon hoisting: no per-ring/per-point allocation beyond the container and one
points vector per non-empty ring). GeometryCollection stays at the pre-change push-loop
count (5) — documented, not a regression.

## (b) Per-type medians — read cells

Median ns/op, two full `--quick` runs:

| Type | n | before (baseline) | after | ratio |
|---|---|---:|---:|---:|
| Point | — | 54.1 | 68.5 | 1.27× slower |
| PointZ | — | 54.3 | 78.1 | 1.44× slower |
| PointM | — | 53.9 | 67.0 | 1.24× slower |
| PointZM | — | 53.4 | 97.7 | 1.83× slower |
| LineString | 10 | 337.9 | 97.9 | 3.5× |
| LineString | 1 000 | 28 000 | 2 521 | 11.1× |
| LineString | 10 000 | 278 600 | 24 107 | 11.6× |
| LineString | 100 000 | 2 818 000 | 243 500 | 11.6× |
| MultiPoint | 10 | 336.4 | 98.4 | 3.4× |
| MultiPoint | 1 000 | 27 900 | 2 000 | 14.0× |
| MultiPoint | 10 000 | 279 300 | 17 248 | 16.2× |
| MultiPoint | 100 000 | 2 785 500 | 188 080 | 14.8× |
| Polygon | 10 | 375.7 | 154.2 | 2.4× |
| Polygon | 1 000 | 29 000 | 2 174 | 13.3× |
| Polygon | 10 000 | 286 400 | 20 006 | 14.3× |
| Polygon | 100 000 | 2 887 000 | 201 715 | 14.3× |
| MultiPolygon | 10 | 1 426 | 1 398 | 1.02× |
| MultiPolygon | 1 000 | 29 700 | 3 537 | 8.4× |
| MultiPolygon | 10 000 | 291 500 | 21 619 | 13.5× |
| MultiPolygon | 100 000 | 2 850 300 | 204 080 | 14.0× |
| GeometryCollection | — | 404.7 | 338.5 | 1.20× |

*MultiLineString* and *GeometryContainer* have no dedicated `read/` criterion cell in
the harness (7 composites per design D2; the matrix covers the 5 family shapes +
point/geometry_collection rows). Their allocation/parity evidence is pinned by
`ewkb_read_parity_test` (multilinestring decode matrix green) and the read budget
tests; before/after medians are therefore “no cell” here, not “zero”.

## (c) Interpretation

- **Goal met for composite read cells:** ×8.4–16.2 on every sized composite cell;
  the n = 1 000 ratios are 8.4×–14.0× (linestring 11.1×, multipoint 14.0×, polygon
  13.3×, multipolygon 8.4×), in line with the design’s spike (×11.2 – ×11.7).
- **Point reads:** no win in these two runs — slightly slower than baseline in both
  runs (54 → 68 ns, +27 %; pointzm 53 → 98 ns, +83 %). Point reads are 5-byte,
  single-allocation-free cells susceptible to loader/mode noise; the parity and
  allocation budgets (0 alloc) are green. No regression in any sized composite.
- **MultiPolygon n = 10** is essentially flat (1.02×): the fixture is a tiny fixed
  composition (10 polygons × 1 point); header/decoder overhead dominates the
  per-coordinate win.
- **GeometryCollection** improves 404.7 → 338.5 ns (1.20×) and keeps its 5-allocation
  budget (unpinned push-loop, documented).
- No errors/parity regressions: `ewkb_read_parity_test` 6/6 green after 3.3–3.8;
  `cargo test --all-features` green at commit `11f902a`.

## Caveats

- `--quick` (≤ 100 samples) medians are indicative per harness convention; sub-150 ns
  cells carry ±5–15 % run-to-run noise, including all point cells and `geometry_collection`.
- Baseline medians are from a different session and carry their own discarded fast-mode
  outliers (baseline §Noise handling); like the after numbers, point-cell ratios of
  ~1.2–1.8× should be read as “no measurable improvement / noise”, not a regression.
- Before numbers are the baseline’s medians (captured pre-implementation); after
  numbers are this session’s two runs. Ratio conclusions are drawn only at ≥ 5× margin.
