# EXP2 (Q2): buffer strategy in SQLite ToSql — fresh Vec vs with_capacity vs borrowed blob

## Provenance

- Repository: `postgis-diesel`, base — branch `feature/add-transform-bench-harness`, HEAD `d80cb59fe3101041f94048c3505307b52653aa77`; spike worktree (one-off, removed): `.worktrees/spike-q2-sqlbuf`.
- Shared `CARGO_TARGET_DIR=.worktrees/spike-shared-target`; resolves to **diesel 2.4.0** (`cargo tree`: `diesel = "2.2"` → latest compatible; the registry also has 2.3.14 — same API shape).
- Toolchain: rustc/cargo 1.99.1 (58cf8f9c3, 2026-10-13), profile `bench` (optimized + debuginfo), x86-64, 32 cores AMD Ryzen AI MAX+ 395.
- Run dates: 2026-12-01 (MSK), `date` = 00:42 MSK.
- Criterion: criterion 0.5.1; `spike_body` cells — `sample_size=100`, `warm_up=500 ms`, `measurement=2 s`; `insert_spike_*` — criterion default (comparable to bench-report `insert/1000` ≈ 13 405 ns); `calib_write_fresh` — default (replica of the harness cell `write_fresh/linestring_1000`, bench-report 3 231 ns).
- Prototype patch: `exp2-sqlbuf.patch` (edits to `src/to_and_from_sql_geometry.rs` — LineString extracted from the macro and given its own sqlite-`ToSql` with four cfg variants of the body; `src/write_to_read_from_sql.rs` — export of `ewkb_len`; three new bench files; dev-dep feature `i-implement-a-third-party-backend-and-opt-into-breaking-changes` — needed for `SqliteBindCollector` in the benches).
- Exact commands:
  - `cargo bench --features sqlite,__bench_internals --bench spike_sqlbuf` (full binary, runs 1–3 → `exp2-transform-run1.txt…run3.txt`);
  - `cargo bench --features sqlite,__bench_internals[,__spike_bN] --bench spike_sqlbuf_insert` (3 runs per variant → `exp2-insert-runs.txt`);
  - `cargo bench --features sqlite,__bench_internals[,__spike_bN] --bench spike_sqlbuf -- spike_body/real_to_sql` (real body per-build → `exp2-real-cell.txt`);
  - `cargo bench --features sqlite,__bench_internals --bench spike_sqlbuf_alloc` (allocation counter).

## Variants

EWKB fixture: `LineString<Point>` 2D, coords `(i, 2i)`, SRID 4326, n = 1 000, `write_to_sql(true, ..)`; actual length **L = 16 013 B = 13 + 16·n** (header `ewkb.rs::write_header`: 1 endian + 4 g_type|SRID + 4 srid; `linestring.rs::write_body`: 4 num_points + 16·n; the pin-assert in the bench passed).

- **B0** — prod: `Vec::new()` → write → `out.set_value(buffer)`.
- **B1** — `Vec::with_capacity(ewkb_len)` → write → `set_value`; cap == len ⇒ `From<Vec<u8>> for SqliteBindValue` (`b.into_boxed_slice()`, diesel 2.4.0, `sqlite/connection/bind_collector.rs:147`) does not do a shrink-realloc.
- **B2** — thread-local reuse buffer + **borrowed** blob in `set_value` (`&'static [u8]` → `BorrowedBinary`), 0 allocations in steady state. Requires unsafe (see verdict below) — spike, deliberately.
- **B3** — sanity: the same reusable buffer + copying into a fresh `Vec` (proves that the lever is capacity reservation, not reuse).

The transform level is measured by BODY replicas in one process (including the `into_boxed_slice` step, as diesel does) plus the `real_to_sql` cell — the actual `ToSql::to_sql` of the active build via the public `BindCollector::push_bound_value` (+1 constant binds-Vec allocation per op). The insert level — a real insert via diesel `:memory:` (the pattern of `benches/sqlite_roundtrip.rs`, insert+DELETE per iteration) in four feature-builds.

## Results

Primary transform medians — runs 1–2 (lower mode); run 3 partially switched to the upper mode (see Calibration).

| Variant | transform ns/op (lower mode, 3 runs) | allocs/op | real_to_sql ns/op (per-build)* | insert µs/op (3 runs) | gain transform vs B0 |
|:---|---:|---:|---:|---:|---:|
| B0 current | **1 025** (1023–1053) | **13** | 1.35 | **5.36** (5.22; 11.68) | 1.00× |
| B1 with_capacity | **837** (820–866) | **1** | 1.65 | **5.34** (3.82; 5.48) | **1.22×** (−18 %) |
| B2 reuse+borrowed | **837** (800–838) | **0** | 1.43 | **4.84** (4.35; 7.46) | 1.22× |
| B3 reuse+copy | 904 (895–904) | 1 | 1.66 | 4.78; 11.86; 11.51 | 1.13× |

\* single `real_to_sql` runs in four separate processes: the spread between processes (±0.3 µs, modes) is comparable to the between-variant differences — these four numbers are NOT cross-comparable with each other (see caveat); within one process (`spike_body` runs 1–2) the order is stable: b1 ≈ b2 < b0 < b3.

Allocations (exact counter, `spike_sqlbuf_alloc`, L=16013): B0 = **13** (binary growth 8→16384 = 12 + 1 shrink-realloc in `into_boxed_slice`), B1 = **1**, B2 = **0**, B3 = **1**, real B0 = 14 (= 13 + binds-Vec of the bench harness). The number 13 is consistent with dhat (12 alloc + shrink) and with the budget formula `ceil(log2 L)+1` (15 — a conservative upper bound, growth starts at 8).

### What is visible and what is not

- **Transform level**: B1 captures the entire gain of B2 (837 vs 837/800–838 ms-mode) at 1 allocation instead of 0; the second allocation/copy that B3 pays is not even enough to catch the B0 replica in the lower mode (904 vs 1025 — B3 is faster than B0: no growth sequence, but there is a 16 KB memcpy).
- **Insert level**: the B0/B1/B2 medians are statistically indistinguishable (5.2–5.4 / 4.8–5.5 µs); the run-to-run spread (±100 %, see Calibration) is larger than the effect itself: the transform part is ≤ 25 % of the insert cost, and mode noise swallows it entirely. **No insert-level gain can be claimed from these data.** The transform gain is real and reproducible; its reflection in the e2e insert in this session drowned in noise (background load 4–6 during the insert runs; the baseline bench-report 13.4 µs is also above all of our values — the machine was less loaded when the baseline was taken).

## Verdict on borrowed output (B2)

**Expressible, but unsafe for reuse — do not adopt.**

Diesel (the version in the build — 2.4.0, `~/.cargo/registry/src/index.crates.io-*/diesel-2.4.0/src/sqlite/connection/bind_collector.rs`) supports a borrowed blob:

```rust
impl<'a> From<&'a [u8]> for SqliteBindValue<'a> {
    fn from(b: &'a [u8]) -> Self {
        Self { inner: SqliteBindValueRef::BorrowedBinary(b) }
    }
}
// and type Buffer = SqliteBindValue<'a>;  (same in 2.3.14: InternalSqliteBindValue::BorrowedBinary)
```

i.e. `out.set_value(&buf[..])` compiles and puts a `BorrowedBinary` into the collector without allocation. However, the collector stores a `Vec<(SqliteBindValueRef<'a>, SqliteType)>` with a lifetime `'a` tied to the collecting query, not to the buffer: for a batch insert (`values(vec![a, b, c])`) several geometries would collect by reference **the very same** thread-local buffer before execute — the second write overwrites the first bind. The compiler forbids this by not letting a `Ref`-guard of a `RefCell` be safely outlived; the spike worked around it with `transmute<&[u8], &'static [u8]>` (marked UNSOUND in the patch). In a single one-row insert (our bench) the bytes matched (gates before and after the loop), but as a production pattern B2 is unacceptable: there is no safe-Rust implementation, and the gain over B1 ≈ 0 (one malloc allocation ~ 0.02–0.1 µs at 1 op).

## Practicality of `ewkb_len` as an exact formula

- The formula is exact and verified by a pin-assert: for 2D points with SRID `13 + 16·n` (1 + 4 + 4 header, 4 point counter, 16n coordinates); the layout is linear in the header counters, exact formulas exist for all composite types.
- For generic `P: PointT` the point size = 16/24/24/32 (2D/Z/M/ZM) — statically known for concrete `Point*`; for `AnyPoint` — a runtime sum over points (also exact).
- **Number of places needing an `ewkb_len` method**: `WriteToSql` implementors in the crate — **8 impl blocks**: 7 composite generic (`linestring.rs`, `multipoint.rs`, `multiline.rs`, `polygon.rs`, `multipolygon.rs`, `geometrycollection.rs`, `geometrycontainer.rs`) + the macro `impl_point_read_write!(Point, PointZ, PointM, PointZM, AnyPoint)` (`points.rs:449`, 5 types) — 13 type families in total. Geography (`to_and_from_sql_geography.rs`) delegates to the Geometry-`ToSql` — needs no separate formulas. Real change: a method `fn ewkb_len(&self, include_srid: bool) -> usize` on `WriteToSql` with a default header and 8 implementations (or a common default via header + `ewkb_body_len`).

## Correctness (byte-identical)

The gate ran in EVERY run of every binary and passed everywhere: the bodies of B1, B2, B3 (replicas) and the real blob stored in SQLite by variants B1/B2/B3 are **bit-identical** to B0's bytes (`write_to_sql(true, ..)`, 16 013 B); `spike_ewkb_len_linestring` == the actual record length; assert on the `13 + 16n` layout. Checked twice on inserts: setup (right after insert) and post-run (after the timed cycle — a trap for a "stale" reused B2 buffer; did not fire).

## Calibration: bimodality (important)

- The harness cell replica `calib_write_fresh/linestring_1000` (criterion default): runs 1–2 — **1.077/1.078 µs**; run 3 — **3.397 ms-mode → 3.40 µs**, which matches the bench-report baseline 3 231 ns. That is, the write path, like the read path (EXP1b), is **bimodal**: lower mode ≈ 1.08 µs, upper ≈ 3.4 µs.
- In run 3 the mode switch happened mid-binary: b0/b1/b2 stayed in the lower one (1.02/0.87/0.84), b3/real/calib — the upper one (2.72/3.60/3.40). That is, the mode is a property of position/state of the long process (malloc arenas/page placement), not of the variant: B0 and B3 have different allocation shapes, yet both "have seen" both 11.5 and 5 µs at the insert level.
- Dropped/counted: full run 1 transform was used in the median (it is also the "cleanest" by CI); no run was dropped entirely — instead, the primary numbers are taken from runs 1–2 (both lower mode, CI ±0.1–0.5 %), run 3 is given as the upper mode. At the insert level nothing was dropped; the honest conclusion — "B0/B1/B2 differences within noise", not "there is no gain at insert".
- Due to this same effect, the `real_to_sql` numbers from four separate processes (1.35/1.65/1.43/1.66) do not rank the variants: each process has its own mode; the variant order is taken from the pairwise single-process replicas.

## Recommendation (section B of the real change)

**Adopt B1** — `Vec::with_capacity(ewkb_len)` + one write + `set_value`:

- allocations per SQLite-ToSql value: **13 → 1** (−92 %), byte churn 2L → L;
- transform-level: **1.22×** (1 025 → 837 ns, lower mode, n=1000; the gain is linear in n and higher in the upper mode, where the growth sequence pays page-faults);
- byte-identical by construction, no unsafe, compatible with any diesel ≥ 2.2 (`From<Vec<u8>>` exists everywhere; `into_boxed_slice` at cap==len is a no-op), works in all flows, including batch inserts.

Do not adopt B2: requires an unsafe workaround of the collector lifetime, breaks batch-collect semantics (buffer aliasing), gain over B1 ≈ 0. Do not adopt B3 (copying is more expensive than reserving). Implementation for the real change: an exact `ewkb_len` as a `WriteToSql` method (8 impl blocks, see above) or `Vec::with_capacity(heuristic over points.len())` with a Z/M adjustment — but the exact formula is preferable (misreserve chance = 0, exactly 1 allocation).

**Allocation budget after the fix** (`tests/alloc_budget_test.rs` table / specs): add a normative row "SQLite `ToSql` Geometry, LineString<P> (n) = **1**" (and a general form "1 allocation of size ewkb_len per value" for all types); the row "write_into_fresh_vec = ceil(log2 L)+1" remains only for a direct `write_to_sql` into a fresh Vec (the public path), the production ToSql path no longer pays it. The insert-level budget is unchanged (internal diesel/sqlite allocations are out of scope).

## Honesty caveats

- The "real vs replica" split: cells b0..b3 in one process are body replicas in the bench crate (LTO disabled, as in EXP1b: same monomorphization, `write_to_sql` is a default trait method); the fidelity anchor `real_to_sql` in the same process: 1.13 µs = b0-replica 1.05 + collector harness — consistent.
- The insert level in this session is a "gray zone": background load 4–6, variant medians indistinguishable; for section B this is not blocking (the decision rests on the transform numbers and the exact allocation count), but the final patch should be run on an idle machine and attached to the insert medians table.
- B2 was measured with deliberate unsafe in the spike code; it is not proposed for the real change.
