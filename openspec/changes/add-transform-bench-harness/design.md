# Design

## Context

Verified facts about the transformation path (this worktree):

1. Postgres `FromSql` borrows the wire bytes and calls `read_from_sql` — `src/to_and_from_sql_geometry.rs:12-16`.
2. Postgres `ToSql` writes EWKB directly into diesel's `Output<Pg>` — `src/to_and_from_sql_geometry.rs:23-31`. The SQLite `ToSql` instead builds a fresh `let mut buffer = Vec::new()` per value, then binds it — `src/to_and_from_sql_geometry.rs:56` (composite types) and `src/to_and_from_sql_geometry.rs:112` (point types).
3. `read_from_sql` reads every scalar through `std::io::Cursor` + `byteorder` — `src/write_to_read_from_sql.rs:26-44`.
4. Every composite `read_body` pre-reserves capacity from the EWKB header: `src/linestring.rs:98`, `src/multipoint.rs:79`, `src/polygon.rs:143`, `src/multipolygon.rs:121`, `src/multiline.rs:136`. `GeometryCollection` starts empty and pushes per element — `src/geometrycollection.rs:80`.
5. GeoJSON conversions materialize intermediate `Vec`s: `to_geo_coordinates` returns `Vec<Vec<f64>>` built by mapping each point — `src/geojson.rs:174-177`; `from_geo_coordinates` starts from `vec![]` and pushes — `src/geojson.rs:181-187` (same shape for the other composites at `:220-233`, `:266-283`, `:316-323`).
6. The transformation traits are unreachable publicly: `mod write_to_read_from_sql;` is private — `src/lib.rs:28` — and `PgValue`/`SqliteValue` cannot be constructed outside a live connection, so no public byte-level entry point exists.
7. There are no `benches/` and no criterion dev-dependency — `Cargo.toml:21-24`.

## Goals / Non-Goals

**Goals:**
- Measure CPU and allocation cost of the from-DB / to-DB transformation locally, no database server, results in seconds.
- Separate pure transformation cost from diesel/backend plumbing (EWKB bench vs SQLite `:memory:` round-trip).
- Pin allocation counts with normative budget tests (green immediately, regression guard afterwards).
- Produce `bench-report.md`: measured values vs theoretical minima, hypothesis-by-hypothesis verdicts.

**Non-Goals:**
- Optimizing the transformation code (follow-up change decided from the report).
- Live-Postgres integration benchmarking (the Pg plumbing beyond bytes is a borrow plus a direct write — facts 1-2).
- CI performance gates / instruction-count regression tracking; profiling compile time.
- Any public API change.

## Decisions

### D1. Feature-gated internals + `required-features` on bench targets

`Cargo.toml` gains `__bench_internals = []`; `src/lib.rs:28` becomes `#[cfg(feature = "__bench_internals")] #[doc(hidden)] pub mod write_to_read_from_sql;` with the private declaration kept under `#[cfg(not(feature = "__bench_internals"))]`. Bench/test targets declare `required-features`, so default builds skip them. Alternatives rejected: public `to_ewkb`/`from_ewkb` API (permanent surface area); making `ewkb` public too (the traits suffice); SQLite-only harness (cannot isolate pure transformation or the Pg write shape). The `__` prefix marks the feature unstable — not a semver contract.

### D2. Two measurement layers: pure transformation vs in-process round-trip

`ewkb_transform` measures exactly what Pg `FromSql`/`ToSql` do around the wire (facts 1-2): read from `&[u8]`, write into a caller-owned `Vec<u8>` — fresh and pre-reserved variants. `sqlite_roundtrip` measures the same user operations through diesel + rusqlite on `:memory:`; per-size differences vs the pure bench equal the SQLite plumbing (fact 2's intermediate buffer included). Alternatives rejected: mocking `SqliteValue` (no constructor), real Postgres write-path plumbing (Non-Goal).

### D3. Allocation budgets: counting allocator + structural bounds, pinned green

The budget file installs a counting `#[global_allocator]` wrapping `System` (AtomicUsize counter, reset per test) and asserts allocations ≤ budget per operation. Bounds are structural: reads allocate exactly the vectors pre-reserved from the header (fact 4 → 1 per array level, Polygon 1+r, MultiPolygon 11+r); writes into a reserved buffer allocate 0; a fresh `Vec<u8>` grows by doubling → ceil(log2 L)+1; GeoJSON rows are linear-bound pins because the current implementation materializes per-coordinate vectors (fact 5) — the linear shape itself is a report finding, not a hidden norm. Tests run `--test-threads=1` (process-wide counter) and are green immediately: pins, not targets. Theoretical minima for the GeoJSON/pinned rows live in the report table. Alternatives rejected: aspirational budgets (would ship red tests); criterion-based allocation sampling (not exact, not assertable).

### D4. dhat binary separate from criterion benches

A profiling allocator skews timings, so attribution goes into `alloc_dhat` (plain main): fixed workloads (read/write per type at n = 1 000) under `dhat::Profiler`, writing `dhat-heap.json`. The viewer is DHAT's HTML+JS viewer (`dh_view.html`) — no binary to install: open https://nnethercote.github.io/dh_view/dh_view.html (loads the JSON client-side, nothing is uploaded) or the copy from the valgrind source. Alternatives rejected: dhat inside criterion benches (skewed ns); heaptrack (needs a system install — documented as an optional alternative in the README instead).

### D5. Fixtures: deterministic, no new runtime dependencies

Coordinates are arithmetic ((x_i, y_i) = (i, 2i)); EWKB fixtures are produced with `write_to_sql` itself (round-trip correctness of that pair is already pinned by `src/write_to_read_from_sql.rs` unit tests). Shared constructors live in `benches/common/mod.rs`; the budget tests build small inputs inline so `tests/` never depends on `benches/`.

### D6. Profiling workflows documented, not scripted

README commands: criterion quick runs, budget tests, the two-step dhat run (`cargo bench --features __bench_internals --bench alloc_dhat --no-run`, then launching the printed `target/release/deps/alloc_dhat-*` binary from a scratch directory so the `dhat-*.json` lands in the process's cwd), and `CARGO_PROFILE_RELEASE_DEBUG=1 cargo flamegraph --features __bench_internals --bench ewkb_transform -- --profile-time 10` (samply noted as alternative). `perf`, `cargo-flamegraph`, `samply` are prerequisites, not part of the change (tool `cargo-flamegraph` = crate `flamegraph`, installed via `cargo install flamegraph`, invoked as `cargo flamegraph`); the dhat viewer requires no install (see D4).

## Hypotheses to verify (measured by this change, verdicts land in bench-report.md)

| # | Hypothesis | Code anchor | Verified by |
|---|---|---|---|
| H1 | The SQLite `to_sql` intermediate `Vec::new()` costs ceil(log2 L)+1 allocations per value plus growth-copy CPU versus the direct-write Pg path | `src/to_and_from_sql_geometry.rs:56`, `src/to_and_from_sql_geometry.rs:112` | sqlite_roundtrip insert vs ewkb write-fresh; alloc budgets; dhat sites |
| H2 | GeoJSON serialization materializes a vector per coordinate (~n allocations) and deserialization grows unpinned vectors (~log n reallocs) | `src/geojson.rs:174-177`, `src/geojson.rs:181-187` | geojson_transform scaling; pinned GeoJSON budgets; dhat sites |
| H3 | Per-scalar `Cursor`+`byteorder` reads dominate EWKB read CPU, with cost linear in coordinate count up to 10⁵ | `src/write_to_read_from_sql.rs:26-44` | ewkb_transform size-scaling curve |
| H4 | EWKB reads are already allocation-minimal (one vector pre-reserved per array level; zero for points) | `src/linestring.rs:98`, `src/polygon.rs:143`, `src/geometrycollection.rs:80` | alloc budgets (H4 expected green; GeometryCollection growth visible as its push loop) |

## Risks / Trade-offs

- Budget pins codify current waste (GeoJSON linear pins) → pins are declared upper bounds; the report table keeps the theoretical minimum visible; the optimization change tightens them.
- `--all-features` now builds bench targets (compile time) → benches are small; criterion/dhat stay dev-only dependencies.
- `--quick` criterion numbers are indicative → the report states the flag used; deeper runs are the same command without `--quick`.
- `sqlite_roundtrip` includes rusqlite statement-step cost → interpreted as plumbing, per D2.
- Vec growth assumes std doubling (budget formula ceil(log2 L)+1) → if std strategy changes, budgets move — that is the guard working.

## Open Questions

(none blocking implementation)
