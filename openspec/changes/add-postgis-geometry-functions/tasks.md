# Tasks

Anchors are `path:lines` from the repository root (the change worktree), readable with `sed -n 'A,Bp' <path>`. Roles: Preparation — structure/stubs so tests compile and fail on behavior; Test — tests only, red before implementation; Implementation — code that greens the previous test; Contract/Documentation/Verification — as named.

## 1. Generator infrastructure

- [x] 1.1 **Preparation** — extend `src/function_macros.rs`: add the seven group macros `constructors_parse_fns!`, `constructors_direct_fns!`, `linear_ref_fns!`, `transform_fns!`, `processing_fns!`, `predicates_fns!`, `measures2_fns!` on the existing `geo_nul!` mechanism (geometry results need no new nullability handling — `Nullable<Geometry>` etc.), all `sql_name` values as `__stub_<sql>` placeholders; wire the macros into both module builds; hand-write the two `G: GeoType`-generic declarations `st_set_srid` and `st_intersection` in `src/functions.rs` / `src/functions_nullable.rs` (stub SQL names at this stage). Anchor: `openspec/changes/add-postgis-geometry-functions/design.md:21-27`. Check: `cargo check --all-features && cargo clippy --all-features -- -D warnings && cargo test --all-features --no-run` (existing tests compile unmodified).

## 2. Constructors (parsing)

- [x] 2.1 **Preparation** — fill the `constructors_parse_fns!` table with all 63 declarations (38 SQL names) of the normative table: argument/return types per the table (`_srid` suffix arities where stated, `spheroid`→`Text`), `sql_name` — placeholders. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:3-85`, `openspec/changes/add-postgis-geometry-functions/design.md:57-59`. Check: `cargo check --all-features`.
- [x] 2.2 **Test** — `tests/geom_constructors_parse_test.rs` (`#![cfg(feature = "postgres")]`, fixture table modeled on `tests/geom_accessors_functions_test.rs`): text round trip, WKB+SRID, `st_geog_from_text` → `Geography`, `functions_nullable::st_geom_from_text` on NULL → `None`. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:74-85`. Check: `docker compose up -d && cargo test --all-features --test geom_constructors_parse_test` → FAIL (`__stub_... does not exist`).
- [x] 2.3 **Implementation** — replace `__stub_*` with the real SQL names from the table. Check: `cargo test --all-features --test geom_constructors_parse_test` → PASS.

## 3. Constructors (direct and grid)

- [x] 3.1 **Preparation** — fill the `constructors_direct_fns!` table with all 23 declarations (21 SQL names), including the `ST_Point`/`ST_PointZ`/`ST_PointM`/`ST_PointZM` constructors and the `_srid`/`_origin`/`_index` suffix arities per the naming table. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:86-128`, `openspec/changes/add-postgis-geometry-functions/design.md:29-55`. Check: `cargo check --all-features`.
- [x] 3.2 **Test** — `tests/geom_constructors_direct_test.rs`: point-from-coordinates round trip, `st_make_envelope` → POLYGON with SRID, `st_hexagon` grid cell decodes as POLYGON, `st_point_z`/`st_point_zm` coordinate checks, nullable check. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:117-128`. Check: `cargo test --all-features --test geom_constructors_direct_test` → FAIL.
- [x] 3.3 **Implementation** — real SQL names. Check: `cargo test --all-features --test geom_constructors_direct_test` → PASS.

## 4. Linear referencing

- [x] 4.1 **Preparation** — fill the `linear_ref_fns!` table with all 14 declarations (13 SQL names), `st_project` on `Geography`. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:129-158`. Check: `cargo check --all-features`.
- [x] 4.2 **Test** — `tests/geom_linear_ref_test.rs`: interpolated point on a known line, `st_line_locate_point` measure, `st_add_measure` round trip, `st_project` distance/azimuth sanity, nullable check. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:151-158`. Check: `cargo test --all-features --test geom_linear_ref_test` → FAIL.
- [x] 4.3 **Implementation** — real SQL names. Check: `cargo test --all-features --test geom_linear_ref_test` → PASS.

## 5. Transform and coordinate operations

- [x] 5.1 **Preparation** — fill the `transform_fns!` table with all 34 declarations (22 SQL names) including the 4 `st_transform` arities and the `st_scale`/`st_snap_to_grid`-family suffix arities; finish the hand-written generics `st_set_srid` / `st_intersection` (`G: GeoType`, real SQL names). Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:159-212`, `openspec/changes/add-postgis-geometry-functions/design.md:21-27`. Check: `cargo check --all-features`.
- [x] 5.2 **Test** — `tests/geom_transform_test.rs`: translate+rotate round trip, `st_set_srid` on both `Geometry` and `Geography` columns (generic), `st_transform` 4326→3857 SRID/coordinates, nullable check. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:201-212`. Check: `cargo test --all-features --test geom_transform_test` → FAIL.
- [x] 5.3 **Implementation** — real SQL names where still stubbed; if an overload does not resolve with Diesel binds — apply the SQL-literal fallback from Risks and record it in the MR description. Anchor: `openspec/changes/add-postgis-geometry-functions/design.md:91-94`. Check: `cargo test --all-features --test geom_transform_test` → PASS.

## 6. Geometry processing

- [x] 6.1 **Preparation** — fill the `processing_fns!` table with all 63 declarations (54 SQL names) per the normative table, including `st_union`/`st_union_gridsize`, `st_intersection_gridsize` and the suffix arities per the naming table. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:213-295`, `openspec/changes/add-postgis-geometry-functions/design.md:65-67`. Check: `cargo check --all-features`.
- [x] 6.2 **Test** — `tests/geom_processing_test.rs`: buffer area ≈ π, union of two squares = 2.0, `st_make_valid` on a bowtie → valid, `st_simplify` reduces point count, `st_difference`/`st_symmetric_difference` areas, `st_convex_hull`/`st_concave_hull` decodes, nullable check. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:284-295`. Check: `cargo test --all-features --test geom_processing_test` → FAIL.
- [x] 6.3 **Implementation** — real SQL names. Check: `cargo test --all-features --test geom_processing_test` → PASS.

## 7. Predicates and measurement completion

- [x] 7.1 **Preparation** — fill the `predicates_fns!` (5 declarations) and `measures2_fns!` (3 declarations) tables; `st_length_2d_spheroid` binds the spheroid WKT as `Text`. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:296-331`, `openspec/changes/add-postgis-geometry-functions/design.md:57-59`. Check: `cargo check --all-features`.
- [x] 7.2 **Test** — `tests/geom_predicates_test.rs` (d_within true/false, `st_3dd_within`, polygon CW/CCW orientation) and `tests/geom_measures2_test.rs` (`st_area_2d` = 4.0, `st_num_patches` on a CURVEPOLYGON literal, `st_length_2d_spheroid` with WGS 84 spheroid WKT); nullable checks in both. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:309-316`, `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:328-331`. Check: `cargo test --all-features --test geom_predicates_test --test geom_measures2_test` → FAIL.
- [x] 7.3 **Implementation** — real SQL names; spheroid-as-`Text` fallback from Risks if needed on 3.3. Check: both test files → PASS.

## 8. Geometry return typing

- [ ] 8.1 **Test** — `tests/geom_return_typing_test.rs`: exact decode `st_centroid` → `Point`, `st_exterior_ring` → `LineString`, `st_make_envelope`/`st_envelope`/`st_tile_envelope` → `Polygon`, constructor types (`st_point` → `Point`, `st_point_z` → `PointZ`); container decode `st_buffer` → `GeometryContainer<Point<2>>`; generic `st_set_srid`/`st_intersection` return `G`. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:332-355`, `openspec/changes/add-postgis-geometry-functions/design.md:61-63`. Check: `cargo test --all-features --test geom_return_typing_test` → PASS once groups 2–6 are implemented (red beforehand only for names still stubbed).
- [ ] 8.2 **Implementation** — adjust declared Rust result types where the typing test exposes a mismatch with the mapping table. Check: `cargo test --all-features --test geom_return_typing_test` → PASS.

## 9. Contract

- [ ] 9.1 **Contract** — public-name manifest: script `openspec/changes/add-postgis-geometry-functions/scripts/check_api_manifest.sh` verifies every Rust name from the spec tables is present exactly once in `src/function_macros.rs` (plus the two hand-written generics), the total declaration count is 24 legacy + 72 wave-1 + 204 wave-2 = 300, and no new name intersects an existing public name. Anchor: `openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md:356-361`. Check: the script exits 0 and prints per-group counts.

## 10. Documentation

- [ ] 10.1 **Documentation** — README "Supported functions": new subsections per group with links to the PostGIS 3.4 manual; note per-function PostGIS availability floors above 3.0 (verified against the manual during implementation); rustdoc comments on the group macros and hand-written generics. Anchor: `openspec/changes/add-postgis-geometry-functions/design.md:87-89`. Check: `cargo doc --all-features --no-deps` without broken-link warnings.

## 11. Change verification

- [ ] 11.1 **Verification** — full static run: `cargo fmt --check && cargo clippy --all-features -- -D warnings && cargo test --all-features --no-run` and `mise x node@22.21.1 -- openspec validate add-postgis-geometry-functions --strict` (from the worktree root); `tests/legacy_api_compat_probe.rs` still passes. Check: exit 0 for all commands; DB-backed integration tests are run by the lead. Anchor: `openspec/changes/add-postgis-geometry-functions/design.md:96-98`.
