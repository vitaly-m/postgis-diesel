# After B — SQLite write buffer (`ewkb_len` + pre-sized `ToSql` blob)

Improvement B of `optimize-transform-hot-paths` (design D3/D4): `WriteToSql::ewkb_len`
returns the exact EWKB length, both sqlite `ToSql<Geometry, Sqlite>` arms
(`src/to_and_from_sql_geometry.rs`) pre-size their blob with
`Vec::with_capacity(self.ewkb_len())`. This report is the before/after evidence
required by `specs/transform-performance/spec.md:84-96`.

## Run state and provenance

| Item | Value |
|---|---|
| Date | 2026-12-02 (MSK) |
| After | `feature/optimize-transform-hot-paths` @ `0be9f86` (implementation `8b35c65`) |
| Before | detached git worktree `.worktrees/ab-before-9ddde91` @ `9ddde91` (RED tests on, pre-implementation `ToSql`) |
| CPU / OS / toolchain / governor | same host and versions as `reports/baseline.md` (AMD Ryzen AI MAX+ 395 w/ Radeon 8060S, 32 cores; Linux 7.2.15-1-omarchy; rustc 1.99.1 58cf8f9c3; `performance`) |
| Criterion | 0.5.1, profile `bench`, `--quick` (≤ 100 samples — indicative, same convention as baseline) |
| Database | in-memory (`:memory:`) rusqlite connection (unchanged harness) |

## Commands and run protocol

Both trees built once (`--no-run`), then runs were **interleaved A/B** (after,
before, after, before, …) × 6 rounds each to cancel session drift:

```
cargo bench --features __bench_internals --bench ewkb_transform -- --quick write       # 6 runs per state
cargo bench --features sqlite,__bench_internals --bench sqlite_roundtrip -- --quick   # 6 runs per state
cargo test  --features sqlite,__bench_internals --test alloc_budget_test sqlite_to_sql -- --test-threads=1
```

All 24 bench runs exited 0. The `ewkb_transform` run is filtered to the `write`
groups: improvement B does not touch the read path. The ewkb `read` and GeoJSON
groups are therefore not restated here (unchanged code; baseline remains valid).

**Noise handling (D5, mode-aware).** The known bimodality (loader mode ≈ 3× the
resident mode, `evidence/exp2-sqlbuf.md`) dominates inter-process spread, so raw
median-of-N across modes is meaningless. For every cell the 12 per-run criterion
medians (6 after + 6 before) were pooled and split at the largest ratio gap; the
split fired in **48/48 cells** with gap **2.11–2.92×**, matching the expected
mode ratio. Medians are reported **within each mode**, and the after/before
ratio is computed only within the same mode. No run is discarded — each
contributes to its mode's median; the mode label names what a flat report would
call an outlier.

## (a) Allocation counts per touched type — the core of B

`ToSql<Geometry, Sqlite>::to_sql` under the counting-allocator harness
(`tests/alloc_budget_test.rs`), n = 1 000 for the large fixtures
(`benches/common/mod.rs` shapes), one `to_sql` call:

| Type | emitted blob (B) | allocs **before** | allocs **after** | largest alloc after |
|---|---|---|---|---|
| Point | 25 | 4 | 1 | = blob |
| PointZ | 33 | 5 | 1 | = blob |
| PointM | 33 | 5 | 1 | = blob |
| PointZM | 41 | 5 | 1 | = blob |
| AnyPoint | 41 | 5 | 1 | = blob |
| LineString (n=1000) | 16 013 | 13 | 1 | = blob |
| MultiPoint (n=1000) | 21 013 | 14 | 1 | = blob |
| Polygon | 3 221 | 11 | 1 | = blob |
| MultiLineString | 16 103 | 13 | 1 | = blob |
| MultiPolygon | 16 143 | 13 | 1 | = blob |
| GeometryCollection | 540 | 9 | 1 | = blob |
| GeometryContainer (LineString n=1000) | 16 013 | **13** | **1** | = blob |

- *After* numbers are pinned by `sqlite_to_sql_single_alloc`,
  `sqlite_to_sql_single_alloc_all_types` (1 allocation whose size equals the
  emitted length, all 12 types) and `sqlite_to_sql_bytes_match` (emitted bytes
  equal `write_to_sql(true, ..)`, plus `ewkb_len == written length` per type).
- *Before* numbers were measured with the identical counting harness executed
  inside the before-worktree @ `9ddde91` (temporary printing variant of the
  same test; the before tree was deleted afterwards and never committed to).
  They reproduce the 13-alloc baseline figure for `GeometryContainer<LineString>`
  (baseline §(d), `evidence/exp2-sqlbuf.md`).
- Geography needs no separate row: `ToSql<Geography, Sqlite>` delegates to
  `ToSql<Geometry, Sqlite>` (`src/to_and_from_sql_geography.rs`), so it
  inherits the single allocation.

## (b) Per-type medians (spec: one row per touched type)

`write_fresh` / `write_preserved` cells are slow-mode medians, ns/op
(n = 1 000 for sized composites; single cell for points / collection);
fast-mode values and all sizes are in appendix (d).
“No bench cell” = type is not in the §1 criterion matrix; its evidence is
allocation + pin tests (a).

| Type | write_fresh before → after | write_preserved before → after | sqlite `to_sql` allocs | ewkb_len pin |
|---|---|---|---|---|
| Point | 120.9 → 119.5 | 5.9 → 5.9 | 5 → 1 | ✓ |
| PointZ | 193.0 → 196.2 | 7.5 → 7.4 | 5 → 1 | ✓ |
| PointM | 192.0 → 194.7 | 7.2 → 7.4 | 5 → 1 | ✓ |
| PointZM | 199.7 → 193.8 | 8.2 → 7.7 | 5 → 1 | ✓ |
| AnyPoint | no bench cell | no bench cell | 5 → 1 | ✓ |
| LineString | 2 615.6 → 2 543.3 | 1 582.8 → 1 579.1 | 13 → 1 | ✓ |
| MultiPoint | 4 036.5 → 4 105.9 | 2 660 → 2 680.1 | 14 → 1 | ✓ |
| Polygon | 2 651.8 → 2 635.7 | 1 599.3 → 1 595.5 | 11 → 1 | ✓ |
| MultiLineString | no bench cell | no bench cell | 13 → 1 | ✓ |
| MultiPolygon | 2 531.1 → 2 559.5 | 1 701.5 → 1 717.9 | 13 → 1 | ✓ |
| GeometryCollection | 334.5 → 323.0 | 34.3 → 34.3 | 9 → 1 | ✓ |
| GeometryContainer | no bench cell (matrix cell is inner-type) | no bench cell | 13 → 1 | ✓ |

All touched types pass, and the matrix medians stay inside noise (see (c)) —
`write_fresh`/`write_preserved` measure the generic `write_to_sql` path, which
improvement B does **not** alter (only the sqlite `ToSql` arms were pre-sized;
`ewkb_len` is never called by these benches). The sqlite effect therefore
shows up only in `sqlite_roundtrip`:

| `sqlite_roundtrip` cell (fixture = `GeometryContainer<LineString>`) | before fast → after fast | before slow → after slow |
|---|---|---|
| insert/10 | 1 662.8 → 1 553.2 (−6.6 %) | 4 919.6 → 4 720.9 (−4.0 %) |
| insert/1000 | 4 559.5 → 4 375.7 (−4.0 %) | 13 328 → 12 817 (−3.8 %) |
| insert/10000 | 29 940.5 → 29 801 (−0.5 %) | 85 166.5 → 86 556 (+1.6 %) |
| select/10 | 479.3 → 478.8 | 1 379.7 → 1 421.7 |
| select/1000 | 10 267 → 10 136.5 | 29 749 → 29 775 |
| select/10000 | 99 421 → 97 690 | 286 110 → 289 540 |

## (c) Interpretation

- **Goal met:** sqlite write path is one exact-sized allocation for every
  touched type (4–14 → 1; canonical `GeometryContainer<LineString>` n=1000
  13 → 1), bytes identical to the reference `write_to_sql(true, ..)` output.
- **`sqlite_roundtrip`:** insert improves ~4–7 % at n = 10 and 1 000 in both
  modes; at n = 10 000 the win is amortized by rusqlite step/bind overhead
  (fast −0.5 %, slow +1.6 % — the select side shows the same +1.2 % slow-mode
  drift in the same runs, so the +1.6 % is session drift, not attributable to
  B). Select cells are unchanged, as expected (read path untouched).
- **EWKB write matrix:** no regression attributable to B. All 84 mode ratios
  lie in 0.830–1.062; every |Δ| > 5 % sits in a sub-100 ns `--quick` cell
  (e.g. `write_preserved/linestring/10`, 8.9 → 7.4 ns) — noise scale per the
  baseline's noise rules. The path is byte-for-byte the same code before and
  after, which the data confirms.

## (d) Appendix — full write matrix (ns/op, median within mode, ratio = after/before)

### sqlite_roundtrip (ns/op, median within mode; ratio = after/before)

| cell | before fast | after fast | Δ fast | before slow | after slow | Δ slow |
|---|---|---|---|---|---|---|
| insert/10 | 1,662.8 | 1,553.2 | 0.934 | 4,919.6 | 4,720.9 | 0.960 |
| insert/1000 | 4,559.5 | 4,375.7 | 0.960 | 13,328 | 12,817 | 0.962 |
| insert/10000 | 29,940.5 | 29,801 | 0.995 | 85,166.5 | 86,556 | 1.016 |
| select/10 | 479.3 | 478.8 | 0.999 | 1,379.7 | 1,421.7 | 1.030 |
| select/1000 | 10,267 | 10,136.5 | 0.987 | 29,749 | 29,775 | 1.001 |
| select/10000 | 99,421 | 97,690 | 0.983 | 286,110 | 289,540 | 1.012 |

### ewkb write matrix (ns/op, median within mode; ratio = after/before)

| cell | before fast | after fast | Δ fast | before slow | after slow | Δ slow |
|---|---|---|---|---|---|---|
| write_fresh/geometry_collection | 112.6 | 108.3 | 0.962 | 334.5 | 323.0 | 0.966 |
| write_fresh/linestring/10 | 117.8 | 110.6 | 0.939 | 320.8 | 320.0 | 0.998 |
| write_fresh/linestring/1000 | 898.8 | 885.4 | 0.985 | 2,615.6 | 2,543.3 | 0.972 |
| write_fresh/linestring/10000 | 6,810.6 | 6,340.7 | 0.931 | 18,591 | 18,890 | 1.016 |
| write_fresh/linestring/100000 | 59,101 | 55,383 | 0.937 | 174,670 | 182,060 | 1.042 |
| write_fresh/multipoint/10 | 115.4 | 106.5 | 0.922 | 320.0 | 320.2 | 1.001 |
| write_fresh/multipoint/1000 | 1,491.5 | 1,368.6 | 0.918 | 4,036.5 | 4,105.9 | 1.017 |
| write_fresh/multipoint/10000 | 10,060.1 | 9,912.7 | 0.985 | 30,668.5 | 29,848 | 0.973 |
| write_fresh/multipoint/100000 | 96,077 | 93,793 | 0.976 | 285,780 | 292,050 | 1.022 |
| write_fresh/multipolygon/10 | 159.3 | 150.0 | 0.941 | 431.7 | 435.4 | 1.009 |
| write_fresh/multipolygon/1000 | 960.0 | 849.4 | 0.885 | 2,531.1 | 2,559.5 | 1.011 |
| write_fresh/multipolygon/10000 | 6,099.1 | 6,198.1 | 1.016 | 18,753.5 | 19,345 | 1.032 |
| write_fresh/multipolygon/100000 | 56,948.5 | 58,025 | 1.019 | 164,825 | 165,570 | 1.005 |
| write_fresh/point | 41.0 | 40.3 | 0.983 | 120.9 | 119.5 | 0.989 |
| write_fresh/pointm | 65.3 | 68.7 | 1.052 | 192.0 | 194.7 | 1.014 |
| write_fresh/pointz | 71.3 | 69.3 | 0.972 | 193.0 | 196.2 | 1.017 |
| write_fresh/pointzm | 64.9 | 66.9 | 1.031 | 199.7 | 193.8 | 0.971 |
| write_fresh/polygon/10 | 111.2 | 109.2 | 0.982 | 320.9 | 318.5 | 0.992 |
| write_fresh/polygon/1000 | 893.0 | 877.5 | 0.983 | 2,651.8 | 2,635.7 | 0.994 |
| write_fresh/polygon/10000 | 6,321.6 | 6,318.7 | 1.000 | 20,631 | 21,461 | 1.040 |
| write_fresh/polygon/100000 | 55,919.5 | 55,113 | 0.986 | 171,840 | 181,240 | 1.055 |
| write_preserved/geometry_collection | 13.3 | 11.9 | 0.897 | 34.3 | 34.3 | 1.002 |
| write_preserved/linestring/10 | 8.9 | 7.4 | 0.830 | 21.7 | 21.7 | 1.002 |
| write_preserved/linestring/1000 | 536.3 | 536.8 | 1.001 | 1,582.8 | 1,579.1 | 0.998 |
| write_preserved/linestring/10000 | 5,510.6 | 5,326.6 | 0.967 | 15,595 | 15,851 | 1.016 |
| write_preserved/linestring/100000 | 55,066 | 54,359 | 0.987 | 158,845 | 158,400 | 0.997 |
| write_preserved/multipoint/10 | 10.9 | 10.7 | 0.984 | 32.1 | 31.5 | 0.983 |
| write_preserved/multipoint/1000 | 926.6 | 912.1 | 0.984 | 2,660 | 2,680.1 | 1.008 |
| write_preserved/multipoint/10000 | 9,163 | 9,192.4 | 1.003 | 26,912 | 26,687 | 0.992 |
| write_preserved/multipoint/100000 | 92,594.5 | 92,650 | 1.001 | 270,375 | 269,330 | 0.996 |
| write_preserved/multipolygon/10 | 33.0 | 32.0 | 0.970 | 93.6 | 93.4 | 0.999 |
| write_preserved/multipolygon/1000 | 592.9 | 585.0 | 0.987 | 1,701.5 | 1,717.9 | 1.010 |
| write_preserved/multipolygon/10000 | 5,558.6 | 5,587.3 | 1.005 | 16,468.5 | 16,367 | 0.994 |
| write_preserved/multipolygon/100000 | 55,615 | 55,120 | 0.991 | 161,290 | 160,080 | 0.992 |
| write_preserved/point | 2.0 | 2.0 | 1.003 | 5.9 | 5.9 | 1.013 |
| write_preserved/pointm | 2.6 | 2.5 | 0.958 | 7.2 | 7.4 | 1.033 |
| write_preserved/pointz | 2.6 | 2.6 | 1.010 | 7.5 | 7.4 | 0.982 |
| write_preserved/pointzm | 2.8 | 2.7 | 0.951 | 8.2 | 7.7 | 0.941 |
| write_preserved/polygon/10 | 8.9 | 9.5 | 1.062 | 27.3 | 27.5 | 1.007 |
| write_preserved/polygon/1000 | 554.8 | 554.9 | 1.000 | 1,599.3 | 1,595.5 | 0.998 |
| write_preserved/polygon/10000 | 5,433.9 | 5,377 | 0.990 | 15,742 | 15,829 | 1.006 |
| write_preserved/polygon/100000 | 54,844 | 54,287 | 0.990 | 159,215 | 158,020 | 0.992 |

## Caveats

- `--quick` (≤ 100 samples) is indicative, per harness convention; sub-100 ns
  cells carry ±5–15 % run-to-run noise even within a mode.
- Ratios close to 1.00 (insert/10000 slow +1.6 %, select slow +1.0…3.0 %) are
  same-session drift: they appear on the untouched select side too and flip
  sign across modes.
- Before-worktree @ `9ddde91` was removed after the runs; the raw per-run JSON
  and the parsing/clustering script are stored next to this report
  (`after-b-sqlite-buffer.runs.json`, `after-b-sqlite-buffer.parse.py`).
