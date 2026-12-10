# Design

## Context

Repository pattern: `diesel::define_sql_function!` with `#[sql_name=...]`, one declaration per Rust name; optional PostGIS parameters exposed as separate suffixed names (`st_relate` / `st_relate_bnr` / `st_relate_check`); applicability to both types via `<G: GeoType>`. Every function is currently hand-duplicated across two modules: `src/functions.rs` (NOT NULL) and `src/functions_nullable.rs` (`Nullable<…>` on arguments and return type); Rust function names are identical, only the import path differs. Integration tests — one file per group (`tests/geom_accessors_functions_test.rs`), postgres-only (`#![cfg(feature = "postgres")]`), fixture table created via `diesel::sql_query`, database — docker `postgis/postgis:15-3.3`.

The reference inventory is `postgis.net/docs/manual-3.4/reference.html` (296 functions; categories `Geometry Accessors`, `Measurement`, `Geometry Validation`, `SRS`, `Geometry Outputs`). Chapter 8 of the 1.5 manual is used only as a map; names removed in PostGIS 2.x–3.x are not included.

Verified with a throwaway probe in this worktree (reverted afterwards; `cargo check --features postgres` and `cargo clippy --all-targets` clean):
1. `define_sql_function!` accepts types produced by a nested `macro_rules!` (a macro call in the `:ty` position — both in arguments and in the return type).
2. Switching `Nullable<T>`/`T` via a flag `tt` (`yes|no`) works inside a single generated declaration.
3. Types in the expansion must be written as full paths (`$crate::sql_types::Geometry`, `::diesel::sql_types::Nullable<…>`), otherwise they do not resolve in the consuming module.
4. A generic argument `<G: $crate::sql_types::GeoType>` in a generated declaration compiles; the generated nullable function requires `AsExpression<Nullable<…>>` (expected behavior, confirmed by a rustc note).

## Goals / Non-Goals

**Goals:**
- 72 scalar PostGIS 3.x SQL function declarations (inventory and signatures — in the delta-spec `specs/postgis-sql-functions/spec.md`), available identically in `functions` and `functions_nullable`.
- A single declaration source for both nullability versions (macro generator instead of hand duplication).
- The public API of the existing 22 functions stays unchanged (paths, names, signatures).
- Grouped integration tests against docker `postgis/postgis:15-3.3`.

**Non-Goals:**
- Geometry-returning functions — next change (`add-postgis-geometry-functions`).
- Aggregates and Box2D/Box3D, SRF (`ST_Dump*`), niche formats (`ST_AsMVT*`, Geobuf, FlatGeobuf, TWKB, MARC21, X3D), deprecated aliases (`ST_MakePoint`, `ST_MakePointM`, `ST_MemSize`, `ST_Summary`), curve functions, rowtype-returning (`ST_IsValidDetail`), SFCGAL/topology/clustering/trajectory.
- Function calls on the sqlite backend (the SQL is PostGIS-specific; tests remain postgres-gated).
- Changing the supported PostGIS version range (the new set requires 3.2+, tested on 3.3; documented in README).

## Decisions

### D1. Nullability macro generator instead of hand duplication
New private module `src/function_macros.rs` contains:
- `geo_nul!($flag, $t)` — `Nullable<T>` wrapper driven by a `yes|no` flag (full type paths — see Context fact 3);
- one `#[macro_export] macro_rules!` per function group (`legacy_fns!($flag)`, `accessors_fns!($flag)`, `measures_fns!($flag)`, `validation_fns!($flag)`, `output_fns!($flag)`), each expanding into individual `diesel::define_sql_function!` invocations (the diesel proc-macro parses a single `fn` per invocation) with `geo_nul!($flag, …)` on every geometry/return type; scalar non-geometry parameters of `st_buffer`/`st_segmentize`/`st_subdivide` are deliberately not wrapped, matching the pre-migration API;
- `#[doc(hidden)] pub mod <group>_generated_strict { <group>_fns!(no); }` and `…_generated_nullable { <group>_fns!(yes); }` modules; `src/functions.rs` and `src/functions_nullable.rs` re-export the generated names — public paths are unchanged.
Per-group macros (rather than one monolith) keep groups independent units of work and review.
Alternatives rejected: proc-macro (extra build dependency); codegen script with committed output (source/generated drift); keeping manual duplication (user decision).
The risk of depending on the internal grammar of `define_sql_function!` (diesel 2.2) is covered by Context fact 1 and CI `cargo check --all-features`.

### D2. Naming and arity conventions
Rust name = `st_` + snake_case of the SQL name (existing rule). The base name carries the most common arity; each additional arity of an optional parameter is a separate function suffixed by the first extra parameter: `st_is_valid_flags`, `st_as_text_maxdd`, `st_as_ewkt_maxdd`, `st_as_geojson_maxdd`, `st_as_geojson_maxdd_options`, `st_as_gml_maxdd`, `st_as_gml_maxdd_options`, `st_as_kml_maxdd`, `st_as_svg_rel`, `st_as_svg_rel_maxdd`, `st_as_binary_endian`, `st_as_ewkb_endian`, `st_as_hexewkb_encoding`, `st_geohash_maxchars`, `st_as_encoded_polyline_precision`, `st_as_latlon_text_format`, `st_frechet_distance_densify`, `st_hausdorff_distance_densify`, `st_angle_3pts`, `st_angle_4pts`. The exact name list — in the spec (public API names cannot change after release).

### D3. Types
Geometry arguments: `Geometry`, or `<G: GeoType>` where PostGIS accepts geography too (`ST_Area`, `ST_Length`, `ST_Perimeter`, `ST_Distance`, `ST_Azimuth`, `ST_AsText/EWKT/Binary`, `ST_AsGeoJSON/GML/KML/SVG`); `ST_SRID`, `ST_GeoHash`, `ST_AsEWKB/HEXEWKB/EncodedPolyline/LatLonText`, `ST_DistanceSphere/Spheroid`, and 3D/2D measures — `Geometry` only, per the 3.4 signature list. Numeric parameters — `Float8`/`Integer` per the 3.4 manual; `ST_Zmflag` returns `SmallInt`; `spheroid` (ellipsoid WKT), `endian`/`format` — `Text`. Returns: `Bool`/`Integer`/`SmallInt`/`Float8`/`Text`; binary outputs (`ST_AsBinary`, `ST_AsEWKB`) — `Bytea` (loaded as `Vec<u8>` via standard diesel impls — no new Rust types needed). The `use_spheroid` geography parameter is not exposed (built-in default `true`).

### D4. Tests
New files: `tests/scalar_accessors_test.rs`, `tests/scalar_measures_test.rs`, `tests/scalar_validation_test.rs`, `tests/scalar_output_test.rs` (SRS lives in accessors). Pattern of the existing `tests/geom_accessors_functions_test.rs`: `#![cfg(feature = "postgres")]`, fixture table with several geometries (including a NULL column), `.select(...)`/`.filter(...)` with expected values asserted on the Rust side. Each test covers: (a) every function of the group on the NOT NULL module, (b) at least one group function on `functions_nullable` with NULL input → `None`. Test execution is human-driven (docker compose up + cargo test); the automated change gate is compilation + clippy.

### D5. Documentation
README: a "SQL functions" section (module overview with a rustdoc link; no hand-maintained full function list, to avoid drift). `///` docs on every declaration — from the PostGIS manual (1–2 lines).

## Risks / Trade-offs

- **Diesel grammars**: macro expansion depends on the `define_sql_function!` parser; confirmed on diesel 2.2 (facts 1–4), a diesel upgrade is covered by regular CI.
- **Dual public API** (`functions` + `functions_nullable`) remains — that is compatibility; the macro only removes source duplication.
- **Subset of GML/KML/GeoJSON arities**: the full options matrix is not covered; extension via additive suffixed variants in future changes.
- **rustdoc for generated items**: generated functions appear in docs as regular generated items (probe-verified); doc anchors may differ from manual declarations — acceptable.
- **ST_FrechetDistance requires PostGIS ≥ 3.2** — the only function above the general floor (test environment is 3.3; risk only for users on older versions; documented).
- **spheroid parameter as `Text`**: the canonical parameter type of `ST_LengthSpheroid`/`ST_DistanceSpheroid` is `spheroid` with an implicit cast from text; if a prepared statement binding `text` fails to resolve on 3.3, the integration test will catch it — fallback: pass the spheroid as a SQL literal (`diesel::dsl::sql::<...>`), recorded in the Implementation task's MR description.
