# EXP3 — GeoJSON serialize/deserialize: eliminating intermediate buffers (Q3)

Spike branch: detached `d80cb59fe3101041f94048c3505307b52653aa77` (`feature/add-transform-bench-harness`),
worktree `.worktrees/spike-q3-geojson` (removed after the report). Toolchain: rustc/cargo 1.99.1
(5f94df478 / 2026-10-13), Linux, AMD Ryzen AI MAX+ 395 (32 cores). Date: 2026-12-01 (MSK).
serde_json 1.0.154 (float formatter — **zmij 1.0.23**, not ryu); ryu 1.0.23 — transitive, added
to dev-deps for variant C2; zmij 1.0.23 added to dev-deps for C3 (already in the serde_json tree).

Prototypes live only in the bench file (`benches/spike_geojson.rs`, free-function replicas);
src was not patched. Patch: `exp3-geojson.patch` (Cargo.toml + new bench, 620 lines).

## Methodology

- Criterion cells (`--bench` is mandatory: without the flag the binary falls into Mode::Test — no measurements,
  only gates; found empirically):
  `ser/c0_prod, ser/c1_streaming, ser/c2_reuse, ser/c2_fresh, ser/c3_reuse, ser/c3_fresh,
  de/d0_prod, de/d1_streaming`, n=1000, fixture `common::line_string(1000)` (coords (i, 2i), SRID 4326).
- **"One binary — one cell" discipline** (`PREP=0`, filter to a single cell, fresh process): 6 rep.
  Raw timings (`raw_timings`, std::time) + allocation counter (CountingAlloc) in the same binaries.
- Logs: `exp3-geojson-run1.log` (test-mode: gates+allocs), `run2.log` (slow-mode full),
  `run3.log` (fast-mode full + micro), `exp3-geojson-iso.txt` (isolated cells).

### Calibration / bimodality (important)

Global **process bimodality** confirmed on allocation-heavy cells: rep1,4,5,6 — "slow"
(C0 ≈ 153–155 µs), rep3 — "fast" (C0 ≈ 51 µs); rep2 with a mode drift inside the process — **dropped**.
Absolute values across runs are not comparable (amplitude up to 3×, wider than in EXP1b);
**relative speedups within one process are stable in both modes** — the conclusion rests on them.
All comparisons below are within a single process.

## Results (LineString<Point> 2D WGS84, n=1000, criterion medians)

| Variant | ns/op (slow mode, median rep1,4,5,6) | ns/op (fast mode, rep3) | allocs/op | gain vs C0/D0 |
|---|---|---|---|---|
| C0  prod `serde_json::to_vec` (intermediate Vec<Vec<f64>>) | 154 320 | 51 210 | 1009 | — |
| C1  streaming Serialize (`serialize_seq` + `(x,y)`-iterator) | 74 180 | 25 130 | 8 | **2.08× / 2.04×** |
| C2  hand-rolled writer + **ryu**, reuse | 196 300 | 65 900 | 0 | 0.79× / 0.78× (slower!) |
| C2  hand-rolled writer + **ryu**, fresh | 199 000 | 65 900 | 1 | 0.78× (slower!) |
| C3  hand-rolled writer + **zmij**, reuse | 79 510 | 26 530 | 0 | 1.94× / 1.93× |
| C3  hand-rolled writer + **zmij**, fresh | 79 310 | 26 570 | 1 | 1.95× / 1.93× |
| D0  prod `from_slice` (Vec<Vec<f64>> → from_geo_coordinates) | 132 330 | 45 220 | 1022 | — |
| D1  streaming manual visitor (Point directly into Vec) | 82 400 | 27 480 | 8 | **1.61× / 1.65×** |

Micro-loop of the formatters (raw, 2000 formats): **ryu pretty f64 ≈ 41 ns/number, zmij ≈ 13.4 ns/number**
(3× difference — the reason C2 is slower than C0); a push-only loop of the same byte volume — 0.46 µs
(the writer itself costs almost nothing, everything is in the formatter). Within one process C1 is slightly
faster than C3 (~5–7 %), while C3 gives 0 allocations.

## Correctness (gates run in every run before measurements)

- **Byte-equality:** C1, C2_reuse, C2_fresh, C3_reuse, C3_fresh — **byte-identical to C0**
  at n=10 and n=1000 (strict `!=` over `Vec<u8>`, on mismatch the position and a ±12-byte
  window are printed — never triggered). GATE OK in all runs.
- **D1 == D0:** the result is identical pointwise (`assert_eq!` on LineString, n=10/1000), srid=4326.
- **Error parity (string element `"x"` instead of a number):** messages **match exactly**:
  `invalid type: string "x", expected f64 at line 1 column 40` (D0 and D1).
- **Short coordinate `[[1.0]]`:** both — an error, messages differ (recorded, as
  allowed by the task statement):
  - D0: `invalid coordinates: can't construct point: invalid size 1 for Point (line 1 col 43)`
  - D1: `invalid length 1, expected a coordinate of size 2 (line 1 col 41)`

## What will have to be rewritten in src

`src/geojson.rs`: **10** `impl Serialize` — Point, PointZ, MultiPoint, LineString, MultiLineString,
Polygon, MultiPolygon, GeometryContainer, GeometryCollection, Feature.
Calling `to_geo_coordinates()` directly (the source of intermediate Vec) — **7**: Point, PointZ (per
Vec<f64>), MultiPoint, LineString, MultiLineString, Polygon (Vec<Vec<f64>>), MultiPolygon (Vec⁴).
GeometryContainer (delegate), GeometryCollection (`"geometries"`, delegate per-geometry) and Feature
(geometry + properties-delegate) benefit for free after rewriting the base ones.
Deserialize side: one shared `GeometryVisitor<T, V>` (`next_value::<Vec<V>>` → `from_geo_coordinates`)
+ `GeometryCollectionVisitor` — streaming requires visitors at every level of coordinate nesting
(for LineString — exactly as in D1).

## DB plumbing

ToSql/FromSql for GeoJSON types in the crate are **absent** (verified: no json-path impls in
`write_to_read_from_sql.rs` / `to_and_from_sql_*.rs`); `serde_geojson` is a pure serde layer
(feature `serde_geojson = ["serde"]`). Measuring at the serde level = exactly the production path; at the DB level
nothing is added on top, no separate note required (except the preserved semantics
of `check_srid_wgs84!` during serialization).

## Recommendation (section C of the real change)

1. **Serialize: C1 (streaming Serialize via `serialize_seq` with a lazy `(x,y)`-iterator)** —
   expected ~2× CPU and 1009→8 allocs, while the float format stays serde_json's (zero risk
   of byte drift), the SRID gate `check_srid_wgs84!` preserved as is. Start with LineString/MultiPoint,
   then Polygon/MultiPolygon recursively.
2. **Deserialize: D1 (manual visitor, Point directly into Vec<Point>)** — ~1.6× and 1022→8 allocs.
   Capacity: serde `visit_seq` does not give the length upfront — amortized growth (8 allocations per
   1000 points) is enough; optionally `Vec::with_capacity(access.size_hint().unwrap_or(16))`.
3. **C3 (hand-rolled writer) — only if 0 allocations** and an absolute minimum are needed: then
   the formatter must be strictly **zmij** (the same one as in serde_json 1.0.154 → byte match is
   structural), with a mandatory non-finite → `null` branch (serde_json semantics).
   **Ryu must not be used**: it is not only 3× slower on f64 pretty (measured), it is also not
   serde_json's formatter — the byte match here is empirical, i.e. a real drift risk.
   The reuse/fresh difference for C3 is within noise → buffer reuse is not required.
4. Total for the round-trip LineString(1000): ~2× on serialization + ~1.6× on deserialization
   (slow mode 286 µs → ~157 µs). The scaling hypothesis in n was not tested separately, but
   the eliminated cost is exactly one allocation per point, so ~2× is expected to hold even at large n
   (in EXP1b the read-path scaling was linear — plausibly similar; UNVERIFIED).

Risks: (a) f64 format drift — closed by choosing C1 / zmij for C3; (b) the semantics of `check_srid_wgs84!`
(Err on non-WGS84) must remain in all rewritten impls; (c) the differing error messages for the
short coordinate (see above) — accept or reproduce the D0 text; (d) GeometryCollection/Feature
— a different key (`geometries`) and delegates, do not "fix" them in one sweep.

## Provenance / commands

```
git -C /home/vitaly/Projects/postgis-diesel worktree add .worktrees/spike-q3-geojson --detach feature/add-transform-bench-harness
export CARGO_TARGET_DIR=/home/vitaly/Projects/postgis-diesel/.worktrees/spike-shared-target
cargo bench --features serde_geojson --bench spike_geojson --no-run
# full run (gates + allocs + raw + all cells):
<bin> --bench                      # run1 — mistakenly without --bench (Mode::Test): gates+allocs valid
<bin> --bench > run2.log 2>&1     # slow mode
<bin> --bench > run3.log 2>&1     # fast mode + micro
# isolated cells (x6 rep, rep2 dropped):
PREP=0 <bin> --bench -- 'ser/c0_prod'   # etc. for each cell
git add -N benches/spike_geojson.rs && git diff > ../spikes/exp3-geojson.patch
```
