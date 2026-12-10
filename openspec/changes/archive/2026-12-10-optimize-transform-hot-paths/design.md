# Design

## Context

Measured baseline (see `proposal.md` — Why; raw data in `evidence/`):

- EWKB read of `LineString<Point>` n=1000: 28.3 µs. Component attribution (EXP1b): coordinate decode 25 %, per-point `new_point`/generic `read_body` call machinery with Result conversion 57 %, dead per-point SRID check in `add_point` 6 %, Z/M header flag re-tests 2 %, raw byte reads 9 %. All four fixes combined: ×11.2 (n=1000) / ×11.7 (n=100 000), individually only 1.34–1.52×.
- SQLite `ToSql` builds `let mut buffer = Vec::new()` (`src/to_and_from_sql_geometry.rs:56`) → 13 allocations and ~2× byte churn for a 16 KB blob. Borrowed diesel output (`From<&[u8]> for SqliteBindValue`) is expressible but the bind collector aliases one buffer across batch binds → unsound for a reusable buffer (EXP2).
- GeoJSON `Serialize` for 7 impls calls `to_geo_coordinates()` materializing `Vec<Vec<f64>>` (n+1 allocations; 1009 allocs/op at n=1000). Streaming `serialize_seq` (C1): ×2.0, 8 allocs, byte-identical. Hand writers: ryu is ×0.79 (slower than prod) because serde_json 1.0.154 formats floats via zmij; a zmij-based writer is ×1.94 with 0–1 allocs but re-implements framing (EXP3).
- Measurement is bimodal on this class of workload (~28 µs vs ~10–12 µs modes depending on allocator state in a long bench process); ratios are stable in both modes.

Constraints: public API must not change; `WriteToSql`/`ReadFromSql` are crate-private (public only under the unstable `__bench_internals` feature) and may be reshaped; `Point`/`LineString` inner fields are `pub` (EXP1b built the fast path from outside the macro without visibility changes).

## Goals / Non-Goals

**Goals:**
- Capture the measured wins in the order B (SQLite buffer) → A (EWKB read) → C (GeoJSON streaming), each shipped with a before/after report per touched geometry type.
- Byte-identical outputs and error-kind parity everywhere; where serde *message text* (not kind) can drift, pin the observed behavior by test and document it.

**Non-Goals:**
- `AnyPoint` read fast path (runtime dimensions — mechanical migration only, specialization is a follow-up).
- GeoJSON hand-rolled float writer; PostgreSQL write path (already writes into `out` directly); read-side SQLite `FromSql` plumbing (already zero-copy over the blob).
- Reducing the *number of criterion fixtures*; the harness matrix stays as is.

## Decisions

**D1 — Slice-based reader replaces `Cursor` (read path).** New internal `EwkbReader<'a> { bytes: &'a [u8], pos: usize }` with `take(n)` performing one bounds check; coordinate arrays decoded via `chunks_exact(stride)` + `byteorder::ByteOrder::read_f64` on subslices; short reads return `io::Error` of `ErrorKind::UnexpectedEof`. The private `ReadFromSql::read_body` signature changes from `Reader: io::Read` to this reader. Rejected: keeping `io::Read` and only batching `read_exact` into a stack buffer (EXP1 V1: no gain on little-endian, the only endianness we emit).

**D2 — Geometry-level hoisting and direct point construction.** Z/M presence and stride are computed once from the header in each composite `read_body` (no per-point flag tests); points are constructed with struct literals (`Point { x, y, srid }` — fields are `pub`) instead of `new_point` validation; the dead per-point SRID equality check (`add_point`) is replaced by a single assert against the header SRID. Wire values already validated at the read layer: `f64::from_bits` cannot fail, so the old `Result` machinery carried only truncation errors, which the bounds-checked reader still reports with the same kind.

**D3 — `ewkb_len` as a required `WriteToSql` method (SQLite buffer).** `fn ewkb_len(&self) -> usize` returns the exact EWKB byte length (header + body) for `include_srid == true`; `Vec::with_capacity(self.ewkb_len())` in both SQLite `ToSql` macro arms. 8 implementation blocks (7 composites + point macro covering 5 point types; geography delegates to `GeometryContainer`). A pin test asserts `ewkb_len` equals `write_to_sql` output length per type, so a formula drift fails loudly. Rejected: thread-local reusable buffer + `&[u8]` borrow (unsound with batch bind aliasing — EXP2); reuse + copy (×1.13, still 1 alloc + memcpy).

**D4 — GeoJSON: stream through serde, never re-implement float formatting.** Serialize: `serialize_struct` + `serialize_field("coordinates", &seq)` with lazily mapped coordinate sequences (C1), so serde_json (zmij) still formats floats — zero drift risk against `Display`/ryu differences; `check_srid_wgs84!` stays first in every impl. Generic point types (`T: PointT`) get a crate-internal coordinate-sequence emitter (fixed-arity stack arrays: 2/3/4 components) instead of `to_geo_coordinates()`. `GeoJsonGeometry::to_geo_coordinates` and its sibling `from_geo_coordinates` are removed by this change: after both directions stream, neither had a production caller (the only call sites left were the recursive ones between the trait's own impls), and the pre-change "public surface" framing was wrong — the `geojson` module is private and the trait was never reachable from outside. The trait itself stays as a marker: it backs the `T: GeoJsonGeometry<f64>` deserialize bounds on the composite `Deserialize` impls and on `GeometryContainer`/`Feature`/`FeatureCollection` (`src/types.rs:364-374`, `:415-423`, `:429-437`); the bounds are pinned by compile-time and round-trip tests in `tests/geojson_parity_test.rs`. Deserialize: manual `Visitor`s that parse each coordinate into a stack `[f64; N]` and push directly into the pre-reserved point vector (EXP3 D1: ×1.6, 8 allocs). Pinned: string-in-coordinate error message is identical; short-coordinate message text may differ from serde's (documented, asserted by test).

**D5 — Benchmark methodology for before/after reports.** Every report states the exact criterion command, sample config and run count; numbers are medians of at least 2 consistent full runs, outliers (loader noise) discarded and named; bimodality is expected, so conclusions are drawn from before/after ratios measured in the same session where possible. Reports live in `reports/` of this change; `reports/baseline.md` is captured before any implementation task.

**D6 — Bench harness bundled with this PR.** `benches/`, `tests/alloc_budget_test.rs` and feature `__bench_internals` originally existed only on `feature/add-transform-bench-harness` (PR #52). The original plan stacked this branch on that branch and merged #52 first; final decision: close #52 as superseded — its 16 commits (head `d80cb59`) are ancestors of this branch, the harness files there are identical, so merging this PR lands both changes (`add-transform-bench-harness` + `optimize-transform-hot-paths`) together.

**D7 — Improvement order B → A → C.** B is the smallest, lowest-risk and independently mergeable; A carries the big CPU win but the widest blast radius; C is independent of both. Within A: LineString first (validated by spike), then remaining composites per task.

## Risks / Trade-offs

- [Direct struct construction bypasses `new_point` validation] → only reachable values from the wire are constructed (finite f64 bits, header SRID); `new_point` stays for public constructors; property: decoded values are asserted equal to the old path in parity tests over the full dimension matrix.
- [`ewkb_len` formula drifts from actual writer output] → per-type pin test (`ewkb_len == write length`) runs in CI; failure mode is over/under-allocation only, never wrong bytes (writer still defines the output).
- [GeoJSON error text drift for malformed input] → the two pinned message cases are covered by tests; other message changes are accepted (kind parity only) and listed in the after-C report.
- [Streaming serialize for generic `T: PointT` needs a new internal trait method] → additive internal API; if a point type's arity is wrong the byte-identity test fails immediately (fixtures cover Point/PointZ/PointM/PointZM in composites).
- [Bimodal machine noise corrupts reports] → methodology D5 (≥2 runs, ratios in-session, outlier disclosure).
- [Read-path signature change touches every `read_body`] → mechanical migration compiled as its own Preparation task before any behavior task (task 3.1), so behavioral diffs stay reviewable.
