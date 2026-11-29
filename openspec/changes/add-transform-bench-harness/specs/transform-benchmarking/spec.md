# transform-benchmarking — Spec Delta

## Purpose

Define how the geometry transformation path (EWKB and GeoJSON, into and out of the database representation) is benchmarked and allocation-audited without any database server, so CPU hot spots and redundant allocations are measurable locally in seconds and future allocation regressions are caught by budget tests.

## ADDED Requirements

### Requirement: Bench-only transformation access

The crate SHALL expose the private EWKB transformation traits `ReadFromSql` and `WriteToSql` to in-repo bench and test targets under the cargo feature `__bench_internals`. A build without the feature MUST NOT expose them, and no item or runtime behavior visible under the existing feature sets SHALL change.

#### Scenario: Feature opens the traits

- **WHEN** the crate is built with `--features __bench_internals`
- **THEN** `cargo bench --no-run --features __bench_internals` exits 0 and bench targets calling `T::read_from_sql` / `T::write_to_sql` compile

#### Scenario: Default build unchanged

- **WHEN** the crate is built without the feature
- **THEN** `cargo check` exits 0, bench targets declaring `required-features = ["__bench_internals"]` are not built, and the traits are not publicly reachable

### Requirement: Database-free EWKB benchmark matrix

The repository SHALL provide a criterion bench `ewkb_transform` measuring EWKB read and write per the normative matrix below, with no database engine access.

#### Scenario: Normative EWKB matrix

- **WHEN** `cargo bench --features __bench_internals --bench ewkb_transform` runs
- **THEN** the report contains measurement groups for every geometry row and direction below (`P = Point`; fixture bytes generated deterministically from the values):

| Geometry | coordinate sizes n | directions |
|---|---|---|
| Point, PointZ, PointM, PointZM | — | read, write |
| LineString\<P\> | 10 / 1 000 / 10 000 / 100 000 | read, write-fresh-buffer, write-preserved-buffer |
| MultiPoint\<P\> | 10 / 1 000 / 10 000 / 100 000 | same as LineString |
| Polygon\<P\> (1 exterior + 1 interior ring) | 10 / 1 000 / 10 000 / 100 000 split across rings | same as LineString |
| MultiPolygon\<P\> (10 polygons × 1 ring) | 10 / 1 000 / 10 000 / 100 000 split across polygons | same as LineString |
| GeometryCollection\<P\> (Point + LineString + Polygon, fixed) | — | read, write |

#### Scenario: Offline run

- **WHEN** the bench runs with docker stopped and `DATABASE_URL` unset
- **THEN** it exits 0

### Requirement: GeoJSON transformation benchmark

The repository SHALL provide a criterion bench `geojson_transform` (feature `serde_geojson`) measuring `serde_json` serialization and deserialization of geometry values over the same geometry set at coordinate sizes 10 and 1 000, with no database engine access.

#### Scenario: Offline run

- **WHEN** `cargo bench --features serde_geojson --bench geojson_transform -- --quick` runs
- **THEN** it exits 0

### Requirement: In-process Diesel round-trip benchmark

The repository SHALL provide a criterion bench `sqlite_roundtrip` (features `sqlite` and `__bench_internals`) exercising the full diesel serialization (`ToSql` → bind) and deserialization (query → `FromSql`) paths against an in-memory SQLite database (`:memory:`) — no server, no database file — and SHALL assert in setup that a loaded value equals the inserted value.

#### Scenario: Insert and select groups offline

- **WHEN** `cargo bench --features sqlite,__bench_internals --bench sqlite_roundtrip -- --quick` runs
- **THEN** it exits 0 and produces an insert group and a select group for `LineString<Point>` at coordinate sizes 10 / 1 000 / 10 000

### Requirement: Allocation-budget tests

The repository SHALL pin per-operation heap-allocation counts with a counting global allocator in `tests/alloc_budget_test.rs` against the normative budget table below. Budgets are upper bounds pinned from the current implementation (the suite is green on day one of this change), and an operation allocating above its budget SHALL make its test fail.

#### Scenario: Normative EWKB budgets

- **WHEN** the budget tests run
- **THEN** the bounds below are asserted (n = point count, r = ring count, L = final buffer length in bytes, allocations = heap allocation calls attributed to the operation):

| Operation | Max heap allocations |
|---|---|
| read `Point` / `PointZ` / `PointM` / `PointZM` | 0 |
| read `LineString<P>` (n) | 1 |
| read `MultiPoint<P>` (n) | 1 |
| read `Polygon<P>` (n, r) | 1 + r |
| read `MultiPolygon<P>` (n, 10 polygons, r rings total) | 11 + r |
| `write_to_sql` into a buffer reserved to final size | 0 |
| `write_to_sql` into a fresh `Vec<u8>` | ceil(log2 L) + 1 |
| `serde_json::to_string(LineString<P>)`, n = 1 000 | pinned measured constant, bound ≤ 4n + 100 |
| `serde_json::from_str::<LineString<P>>`, n = 1 000 | pinned measured constant, bound ≤ 4n + 100 |

#### Scenario: Serialized run without databases

- **WHEN** `cargo test --features __bench_internals,serde_geojson --test alloc_budget_test -- --test-threads=1` runs
- **THEN** all budget tests pass with no database engine access

### Requirement: Per-site allocation attribution binary

The repository SHALL provide a bench `alloc_dhat` (`harness = false`, plain main) running a fixed transformation workload under the dhat heap profiler and writing a `dhat-*.json` report to the working directory.

#### Scenario: Report produced

- **WHEN** `cargo bench --features __bench_internals --bench alloc_dhat --no-run` builds the binary and the printed `target/release/deps/alloc_dhat-*` executable is run from a scratch directory
- **THEN** the process exits 0 and a `dhat-*.json` file exists in the process's working directory

### Requirement: Documented profiling workflows

The README SHALL document four workflows with exact commands — criterion benches, allocation-budget tests, dhat attribution, CPU flamegraphs — and state required external tools as prerequisites.

#### Scenario: Reproduce from a fresh checkout

- **WHEN** a developer follows the README commands on a fresh worktree (perf/cargo-flamegraph needed only for the flamegraph workflow)
- **THEN** every command except flamegraph capture exits 0 with no database engine access
