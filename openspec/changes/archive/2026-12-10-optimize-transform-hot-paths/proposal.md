# Proposal

## Why

The benchmark harness (`add-transform-bench-harness`) and the spike experiments in `evidence/` (EXP1, EXP1b, EXP2, EXP3) measured three concrete hot-path costs: (1) the EWKB read path spends ~57 % of its time in per-point constructor call machinery — eliminating all four identified costs yields ×11.2 on `LineString` reads; (2) the SQLite `to_sql` allocates 13 times per geometry value (fresh `Vec` growth) where exactly 1 allocation is achievable with byte-identical output; (3) GeoJSON serialize/deserialize materializes an intermediate `Vec<Vec<f64>>` (n+1 allocations per geometry) — streaming eliminates ~99 % of those allocations and gives ~2× / ~1.6× speedups with byte-identical output.

## What Changes

- SQLite `ToSql<Geometry>` writes the EWKB blob into `Vec::with_capacity(ewkb_len(self))` instead of a fresh `Vec::new()`: exactly 1 allocation per value (was 13), byte-identical blob output. A crate-internal exact-length API (`ewkb_len`) is added to the `WriteToSql` trait (8 implementation blocks).
- The EWKB read path is rewritten from a `std::io::Cursor`-based, per-scalar reader to a slice-based reader (`&[u8]`, one bounds check per coordinate array, `chunks_exact`), with Z/M stride hoisted to the geometry level and direct `Point` construction inside composite reads (dead per-point SRID check and `new_point` validation machinery removed from the decode loop). Error behavior parity is preserved (truncation → `UnexpectedEof`). Affects `LineString`, `MultiPoint`, `Polygon`, `MultiLineString`, `MultiPolygon`, `GeometryCollection`, `GeometryContainer` and the point macro.
- GeoJSON `Serialize` for the 7 affected types (`Point`, `PointZ`, `MultiPoint`, `LineString`, `MultiLineString`, `Polygon`, `MultiPolygon`) is rewritten to stream coordinates (no intermediate `Vec<Vec<f64>>`), keeping float formatting in serde_json (byte-identical output) and the `check_srid_wgs84!` semantics. GeoJSON `Deserialize` uses streaming visitors that build the point vector directly (no per-coordinate heap vectors).
- After each improvement, a before/after benchmark report is produced under `openspec/changes/optimize-transform-hot-paths/reports/`, covering every geometry type touched by that improvement.
- No public API changes: `Serialize`/`Deserialize` output parity, EWKB wire format, `ToSql`/`FromSql` byte output and error kinds are unchanged. The `ReadFromSql`/`WriteToSql` traits are crate-private (exposed only under the unstable `__bench_internals` feature) and may change shape.
- Out of scope: `AnyPoint` read-path specialization (runtime dimensions; separate follow-up), GeoJSON hand-rolled float writer (rejected by EXP3 — see design), borrowed SQLite output (rejected by EXP2 as unsound).

## Capabilities

### New Capabilities

- `transform-performance`: observable contracts for geometry↔SQL/GeoJSON transformations — byte-identical outputs, error-kind parity, allocation budgets and before/after benchmark reporting.

### Modified Capabilities

- (none — `openspec/specs/` has no archived capabilities yet)

## Impact

- `src/write_to_read_from_sql.rs` (reader trait shape, slice-based reader), `src/points.rs` (point read fast path), `src/linestring.rs`, `src/multipoint.rs`, `src/polygon.rs`, `src/multiline.rs`, `src/multipolygon.rs`, `src/geometrycollection.rs`, `src/geometrycontainer.rs` (read rewrites); `src/to_and_from_sql_geometry.rs` (+`src/to_and_from_sql_geography.rs` delegation check) for the SQLite buffer reservation; `src/geojson.rs` (streaming Serialize/Deserialize).
- Tests: `tests/alloc_budget_test.rs` extension (SQLite 1-allocation budget, read/GeoJSON budgets, byte-equality pins).
- Dependency: benchmark tooling (`benches/`, feature `__bench_internals`) arrived with `feature/add-transform-bench-harness` (PR #52); that branch's commits are included in this branch, so this PR lands both changes together — #52 closed as superseded (see design D6).
- Evidence: `evidence/exp1-read.md`, `evidence/exp1b-readpath.md`, `evidence/exp2-sqlbuf.md`, `evidence/exp3-geojson.md` (+ `.en.md` translations).
