# EXP1b (Q1 follow-up): where production EWKB read time goes and what fixes it

## Data source (provenance)

- Repository: `postgis-diesel`, base — branch `feature/add-transform-bench-harness`, HEAD `d80cb59fe3101041f94048c3505307b52653aa77`.
- Spike worktree (one-off, removed after the runs): `.worktrees/spike-q1b-readpath`; shared `CARGO_TARGET_DIR=.worktrees/spike-shared-target`.
- Toolchain: rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1; `bench` profile (optimized + debuginfo, LTO disabled); x86-64, 32 cores (AMD Ryzen AI MAX+ 395).
- Run dates: 2026-11-30 (MSK).
- Criterion: criterion 0.5.1. No `--quick` flag in the harness (verified in the base branch's `benches/*.rs` and `[[bench]]`) — the config is set in the benchmark code: `measurement_time = 500 ms`, `warm_up_time = 200 ms`, `sample_size = 20` (as in EXP1); calibration cells overridden to the criterion-default equivalent (`sample_size 100`, `measurement 5 s`, `warm-up 500 ms`).
- Files: `benches/spike_readpath.rs` (full diff — `exp1b-readpath.patch`); raw logs — `exp1b-readpath-run1.txt … run4.txt`, `exp1b-readpath-calib-alone.txt`.
- Exact run commands:
  - `cargo bench --features __bench_internals --bench spike_readpath` (full binary, runs 1–4);
  - `cargo bench --features __bench_internals --bench spike_readpath -- calib_read` (calibration cells only).
- Prototype path: no `src/` edit was needed — the fields `Point { x, y, srid }` and `LineString { points, srid }` are declared `pub`, so variants A3/A4 are implemented in the bench crate semantically identical to a "crate-internal prototype" (same monomorphization context: `read_from_sql` is a default trait method, statically linked).

## Variants

All read the same fixed LE EWKB (LineString 2D, SRID 4326, coordinates `(i, 2i)`, bytes from `write_to_sql`; BE fixture — by hand, identical layout) into a real `LineString<Point>`; `Vec` capacity comes from the u32 counter (`with_capacity`); input/result in `black_box`.

- **A0** — prod as is: `LineString::<Point>::read_from_sql`.
- **A1** — slice decoder (EwkbReader from EXP1 V2: one bounds-checked `take` for the whole coordinate array + `chunks_exact(16)` + `ByteOrder::read_f64`), the rest of the prod structure preserved verbatim: per-point Z/M flag tests over `header.g_type`, `Point::new_point`, `add_point` (the bulk-take fixtures are 2D-only, which is correct for this bench).
- **A2** — A1 + Z/M flags and stride computed once before the loop; `new_point`/`add_point` kept.
- **A3** — A2 + the dead per-point SRID check in `add_point` removed: `Vec<Point>` is assembled in the loop, `LineString` is constructed directly; the impossible mismatch is kept as a single O(1)-`assert`.
- **A4** — A3 + `new_point` validation skipped: `Point { x, y, srid }` directly.

BE sanity: A0 and A4 only.

## Results (medians, ns/op for the whole geometry)

Primary numbers — run 1 (load average 2.2, the narrowest CIs); in parentheses — the median spread across runs 1/3/4 (run 2 dropped as degraded by background load 4–6: CIs an order of magnitude wider, see below).

| n | Variant | ns/op (LE) | vs A0 | ns/op (BE) | vs A0 |
|---:|:---|---:|---:|---:|---:|
| 1 000 | A0 prod | **28 304** (28 319–28 996) | 1.00× | **29 202** (29.14–29.58 µs) | 1.00× |
| 1 000 | A1 slice-decode | 21 137 (20.59–21.14 µs) | 1.34× | — | — |
| 1 000 | A2 +hoist Z/M | 20 522 (19.92–20.52 µs) | 1.38× | — | — |
| 1 000 | A3 w/o add_point | 18 732 (18.70–19.39 µs) | 1.51× | — | — |
| 1 000 | A4 w/o new_point | **2 517** (2.50–2.52 µs) | **11.2×** | **2 530** (2.50–2.53 µs) | 11.5× |
| 100 000 | A0 prod | **2 835 000** (2.82–2.84 ms) | 1.00× | **2 901 000** (2.90–2.94 ms) | 1.00× |
| 100 000 | A1 slice-decode | 2 107 200 (2.04–2.11 ms) | 1.35× | — | — |
| 100 000 | A2 +hoist Z/M | 2 044 900 (1.98–2.05 ms) | 1.39× | — | — |
| 100 000 | A3 w/o add_point | 1 866 200 (1.85–1.93 ms) | 1.52× | — | — |
| 100 000 | A4 w/o new_point | **242 060** (241–245 µs) | **11.7×** | **243 010** (243–250 µs) | 11.9× |

BE ≈ LE at both ends (A0: +3 %, A4: <+1 %) — byteswap is not a factor.

## Component attribution (deltas, ns/point, n=1 000)

| Step | Δ ns/point | Share of A0 cost (28.3) | What it is |
|:---|---:|---:|:---|
| A0 → A1 | −7.2 | 25 % | replacing Cursor+byteorder per-scalar reading with a slice decoder (one bounds-check per array + chunks_exact) |
| A1 → A2 | −0.6 | 2 % | hoisting Z/M flag tests and stride out of the per-point loop |
| A2 → A3 | −1.8 | 6 % | eliminating the dead per-point SRID check in `add_point` (+`unwrap`) |
| A3 → A4 | −16.2 | 57 % | eliminating the per-point `new_point` pipeline (Result chain, `?`-conversion into io::Error, construction) |
| A4 remainder | 2.5 | 9 % | pure byte reading (≈ EXP1 V2 = 1.5 ns/pt. + header + push of 24-B points) |

Mechanistic confirmation (`nm` on the bench binary): `points::read_body::<LittleEndian, Cursor<&[u8]>, Point>` — **a separate non-inlined function (0x180 bytes)**, `<Point as PointT>::new_point` — a separate exported symbol; that is, the prod hot loop makes a real `read_body` call for every point (with its own Result machinery and `?`-conversion `PointConstructorError → io::Error`), not an inlined initialization. That is exactly "the very 75 %" EXP1 observed as "Point construction", not the byte reading itself (the decode is 25 %, matching EXP1 exactly).

Honesty caveat: A1–A3 call the library `new_point`/`add_point` from the bench crate as external (non-inlined, LTO disabled) calls, so the individual A1–A3 deltas are "upper" estimates for the specific components; but the end-to-end total A0 → A4 (28.3 → 2.5 µs, ×11.2) is measured entirely within one process and is achievable in-crate: in a real patch the point construction is a struct literal in the same crate, inlined the same way as in A4.

## Calibration: resolving 28.1 µs (bench-report) vs 9.9 µs (EXP1)

In the same bench binary — cells `calib_read/linestring_1000` and `calib_read/linestring_100000`, replicating the read cell of `benches/ewkb_transform.rs` verbatim (the same closure construction with `black_box`, the same bytes from `ewkb_bytes(&common::line_string(n))`), with a criterion-default-equivalent config (100 samples, 5 s, 500 ms warm-up). Commands: `cargo bench --features __bench_internals --bench spike_readpath` (full binary) and the same with filter `-- calib_read` (isolation).

| Run (load) | A0/1000 | calib_read/1000 | calib_read/100000 |
|:---|---:|---:|---:|
| run1, full (load 2.2) | 28.30 µs | 28.87 µs | 2.886 ms |
| run2, full (load 4–6) | 28.33 µs | 11.90 µs | 1.62 ms |
| run3, full (load 6.3) | 28.99 µs | 28.47 µs | 2.824 ms |
| run4, full (load 4.6) | 28.32 µs | 19.21 µs | 1.43 ms |
| calib isolated | — | 14.30 µs | 2.80 ms |

Calibration conclusions:

1. **The 28.1 µs baseline reproduces**: A0 gave 28.3–29.0 µs in all four runs (CI ±0.1 %), the harness replica `calib_read` — 28.5–28.9 µs and 2.82–2.89 ms in runs 1 and 3; this matches the bench-report (28 109 ns and 2 785 800 ns) within ~3 %.
2. **~9.9–19 µs in EXP1 is not an error, but the lower mode of the same code**: the identical-code `calib_read` in the same processes dropped to 11.9 / 14.3 / 19.2 µs (and 1.43–1.62 ms at 100k). That is, the prod path is **bimodal**: an upper mode ~28 µs (typical, stubbornly reproducible) and a lower ~10–19 µs. EXP1 caught the lower mode with its prod cell.
3. **Attribution of the discrepancy**: this is NOT `--quick` (no such flag exists in the harness, and both modes arise under both sampling configs — 20 and 100 samples), and NOT only background load: in run 2 A0 sat at a hard 28.3 µs at the very moment when `calib_read` of the same process showed 11.9 µs. The lower mode correlates with position in the long process (the calibration cells are measured last, after 14 cells and a multi-megabyte allocation harvest at n=100 000) — a plausible mechanism: memory/page placement (the buffer, malloc arenas, THP) and allocator/code-locality state, not "data cache" in a naive sense. Honest formulation: the report's baseline number is correct and reproducible; the spread across modes is a property of measuring this code in a long process and requires an "one binary — one context" discipline in comparisons; it does not affect relative speedups (all A0–A4 variants were measured back-to-back in one run).
4. Run 2 was dropped from the primary table (background degradation: A2/A4 CIs 2× wide under load 4–6); runs 1/3/4 agree on all stable cells within ~3 %.

## Correctness and error parity

The gate ran in each of the 4 runs (n=1 and 1 000, LE and BE), result — OK in all:
- A1–A4 decode LineStrings **bit-identical to A0** (coordinate values `(i, 2i)`, srid = Some(4326), length n);
- **truncation parity**: a buffer without the last 8 bytes yields `ErrorKind::UnexpectedEof` for all five variants (for A0 — from Cursor, for A1–A4 — from the explicit bounds check in `take`);
- A1/A2 keep the per-point flag tests (in A1 — verbatim from `points::read_body`); A3 keeps the SRID check as a single O(1)-assert (a mismatch is constructively impossible: all points are built with `header.srid`).

## Recommendation (what section A of the real optimization change should include)

To capture the bulk of the measured gain (**~28.3 → ~2.5 µs at n=1000, ×11–12**; ~2.84 → ~0.24 ms at n=100k; the gain is linear in n), the private `LineString` read path must be converted to a loop that includes ALL four components — one at a time they give only 1.34–1.52×:

1. **Slice reader** (EXP1 V2): one bounds check for the whole coordinate array + `chunks_exact(stride)` + `ByteOrder::read_f64` instead of `Cursor` + per-scalar `ReadBytesExt` (25 % of the cost). Requires switching the internal reader — the `ReadFromSql::read_body` signatures are declared `__bench_internals`-only and unstable, this is acceptable.
2. **Size hoisting** (2 %): Z/M flags and stride — once from the header before the loop, not per point.
3. **Dropping per-point `add_point`** (6 %): assembling the `Vec` + constructing the `LineString` (prototype-ctor with a single SRID check).
4. **Dropping the per-point `new_point` chain** (57 %, the main component): a direct `Point { x, y, srid }` struct literal inside the crate with inlining; validation semantics moved up to the geometry level — for the target `Point` it is equivalent to a single `!(has_z || has_m)` check BEFORE the loop (with the same error class), not Result machinery per point.
5. Preserve error parity: truncation → `UnexpectedEof`; the Z/M mismatch for 2D points remains an error (now at geometry level); SRID semantics unchanged.

**What must not be touched**: the public API (`types::Point`/`LineString`, public `add_point`/`new` semantics, serialization) — all changes inside private impls; the `ReadFromSql`/`read_body` trait signatures are `__bench_internals`, already declared unstable, can be changed; the `write_*` path is not touched in this section. The scope of the first section is `LineString<Point>` (2D), as measured; generalizing to PointZ/AnyPoint is a separate step (for `AnyPoint` the match dispatch in `new_point` cannot be hoisted as trivially). The BE path is fixed by the same slice reader (A4 BE ≈ LE).
