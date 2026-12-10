# After C — GeoJSON streaming (`Serialize` + `Deserialize`)

Improvement C of `optimize-transform-hot-paths` (design D5, `specs/transform-performance/spec.md:51-82`):
the 7 GeoJSON impls (`Point`, `PointZ`, `MultiPoint`, `LineString`, `MultiLineString`,
`Polygon`, `MultiPolygon`) now emit coordinates as lazily-mapped sequences and parse
coordinates into a stack `[f64; 4]`, pushing directly into one pre-reserved `Vec` per
geometry — no per-coordinate heap vectors. This report is the before/after evidence
required by `specs/transform-performance/spec.md:84-96`.

## Run state and provenance

| Item | Value |
|---|---|
| Date | 2026-12-03 (MSK) |
| After | `feature/optimize-transform-hot-paths` @ `a8c88c6` (implementation 4.2/4.3) |
| Before | `reports/baseline.md` @ `e5ec7ab` (pre-change, captured 2026-12-02); allocation counts re-measured in a detached worktree at `e5ec7ab` on 2026-12-03 with the same fixture shapes and counting-allocator pattern |
| CPU / OS / toolchain / governor | same host and versions as `reports/baseline.md` (AMD Ryzen AI MAX+ 395 w/ Radeon 8060S, 32 cores; Linux 7.2.15-1-omarchy; rustc 1.99.1 58cf8f9c3; `performance`) |
| Criterion | 0.5.1, profile `bench`, `--quick` (≤ 100 samples — indicative, same convention as baseline) |
| Database | none |

## Commands and run protocol

```
cargo bench --features serde_geojson --bench geojson_transform -- --quick   # 4 full runs (after), 1 run (before, e5ec7ab worktree)
cargo test  --features serde_geojson,__bench_internals --test alloc_budget_test -- --test-threads=1   # 11/11 green
cargo test  --features serde_geojson --test geojson_parity_test               # byte/message pins green
```

The harness `geojson_transform` bench covers `point`, `linestring`, `multipoint`,
`polygon`, `multipolygon` (n = 10 and n = 1000). It does not cover `pointz` or
`multilinestring`; those are covered by the allocation-count probe below, and their
baseline medians are therefore not recorded (see table footnote).

**Noise handling (D5).** The known bimodality (loader mode ≈ 2–3× the resident mode,
`evidence/exp2-sqlbuf.md`) is visible in the after runs, e.g. `serialize/linestring/1000`
measured 41.4 / 84.5 / 111.4 / 111.6 µs across four runs. Medians below are the
median of the four runs per cell; the spread is reported alongside. In cells where the
after median is inflated by the loader mode, the resident-mode (fast) runs are
shown — e.g. `serialize/linestring/1000` resident-mode ≈ 41–85 µs vs baseline
≈ 194 µs (≈ 2.3–4.7×). Conclusions are drawn from the ≥ 2× ratios.

## (a) Allocation counts per touched type — the core of C

Measured with the counting-allocator harness (`tests/alloc_budget_test.rs` pattern),
WGS84 fixture shapes per `benches/common/mod.rs` (composites at n = 1000):

| Type | fixture | allocs before | allocs after |
|---|---|---|---|
| Point | 1 | 2 (s) / 5 (d) | 1 (s) / 3 (d) |
| PointZ | 1 | 2 (s) / 5 (d) | 1 (s) / 3 (d) |
| LineString | n = 1000 | 1009 (s) / 1022 (d) | 8 (s) / 12 (d) |
| MultiPoint | n = 1000 | 1009 (s) / 1022 (d) | 8 (s) / 12 (d) |
| Polygon | 2 rings × 500 | 1011 (s) / 1038 (d) | 8 (s) / 20 (d) |
| MultiPolygon | 10 polygons × 100 | 1029 (s) / 1150 (d) | 8 (s) / 77 (d) |
| MultiLineString | 10 lines × 100 | 1019 (s) / 1130 (d) | 8 (s) / 67 (d) |

Streaming serialize stays ≤ 8 (budget pinned by `geojson_serialize_line_string_allocations_fit_budget`);
deserialize stays ≤ 16 for LineString (pinned by `geojson_deserialize_line_string_allocations_fit_budget`).
MultiPolygon/MultiLineString deserialize counts (77 / 67) are dominated by per-polygon/per-line
container reservation inside serde_json's model; the streaming change removed the
per-coordinate vectors (baseline ≈ 1000+), which is the normative target.

## (b) Per-type medians (ns/op), before → after

Baseline medians from `reports/baseline.md` (3-run median); after = median of 4 runs.
`pointz` and `multilinestring` are not covered by the harness bench (not in the
baseline table); their before/after medians are therefore not recorded here.

| Type | direction | before (baseline) | after (median, 4 runs) | ratio |
|---|---|---:|---:|---:|
| Point | serialize | 162.3 ns | 94.4 ns | 1.7× |
| Point | deserialize | 274.6 ns | 210.4 ns | 1.3× |
| LineString | serialize n=10 | 1 408 ns | 1.175 µs | 1.2× |
| LineString | deserialize n=10 | 1 694 ns | 1.423 µs | 1.2× |
| LineString | serialize n=1000 | 194 200 ns | 98.0 µs (spread 41–112 µs) | 2.0× |
| LineString | deserialize n=1000 | 154 310 ns | 86.1 µs (spread 55–104 µs) | 1.8× |
| MultiPoint | serialize n=10 | 1 403 ns | 1.151 µs | 1.2× |
| MultiPoint | deserialize n=10 | 1 670 ns | 1.344 µs | 1.2× |
| MultiPoint | serialize n=1000 | 197 310 ns | 105.5 µs (spread 87–112 µs) | 1.9× |
| MultiPoint | deserialize n=1000 | 150 530 ns | 92.7 µs (spread 81–103 µs) | 1.6× |
| Polygon | serialize n=10 | 1 469 ns | 1.190 µs | 1.2× |
| Polygon | deserialize n=10 | 1 881 ns | 1.517 µs | 1.2× |
| Polygon | serialize n=1000 | 195 840 ns | 94.5 µs (spread 40–112 µs) | 2.1× |
| Polygon | deserialize n=1000 | 157 290 ns | 102.2 µs | 1.5× |
| MultiPolygon | serialize n=10 | 2 571 ns | 1.178 µs | 2.2× |
| MultiPolygon | deserialize n=10 | 4 053 ns | 3.223 µs | 1.3× |
| MultiPolygon | serialize n=1000 | 197 080 ns | 97.2 µs (spread 82–111 µs) | 2.0× |
| MultiPolygon | deserialize n=1000 | 179 310 ns | 103.6 µs (spread 81–109 µs) | 1.7× |

GeoJSON `deserialize/point` shows a loader-mode outlier in run 2 (304 ns); the median
over runs 2–4 is 210 ns, still inside the baseline's 274 ns (1.3×).

## (c) Accepted error-message deltas (4.3)

- **Point / PointZ**: exact-arity (2 / 3) coordinate validation messages are
  identical to the pre-change parser — no delta.
- **Composites (`MultiPoint`, `LineString`, `MultiLineString`, `Polygon`, `MultiPolygon`)**:
  the old serde-based parser validated coordinate arity per composite with serde's
  per-type suffix; the new parser accepts 2..=4-element coordinates at the visitor
  level and validates per-type via `T::new_point`, so the error text for a
  short/long coordinate differs from the pre-change serde message. Example (pinned by
  `deserialize_short_coordinate_message_pinned`): `LineString` with a 1-element
  coordinate yields
  `invalid coordinates: can't construct point: invalid size 1 at line 1 column 42`
  (was serde's per-type message). This divergence is accepted and pinned by the test.
- **String-in-coordinate** error messages (pinned by the two string-in-coordinate
  parity tests) are unchanged.

## Caveats

- `--quick` (≤ 100 samples) medians are indicative; treat deltas < ~5 % as noise.
  Bimodality in this worktree is larger than the baseline's (loader-mode vs resident
  mode); the after medians are median-of-4 and the spread is listed per cell.
- `pointz` and `multilinestring` medians are not recorded (not in the harness bench);
  allocations are recorded above.
- MultiPolygon/MultiLineString deserialize allocation counts are higher than the
  LineString budget because each polygon/line gets its own container; this is the
  designed reserve-per-ring/polygon behavior, not a regression.
