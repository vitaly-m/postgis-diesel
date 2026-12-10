# EXP1 (Q1): EWKB coordinate decoding variants — spike report

## Data source (provenance)

- Repository: `postgis-diesel`, base — branch `feature/add-transform-bench-harness`, HEAD `d80cb59fe3101041f94048c3505307b52653aa77`.
- Spike worktree (one-off, removed after the run): `.worktrees/spike-q1-read`; shared `CARGO_TARGET_DIR=.worktrees/spike-shared-target`.
- Toolchain: rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1; `bench` profile (optimized + debuginfo); x86-64, 32 cores.
- Run dates: 2026-11-30 (MSK).
- Criterion: criterion 0.5.1. The harness has no custom `--quick` flag (`benches/*.rs` and the `[[bench]]` sections of the base branch's Cargo.toml were checked), so the config is set in the benchmark code: `measurement_time = 500 ms`, `warm_up_time = 200 ms`, `sample_size = 20`. File: `benches/spike_read.rs` (full diff — `exp1-read.patch`, raw logs — `exp1-read-run2.txt`, `exp1-read-run3.txt`).
- Run: `cargo bench --features __bench_internals --bench spike_read`. 3 runs were made; the first run produced an outlier for V1 (background machine load ~6–7); the report includes the medians of runs 2 and 3 (divergence between them < 3 % for all cells except V2/be, where the spread is up to ~7 %).

## Methodology

The same fixed EWKB buffer: LineString 2D, SRID 4326, coordinates `(i, 2i)`; LE bytes produced by `write_to_sql` itself (as in `benches/common/mod.rs`), BE bytes built by hand with an identical layout. All variants return `Vec<(f64, f64)>` from `Vec::with_capacity(num_points)` — the "point" construction is identical across all variants, the delta reflects only the decoding. The header (1 B endian + 4 B g_type + 4 B SRID) is parsed in every variant. Input and result are wrapped in `black_box`.

- **V0 (current prod):** `Cursor<&[u8]>` + per-scalar `read_f64::<E>` (byteorder ReadBytesExt) — a replica of the hot loop in `src/linestring.rs` / `src/points.rs`.
- **V1 (read_exact):** the same `io::Read`; per coordinate `read_exact` into a stack buffer `[u8; 16]`, then `ByteOrder::read_f64` over subslices. No signature changes.
- **V2 (slice reader):** `EwkbReader { bytes: &[u8], pos }`; one bounds-checked `take(len*16)` for the whole coordinate array, then `chunks_exact(16)` + `ByteOrder::read_f64`. Requires switching to a `&[u8]`-reader in the private trait `ReadFromSql::read_body`.

## Results (median, ns/operation for the whole geometry)

| n | Endian | V0 current | V1 read_exact | V2 slice | V1/V0 | V2/V0 |
|---:|:---:|---:|---:|---:|---:|---:|
| 1 000 | LE | 2 469 | 2 494 | **1 475** | 0.99× | **1.67×** |
| 1 000 | BE | 2 824 | 2 494 | **1 647** | 1.13× | **1.71×** |
| 100 000 | LE | 244 150 | 241 285 | **144 570** | 1.01× | **1.69×** |
| 100 000 | BE | 271 425 | 241 855 | **165 225** | 1.12× | **1.64×** |

Per point (2 coordinates, 16 bytes): V0 ≈ 2.5–2.7 ns/point, V1 ≈ 2.4–2.5, V2 ≈ 1.5–1.7.

Reference cell `prod` (the real `LineString::<Point>::read_from_sql` on the same LE buffer, including `Point` construction and `add_point` with the SRID check): **9 897 ns @ n=1 000** and **973 900 ns @ n=100 000** (~9.8 ns/point). That is, pure coordinate reading is only ~25 % of the production path cost; the rest is Point construction / add_point / dispatch. (The baseline of 28.1 µs fixed in the base harness did not reproduce on these measurements: my prod cell gave ~9.9 µs; the baseline was presumably measured under different load conditions. This does not affect the relative speedups of the variants — all variants and prod were measured in one run.)

## Observations

- **V1 gives no gain on LE** (0.99–1.01×) and only ~1.12× on BE. Importantly: `write_header` in the crate always writes the endian flag as `LITTLE_ENDIAN`, i.e. the actual on-the-wire format is LE, so in practice there is effectively no "free" V1 gain.
- **V2 is consistently faster than V0 by 1.64–1.71×** across all four cells (both LE and BE, both n=1 000 and n=100 000).
- **Allocations:** exactly one in all variants (capacity via `Vec::with_capacity`, push without reallocations). Indirect check — strict linearity in n: V0 LE 2.47 → 244 µs as n grows 100× (×98.9); V2 ×98.0. No quadratic traces of reallocations.
- **Error parity:** the correctness gate in the benchmark itself (n=1 and 1 000, LE and BE) passed in all runs: the decodes of all three variants are bit-identical to each other and to the expected `(i, 2i)`; a truncated buffer (last 8 bytes cut off) yields `std::io::ErrorKind::UnexpectedEof` in all three variants (in V2 — an explicit bounds check in `take`). Parity with prod behavior (truncation → UnexpectedEof) is preserved.

## Recommendation

V1 (the "cheap" one, without a signature change) measurably failed: on the only LE format that actually occurs on the wire its gain is zero, and on BE it is only ~1.12×. The real option is V2: 1.6–1.7× on the pure coordinate-decoding loop with full error-semantics parity and the same number of allocations. However, changing the `ReadFromSql::read_body` signature (from `Reader: io::Read` to a `&[u8]`-reader) is only worth it with a sober end-to-end assessment: the prod path spends ~75 % of its time on `Point`/`add_point` construction, so switching only the decoder to V2 would yield ~10 % end-to-end on the full `read_from_sql` (saving ~1 µs at 1 000 points, ~100 µs at 100 000). Conclusion: **V2 is justified, V1 is not**; when deciding on the trait signature change, the logical next step is to also measure (spike) the cheapening of Point construction, since that is precisely the dominant read cost.
