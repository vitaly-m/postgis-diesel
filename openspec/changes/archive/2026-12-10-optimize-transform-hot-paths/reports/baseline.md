# Baseline — transform hot paths (pre-change)

Pre-implementation baseline for `optimize-transform-hot-paths`, captured per
design D5 (`openspec/changes/optimize-transform-hot-paths/design.md:35`) before
any implementation task. Fixture shapes are the normative D5 fixtures
(`benches/common/mod.rs`): coordinates `(i, 2i)`, `SRID = 4326`; Polygon =
2 rings; MultiPolygon = 10 single-ring polygons; GeometryCollection =
Point + LineString(3) + Polygon(4).

## Run state and provenance

| Item | Value |
|---|---|
| Date | 2026-12-02 (MSK) |
| Branch / HEAD | `feature/optimize-transform-hot-paths` @ `e5ec7ab` (incl. merge of `origin/feature/add-transform-bench-harness`) |
| CPU | AMD Ryzen AI MAX+ 395 w/ Radeon 8060S, 32 cores |
| OS / kernel | Linux 7.2.15-1-omarchy |
| Toolchain | rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 (5f94df478 2026-08-27) |
| CPU governor | `performance` |
| Criterion | 0.5.1, profile `bench` (optimized + debuginfo), **`--quick` flag (≤ 100 samples) — indicative numbers, same convention as the harness bench-report** |
| Database | none — `sqlite_roundtrip` uses an in-memory (`:memory:`) rusqlite connection |

## Commands and run protocol

Three full `--quick` runs per criterion group (the task requires ≥ 2; a third
tie-break run was needed — see Noise handling):

```
cargo bench --features __bench_internals --bench ewkb_transform -- --quick        # 3 runs
cargo bench --features serde_geojson --bench geojson_transform -- --quick         # 3 runs
cargo bench --features sqlite,__bench_internals --bench sqlite_roundtrip -- --quick  # 3 runs
```

Reported numbers are the **median across the three runs** per cell (criterion
median of medians). All nine runs exited 0.

**Noise handling (D5).** Bimodality was observed as expected: most noisy cells had
one run land in a fast mode (≈ ⅓ of the other two — the fixture resident after
repeated touching, "loader" mode as in the harness report), but not all outliers
are fast — see the slow rows below. A programmatic recount of the three runs per
cell (`noise_recount.py`, attached to kanban card t_a35fd7b6) flags **36 of 87
cells** whose run spread (max − min across the three runs) exceeds 25 % of the
median-of-3. Discarded outliers, by run number and direction:

- **Run 1, fast mode** (2): `read/point` (20.6 vs 54.1/55.0 ns),
  `write_fresh/point` (51.5 vs 138.8/138.2 ns).
- **Run 1, slow** (1): `read/pointz` (68.2 vs 54.0/54.3 ns, +25.5 % vs median).
- **Run 2, fast mode** (22): `read/{linestring 10³,10⁴; multipoint 10,10³;
  multipolygon 10,10³; polygon 10,10³}`, `write_fresh/{linestring 10³;
  multipoint 10; multipolygon 10; polygon 10,10³}`, `write_preserved/{linestring 10³;
  multipoint 10; multipolygon 10; polygon 10,10³}`, `serialize/multipoint 10³`,
  `deserialize/multipoint 10³`, `insert/1000`, `select/10`.
- **Run 2, slow** (1): `write_fresh/polygon 10⁴` (21 895 vs 17 277/17 580 ns;
  individual deviation +24.5 %, flagged only by the spread criterion: 26.3 %).
- **Run 3, fast mode** (9): `read/{geometry_collection (137.1 vs 412.7/404.7 ns);
  multipolygon 10⁵}`, `serialize/point` (58.0 vs 162.3/168.7 ns),
  `write_fresh/{geometry_collection; polygon 10⁵; multipolygon 10⁵}`,
  `write_preserved/{geometry_collection; polygon 10⁵; multipolygon 10⁵}`.
- **`read/pointm` — anomalous twice**: run 1 slow (68.2 ns) and run 2 fast
  (19.0 ns) against the median 53.9 ns (run 3).

Count: 2 + 1 + 22 + 1 + 9 + 1 = 36. The median-of-3 equals the majority-mode
run in every flagged cell except `read/pointm`, whose median is the middle run
(it is the least reliable cell in this report). The two closest runs of any
cell agree within 25 % with a single exception, `read/pointm` (53.9 vs 68.2 ns
= 26.5 %). All medians are accepted.

## (a) EWKB matrix — criterion medians, ns/op

EWKB read (decode from fixed bytes):

| geometry | n = 10 | n = 1 000 | n = 10 000 | n = 100 000 |
|---|---:|---:|---:|---:|
| point | 54.1 | — | — | — |
| pointz | 54.3 | — | — | — |
| pointm | 53.9 | — | — | — |
| pointzm | 53.4 | — | — | — |
| linestring | 337.9 | 28 000 | 278 600 | 2 818 000 |
| multipoint | 336.4 | 27 900 | 279 300 | 2 785 500 |
| polygon | 375.7 | 29 000 | 286 400 | 2 887 000 |
| multipolygon | 1 426 | 29 700 | 291 500 | 2 850 300 |
| geometry_collection | 404.7 | — | — | — |

EWKB write into a fresh `Vec` (`write_fresh`):

| geometry | n = 10 | n = 1 000 | n = 10 000 | n = 100 000 |
|---|---:|---:|---:|---:|
| point | 138.2 | — | — | — |
| pointz | 193.1 | — | — | — |
| pointm | 195.2 | — | — | — |
| pointzm | 193.8 | — | — | — |
| linestring | 320.1 | 2 644 | 18 105 | 162 760 |
| multipoint | 321.2 | 3 741 | 28 844 | 275 510 |
| polygon | 323.4 | 2 674 | 17 580 | 162 770 |
| multipolygon | 442.4 | 2 669 | 17 481 | 163 350 |
| geometry_collection | 317.5 | — | — | — |

EWKB write into a cleared, capacity-preserving buffer (`write_preserved`):

| geometry | n = 10 | n = 1 000 | n = 10 000 | n = 100 000 |
|---|---:|---:|---:|---:|
| point | 5.7 | — | — | — |
| pointz | 7.2 | — | — | — |
| pointm | 7.4 | — | — | — |
| pointzm | 7.8 | — | — | — |
| linestring | 21.8 | 1 580 | 15 703 | 158 570 |
| multipoint | 31.4 | 2 664 | 26 666 | 270 660 |
| polygon | 27.3 | 1 575 | 15 797 | 158 320 |
| multipolygon | 92.8 | 1 695 | 16 630 | 160 590 |
| geometry_collection | 35.1 | — | — | — |

## (b) GeoJSON — criterion medians, ns/op

| geometry | serialize n = 10 | serialize n = 1 000 | deserialize n = 10 | deserialize n = 1 000 |
|---|---:|---:|---:|---:|
| point | 162.3 | — | 274.6 | — |
| linestring | 1 408 | 194 200 | 1 694 | 154 310 |
| multipoint | 1 403 | 197 310 | 1 670 | 150 530 |
| polygon | 1 469 | 195 840 | 1 881 | 157 290 |
| multipolygon | 2 571 | 197 080 | 4 053 | 179 310 |

## (c) SQLite round-trip — criterion medians, ns/op

| n | insert | select |
|---:|---:|---:|
| 10 | 5 027 | 1 394 |
| 1 000 | 13 355 | 29 836 |
| 10 000 | 86 791 | 287 160 |

## (d) Allocation counts (baseline code)

Re-verified on this tree 2026-12-02: `cargo test --features
serde_geojson,sqlite,__bench_internals --test alloc_budget_test --
--test-threads=1` — **9 passed, 0 failed**. Exact measured counts below were
produced with the same counting-allocator pattern (harness bench-report §c/§d;
the source has not changed between the harness branch and this baseline).

EWKB reads (allocations/op): point/pointz/pointm/pointzm **0**; linestring
**1**; multipoint **1**; polygon (2 rings) **3**; multipolygon (10 × 1 ring)
**21**; geometry_collection **5** (push-loop growth, unpinned).

EWKB writes: into a preserved buffer **0**; into a fresh `Vec` — budget
`ceil(log₂ L) + 1`, measured **5** (L = 93) and **12** (L = 16 013).

GeoJSON (LineString fixture): serialize **13** @ n = 10 / **1 009** @ n = 1 000
(`SERIALIZE_PIN` asserted green); deserialize **20** @ n = 10 / **1 022** @
n = 1 000 (`DESERIALIZE_PIN` asserted green). Theoretical minimum 1 each.

SQLite `ToSql<Geometry, Sqlite>::to_sql` (the `insert` transform path,
`LineString` n = 1 000): **13** allocations per value (evidence
`openspec/changes/optimize-transform-hot-paths/evidence/exp2-sqlbuf.md`, row
B0 current) — the target of improvement B. The `select` side equals the
linestring read count (**1**).

## Caveats

- `--quick` (≤ 100 samples) medians are indicative; treat deltas < ~5 % as
  noise. Improvement reports must compare before/after within the same
  session/mode where possible (D5).
- Cells flagged in Noise handling carry a discarded outlier (fast mode in 33
  cells; slow in `read/pointz`, `write_fresh/polygon 10⁴` and run 1 of
  `read/pointm`); the reported median is the majority mode (the middle run in
  `read/pointm`).
- EWKB internals require the unstable `__bench_internals` feature; GeoJSON
  cells require `serde_geojson`.
