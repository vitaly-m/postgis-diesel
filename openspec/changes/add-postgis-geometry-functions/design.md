# Design — add-postgis-geometry-functions

## Context

Wave 1 (archived: `openspec/changes/archive/2026-12-10-add-postgis-scalar-functions`) introduced the macro generator `src/function_macros.rs` (`geo_nul!` + group macros building both public modules `functions` / `functions_nullable`) and added 72 scalar declarations (19 SQL names + measures + validation + output + SRS). This change extends the same generator to the remaining coverage: geometry-returning functions and the leftover scalar functions.

Inventory basis: full `pg_proc` dump of the test-environment PostGIS 3.3.4 (`postgis/postgis:15-3.3`) cross-checked against the PostGIS 3.4 manual. Scope after exclusions (D6): **156 SQL names / 204 Rust declarations** (205 overload rows; the two `ST_SetSRID` overloads merge into one generic declaration; `ST_SwapOrdinates` is excluded — `cstring` parameter).

## Goals

- Additive public API only: no existing signature, path or SQL name changes; `tests/legacy_api_compat_probe.rs` stays green.
- Same mechanism as wave 1: one generator table per group, dual nullability modules.
- Per-group integration tests against the live PostGIS 3.3 DB; manifest contract script.

## Non-Goals

Everything listed in D6 (curves, aggregates, SRF/record, box types, trajectory, deprecated aliases, niche formats, json/jsonb and array overloads).

## Decisions

### D1. Generator extension

New group macros in `src/function_macros.rs`, each built on the existing `geo_nul!` nullability flag (unchanged — `Nullable<Geometry>` etc. works for geometry results):

- `constructors_parse_fns!`, `constructors_direct_fns!`, `linear_ref_fns!`, `transform_fns!`, `processing_fns!`, `predicates_fns!`, `measures2_fns!`.

The `G: GeoType`-generic declarations (`st_set_srid`, `st_intersection`) do not fit the current macro shape; they are hand-written in both `src/functions.rs` and `src/functions_nullable.rs` with identical SQL names. The manifest script counts them.

### D2. Naming

- Rust name = `snake_case(SQL name)`; the converter reproduces wave-1 names (`ST_3DDistance` → `st_3d_distance`, `ST_Zmflag` → `st_zmflag`). Single-arity exceptions aligned with wave-1 style: `ST_Area2D` → `st_area_2d`, `ST_Length2DSpheroid` → `st_length_2d_spheroid`, `ST_3DDWithin` → `st_3dd_within`, `ST_3DDFullyWithin` → `st_3dd_fully_within`.
- `*FromText` / `*FromWKB` / `*FromGML` two-argument overloads get the `_srid` suffix (wave-1 pattern).
- Multi-arity names: base name = canonical (minimal) arity; additional arities get suffixes from the first additional parameter. The table below is authoritative:

| SQL | overloads → Rust names |
|---|---|
| ST_AddPoint | (g,g) → `st_add_point`; (g,g,idx) → `st_add_point_index` |
| ST_Affine | 7 args → `st_affine`; 13 args → `st_affine_matrix` |
| ST_Centroid | (geom) → `st_centroid`; (geog,use_spheroid) → `st_centroid_spheroid` |
| ST_CollectionExtract | (g) → `st_collection_extract`; (g,type) → `st_collection_extract_type` |
| ST_ForceSFS | (g) → `st_force_sfs`; (g,version) → `st_force_sfs_version` |
| ST_GeneratePoints | (area,n) → `st_generate_points`; (area,n,seed) → `st_generate_points_seed` |
| ST_Intersection | (g,g)/(geog,geog) → `st_intersection` (generic); (g,g,gridsize) → `st_intersection_gridsize` |
| ST_MakeValid | (g) → `st_make_valid`; (g,params) → `st_make_valid_params` |
| ST_Point | (x,y) → `st_point`; (x,y,srid) → `st_point_srid` |
| ST_Rotate | (g,rot) → `st_rotate`; (g,rot,pt) → `st_rotate_point`; (g,x,y,z) → `st_rotate_xyz` |
| ST_Scale | (g,f) → `st_scale_factor`; (g,xf,yf) → `st_scale_xf_yf`; (g,f,origin) → `st_scale_factor_origin`; (g,xf,yf,origin) → `st_scale_origin` |
| ST_SetSRID | (g,srid) → `st_set_srid` — one generic declaration for both overloads |
| ST_Simplify | (g,tol) → `st_simplify`; (g,tol,preserved) → `st_simplify_preserved` |
| ST_SnapToGrid | (g,size) → `st_snap_to_grid`; (g,sx,sy) → `st_snap_to_grid_sx_sy`; (g,sx,sy,ox,oy) → `st_snap_to_grid_origin`; (g1,g2,sx,sy,ox,oy) → `st_snap_to_grid_pair` |
| ST_Transform | (g,srid) → `st_transform`; (g,to_proj) → `st_transform_to_proj`; (g,from,to) → `st_transform_from_to`; (g,from,to_srid) → `st_transform_from_proj_to_srid` |
| ST_Translate | (g,dx,dy) → `st_translate`; (g,dx,dy,dz) → `st_translate_z` |
| ST_Union | (g1,g2) → `st_union`; (g1,g2,gridsize) → `st_union_gridsize` |

- No new name collides with the 96 existing public `fn st_*` names (checked programmatically against `src/function_macros.rs` at authoring time; re-checked by the manifest script).

### D3. SQL/Diesel argument types

`geometry`→`Geometry`, `geography`→`Geography`, `integer`→`Integer`, `double precision`→`Float8`, `boolean`→`Bool`, `text`→`Text`, `bytea`→`Bytea`, `spheroid`→`Text` (wave-1 precedent: spheroid WKT is bound as text). SQL `DEFAULT` values are not exposed — fixed-arity convention, callers pass explicit arguments. `json`/`jsonb` overloads are dropped (text overload kept where one exists, e.g. `ST_GeomFromGeoJSON`).

### D4. Return typing (Rust decode types)

Per the spec requirement "Geometry return typing": concrete structs where PostGIS guarantees the result class (`Point`, `LineString`, `Polygon`), `GeometryContainer` for everything else, `G` for the generic declarations. Rationale: the library decoder already handles arbitrary geometry via `GeometryContainer<P>`; exact structs are offered only where the manual guarantees the class, so decode failures cannot surprise. The normative mapping table lives in the spec.

### D5. f-overloads of aggregate-named functions

`ST_Union`, `ST_Collect`, `ST_MakeLine`: only the non-array `f`-overloads (two geometries, plus `ST_Union`'s gridsize arity) are in scope. `ST_Polygonize`, `ST_ClusterIntersecting`, `ST_ClusterWithin` are excluded entirely: their only `f`-forms take `geometry[]` (verified in the 3.3.4 `pg_proc` dump) — aggregate idioms.

### D6. Exclusions

| Category | Examples | Reason |
|---|---|---|
| Curve-specific | ST_LineToCurve, ST_CurveToLine, ST_OffsetCurve, ST_LinMerge, ST_ForceCurve, ST_HasArc | no Rust model for curves |
| Deprecated aliases | ST_MakePoint, ST_MakePointM, ST_MemSize, ST_Summary | wave-1 exclusion kept |
| Niche formats | ST_AsTWKB, ST_AsMARC21, ST_AsX3D, ST_GeomFromFlatGeobuf, ST_AsFlatGeobuf, ST_AsMVT* | wave-1 exclusion kept |
| Trajectory/CPA | ST_ClosestPointOfApproach, ST_DistanceCPA, ST_CpaWithin, ST_IsValidTrajectory, ST_Truncate | specialized type, out of library scope |
| Pure aggregates | ST_Union/ST_Collect/ST_MakeLine aggregate forms, ST_Polygonize, ST_ClusterIntersecting, ST_ClusterWithin (f-forms take `geometry[]` only) | aggregate-only semantics |
| Box2D/Box3D | ST_XMin, ST_XMax, ST_YMin, ST_YMax, ST_ZMin | no Rust box types |
| SRF/record | ST_Dump*, ST_IsValidDetail, ST_MinimumBoundingRadius, ST_RasterOver… | record/set-returning — not expressible as scalar expressions |
| Array/json overloads | geometry[] args, json/jsonb args | aggregate idioms / no json binding in scope |
| cstring parameter | ST_SwapOrdinates | `cstring` cannot be bound through Diesel parameters |

### D7. Tests

Per-group integration test files following the wave-1 pattern (`#![cfg(feature = "postgres")]`, docker `postgis/postgis:15-3.3`, fixture table modeled on existing tests): `tests/geom_constructors_parse_test.rs`, `tests/geom_constructors_direct_test.rs`, `tests/geom_linear_ref_test.rs`, `tests/geom_transform_test.rs`, `tests/geom_processing_test.rs`, `tests/geom_predicates_test.rs`, `tests/geom_measures2_test.rs`, plus `tests/geom_return_typing_test.rs` for the D4 mapping scenarios. DB-backed tests are run by the lead, not in CI gates of this change.

### D8. Documentation

README "Supported functions" section extended with the new groups (links to the PostGIS 3.4 manual); rustdoc on every declaration via the group macros. Per-function minimum PostGIS version: all 156 names exist in the 3.3.4 test environment; availability floors above 3.0 (if any) are verified against the 3.4 manual during implementation and noted in the README.

## Risks / Mitigations

- Some overloads may not resolve with Diesel binds (precedent: wave-1 spheroid-as-Text fallback). Mitigation: SQL-literal fallback recorded in the MR description, same as wave 1.
- `ST_GeomFromGeoJSON` text overload and GML/KML parsers depend on raster/postgis edition — verified on the test environment during implementation.

## Migration

None — purely additive. `tests/legacy_api_compat_probe.rs` must remain green.

## Open Questions

None.
