# After D — Point read `take()` path

Improvement D of `optimize-transform-hot-paths` (design D1/D2 follow-up after A): `read_body` in `src/points.rs` decodes concrete point types (`Point`, `PointZ`, `PointM`, `PointZM`) via a single bounds-checked `take(16 + 8*has_z + 8*has_m)` subslice and `P::from_wire`; `AnyPoint` keeps the legacy runtime-dimension path. This report is the before/after evidence required by `specs/transform-performance/spec.md:84-96` (D5).

## Run state and provenance

| Item | Value |
|---|---|
| Date | 2026-12-04 (MSK) |
| After | `feature/optimize-transform-hot-paths` @ `702072c` (implementation 6.2) |
| Before | `reports/after-a-ewkb-read.md` (after-A medians: 68.5 / 78.1 / 67.0 / 97.7 ns for point/pointz/pointm/pointzm); 0-alloc counts from the same report |
| CPU / OS / toolchain / governor | same host and versions as `reports/after-a-ewkb-read.md` (AMD Ryzen AI MAX+ 395 w/ Radeon 8060S, 32 cores; Linux 7.2.15-1-omarchy; rustc 1.99.1 58cf8f9c3; `performance`) |
| Criterion | 0.5.1, profile `bench`, **`--quick` (≤ 100 samples), 2 full runs** |
| Database | none |

## Commands and run protocol

```
cargo bench --features __bench_internals --bench ewkb_transform -- --quick 'read/point'   # 2 full runs
cargo test  --features __bench_internals --test ewkb_read_parity_test                    # 7/7 green
cargo test  --features __bench_internals --test alloc_budget_test                        # 9/9 green
```

Run 1 and run 2 were independent full runs filtered to the four `read/point*` cells. Reported "after" medians are the median of the two runs' reported medians. No run was discarded.

## (a) Allocation counts

Counts measured with the counting-allocator harness (`tests/alloc_budget_test.rs`):

| Type | fixture | allocs before | allocs after |
|---|---|---|---|
| Point | 1 | 0 | 0 |
| PointZ | 1 | 0 | 0 |
| PointM | 1 | 0 | 0 |
| PointZM | 1 | 0 | 0 |

`read_point_allocations_fit_budget` green.

## (b) Per-type medians — read cells

Median ns/op, two full `--quick` runs:

| Type | n | before (after-A) | after | ratio |
|---|---|---:|---:|---:|
| Point | — | 68.5 | 20.0 | 3.4× |
| PointZ | — | 78.1 | 20.4 | 3.8× |
| PointM | — | 67.0 | 20.5 | 3.3× |
| PointZM | — | 97.7 | 20.5 | 4.8× |

Run values: run 1 20.005 / 20.322 / 20.504 / 20.901 ns; run 2 19.938 / 20.473 / 20.520 / 20.376 ns.

## (c) Byte/round-trip parity

`ewkb_read_parity_test` 7/7 green at `702072c` (includes `decode_scalar_point_parity`, added in 6.1: `Point`/`PointZ`/`PointM`/`PointZM` in LE and BE, with/without SRID; LE fixture via `write_to_sql(true, ..)`, BE hand-encoded). Byte-level write→read round trips for all four point types are covered by the parity test matrix and by `alloc_budget_test` (0 alloc per read).

## Interpretation

- Point reads improve from ~67–98 ns (after-A) to ~20 ns, ratio 3.3×–4.8×, matching the 6.2 handoff (24/20/20/20 ns vs 68.5/78.1/67.0/98.0).
- Allocations stay at 0 for all four point types — no regression.
- Parity check green (7/7); no errors.

## Caveats

- `--quick` (≤ 100 samples) medians are indicative per harness convention.
- Before numbers are after-A medians (same host, different session); ratios are drawn at ≥ 3× margin and are far outside noise.
