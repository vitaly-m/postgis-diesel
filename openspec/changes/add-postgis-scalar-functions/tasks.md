# Tasks

Anchors are `path:lines` from the repository root (the change worktree), readable with `sed -n 'A,Bp' <path>`. Roles: Preparation — structure/stubs so tests compile and fail on behavior; Test — tests only, red before implementation; Implementation — code that greens the previous test; Contract/Configuration/Documentation/Verification — as named.

## 1. Generator infrastructure

- [x] 1.1 **Preparation** — create `src/function_macros.rs`: the `geo_nul!` macro (nullability flag → `T`/`Nullable<T>`, verified by probe) and group macros taken into `geo_nul!`; migrate all 22 existing declarations from `src/functions.rs` / `src/functions_nullable.rs` into `legacy_fns!` (keep SQL names, arities, doc comments); keep a `use` re-export of the generated names in both modules, public paths `functions::`/`functions_nullable::` unchanged. Anchor: `openspec/changes/add-postgis-scalar-functions/design.md:31-39`, `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:3-23`. Check: `cargo check --all-features && cargo clippy --all-features -- -D warnings && cargo test --all-features --no-run` (existing tests compile unmodified).

## 2. Accessors + SRID

- [x] 2.1 **Preparation** — group macro `accessors_fns!` with all 19 declarations of the table (18 accessors + `st_srid`), argument/return types per the table, `sql_name` — `__stub_<sql>` placeholders; wire into both `geo_nul!` builds. Anchor: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:25-60`, `openspec/changes/add-postgis-scalar-functions/design.md:43-44`. Check: `cargo check --all-features`.
- [x] 2.2 **Test** — `tests/scalar_accessors_test.rs` (`#![cfg(feature = "postgres")]`, fixture table modeled on `tests/geom_accessors_functions_test.rs`: 2D/3D/M points, line, polygon, NULL column): all 19 functions on the NOT NULL module with values from the scenarios; `functions_nullable::st_ndims` on NULL → `None`. Anchor: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:54-60`, `openspec/changes/add-postgis-scalar-functions/design.md:46-47`. Check: `docker compose up -d && cargo test --all-features --test scalar_accessors_test` → FAIL (`__stub_... does not exist`).
- [x] 2.3 **Implementation** — replace `__stub_*` with the real SQL names from the table. Check: `cargo test --all-features --test scalar_accessors_test` → PASS.

## 3. Measurement

- [x] 3.1 **Preparation** — macro `measures_fns!`: the 23 declarations of the table (arities `st_angle`/`_3pts`/`_4pts`, `_densify` on Frechet/Hausdorff, `G: GeoType` where stated), `sql_name` — placeholders. Anchor: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:62-105`, `openspec/changes/add-postgis-scalar-functions/design.md:43-44`. Check: `cargo check --all-features`.
- [x] 3.2 **Test** — `tests/scalar_measures_test.rs`: the spec scenarios (square area/perimeter, 2D vs 3D length, `st_distance_sphere` ≈111195 m ±1 %, `st_length_spheroid`/`st_distance_spheroid` with WKT `SPHEROID["WGS 84",6378137,298.257223563]`, azimuth, hausdorff/frechet on fixed lines, `st_minimum_clearance`); nullable check `st_area` → `None`. Anchor: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:95-105`, `openspec/changes/add-postgis-scalar-functions/design.md:52-59`. Check: `cargo test --all-features --test scalar_measures_test` → FAIL.
- [x] 3.3 **Implementation** — real SQL names; if the spheroid parameter as a `Text` bind does not resolve on 3.3 — apply the fallback from Risks (SQL literal) and record it in the MR description. Anchor: `openspec/changes/add-postgis-scalar-functions/design.md:52-59`. Check: `cargo test --all-features --test scalar_measures_test` → PASS.

## 4. Validation

- [x] 4.1 **Preparation** — macro `validation_fns!`: `st_is_valid`, `st_is_valid_flags`, `st_is_valid_reason`, `sql_name` — placeholders. Anchor: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:107-126`. Check: `cargo check --all-features`.
- [x] 4.2 **Test** — `tests/scalar_validation_test.rs`: bowtie `POLYGON((0 0, 2 2, 0 2, 2 0, 0 0))` → `st_is_valid` false, `st_is_valid_reason` contains `Self-intersection`; valid polygon → true; nullable check. Anchor: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:120-126`. Check: `cargo test --all-features --test scalar_validation_test` → FAIL.
- [x] 4.3 **Implementation** — real SQL names. Check: `cargo test --all-features --test scalar_validation_test` → PASS.

## 5. Output

- [x] 5.1 **Preparation** — macro `output_fns!`: the 27 declarations of the table (base `G: GeoType` where stated; `_maxdd`/`_options`/`_endian`/`_encoding`/`_rel`/`_precision`/`_format`/`_maxchars`), `sql_name` — placeholders. Anchor: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:128-163`, `openspec/changes/add-postgis-scalar-functions/design.md:40-44`. Check: `cargo check --all-features`.
- [x] 5.2 **Test** — `tests/scalar_output_test.rs`: the spec scenarios (`st_as_text_maxdd` = `POINT(1.12 2.99)`; `st_as_geojson` parsed by serde_json and containing `"type":"Point"`; `st_as_binary`/`st_as_ewkb` → `Vec<u8>` and the library decoder returns an equivalent geometry; `st_as_gml`/`st_as_kml` contain a root tag; `st_geohash` prefix; `st_as_latlon_text` format `D M S`; suffixed arities do not conflict); nullable check `st_as_text` → `None`. Anchor: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:165-175`. Check: `cargo test --all-features --test scalar_output_test` → FAIL.
- [x] 5.3 **Implementation** — real SQL names. Check: `cargo test --all-features --test scalar_output_test` → PASS.

## 6. Contract and documentation

- [x] 6.1 **Contract** — public-name manifest: a script verifies that every Rust name from the spec tables is present exactly once in the tables of `src/function_macros.rs` and the total declaration count is 24 legacy + 72 new; no name intersects with the legacy API. Anchor: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:177-182`. Check: the comparison script (kept next to the change, `openspec/changes/add-postgis-scalar-functions/scripts/check_api_manifest.sh`) exits 0 with empty diff output.
- [x] 6.2 **Documentation** — README: a "Supported functions" section by group (links to the PostGIS 3.4 manual), note `st_frechet_distance* — PostGIS ≥ 3.2`, overall minimum PostGIS version ≥ 3.0; doc comments on the group macros. Anchor: `openspec/changes/add-postgis-scalar-functions/design.md:49-50`, `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:184-189`. Check: `cargo doc --all-features --no-deps` without broken-link warnings.

## 7. Change verification

- [x] 7.1 **Verification** — full static run: `cargo fmt --check && cargo clippy --all-features -- -D warnings && cargo test --all-features --no-run` and `mise x node@22.21.1 -- openspec validate add-postgis-scalar-functions --strict` (from the worktree root). Check: exit 0 for all commands; DB-backed integration tests are run by the lead.
