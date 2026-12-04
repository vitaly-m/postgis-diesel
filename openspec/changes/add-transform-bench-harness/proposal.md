# Proposal

## Why

EWKB↔Geometry transformation is the hottest path of every diesel PostGIS round-trip, but its CPU and allocation cost is not locally measurable: the transformation traits (`ReadFromSql` / `WriteToSql`) live in a private module (`src/lib.rs:28`), no public byte-level entry point exists, and `PgValue`/`SqliteValue` are only constructible inside a live connection. "Are there CPU hot spots or redundant allocations on the from-DB / to-DB transformation path?" can currently only be answered by guessing, and nothing guards against allocation or CPU regressions.

## What Changes

- New hidden cargo feature `__bench_internals` exposing `src/write_to_read_from_sql.rs` (the two transformation traits) to in-repo benches and tests; the default build and the public API are unchanged.
- New criterion bench `ewkb_transform`: database-free EWKB read/write over a geometry × coordinate-size matrix.
- New criterion bench `geojson_transform` (feature `serde_geojson`): `serde_json` serialize/deserialize cost over the same type set.
- New criterion bench `sqlite_roundtrip` (features `sqlite`, `__bench_internals`): the full diesel `ToSql`→bind and query→`FromSql` path against in-process SQLite `:memory:` — no server, no database file — isolating diesel/rusqlite plumbing cost, including the SQLite write path's intermediate buffer.
- New `tests/alloc_budget_test.rs`: a counting global allocator pins per-operation heap-allocation counts to a normative budget table (immediately-green pins; regression guard).
- New plain-main bench `alloc_dhat`: per-allocation-site attribution via the dhat heap profiler.
- `Cargo.toml`: criterion + dhat dev-dependencies, four `[[bench]]` targets with `required-features`, `[profile.bench] debug = 1`, the `__bench_internals` feature.
- README: a "Benchmarking and profiling" section (offline commands; flamegraph workflow).
- `openspec/changes/add-transform-bench-harness/bench-report.md`, filled during implementation: measured ns/op and allocations/op versus the design's theoretical minima — the findings feed a follow-up optimization decision.

No runtime behavior changes; no public API changes under the existing feature sets.

## Capabilities

### New Capabilities

- `transform-benchmarking`: measurability of the geometry transformation path without a database server — feature-gated internals access, the pure and in-process round-trip benchmark matrices, allocation-budget tests, per-site allocation attribution and the documented workflows around them.

### Modified Capabilities

(none — no existing specifications in `openspec/specs/`)

## Impact

- `Cargo.toml` — one feature, dev-dependencies (`criterion`, `dhat`), bench profile; no dependency-graph addition for published builds.
- `src/lib.rs` — `#[cfg]`-gated module declaration only; `src/write_to_read_from_sql.rs` content unchanged.
- New `benches/` (four files + shared fixtures module), `tests/alloc_budget_test.rs`, one README section.
- Existing tests untouched; the automated gate stays compilation + clippy (DB-backed tests are run by the lead, as in the previous change).
