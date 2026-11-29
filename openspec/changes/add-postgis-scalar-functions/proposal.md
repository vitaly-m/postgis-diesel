# Proposal

## Why

The `postgis_diesel` library exposes only ~22 PostGIS SQL functions (mostly topological relationships) out of 296 in the PostGIS 3.4 reference manual. The starting point was chapter 8 of the PostGIS 1.5 manual, but several of its names were removed/renamed in PostGIS 2.x–3.x (`ST_Force_2D` → `ST_Force2D`, `ST_Accum`, `ST_Mem_Size`), while the repository test environment is `postgis/postgis:15-3.3`. The reference inventory in this change is modern PostGIS 3.x names; the 1.5 categories are used only as a map.

Wave 1 is scalar functions (returning `Bool`/`Integer`/`Float8`/`Text`/`Bytea`): they require no new Rust/SQL types and deliver the bulk of everyday expressiveness (filters like `.filter(st_area(...).gt(x))`, selections like `.select(st_as_geojson(...))`).

## What Changes

52 PostGIS SQL functions are added (72 Rust declarations across arities) in five groups (exact signatures — in the delta-spec):

- **Geometry Accessors (scalar), 18**: `ST_CoordDim`, `ST_Dimension`, `ST_GeometryType`, `ST_IsClosed`, `ST_IsCollection`, `ST_IsEmpty`, `ST_IsRing`, `ST_IsSimple`, `ST_M`, `ST_NDims`, `ST_NPoints`, `ST_NRings`, `ST_NumGeometries`, `ST_NumInteriorRing(s)`, `ST_NumPoints`, `ST_Z`, `ST_Zmflag`.
- **Measurement, 19** (including 3D/2D variants): `ST_Angle`, `ST_Area`, `ST_Azimuth`, `ST_Distance` (+`Sphere`/`Spheroid`), `ST_Length` (+`2D`/`Spheroid`), `ST_MaxDistance`, `ST_MinimumClearance`, `ST_Perimeter` (+`2D`), `ST_FrechetDistance`, `ST_HausdorffDistance`, `ST_3DDistance`, `ST_3DLength`, `ST_3DPerimeter`, `ST_3DMaxDistance`.
- **Geometry Validation, 2**: `ST_IsValid` (+flags arity), `ST_IsValidReason`.
- **SRS (scalar), 1**: `ST_SRID`.
- **Geometry Output, 12 SQL functions / 27 declarations**: `ST_AsText`, `ST_AsEWKT`, `ST_AsBinary`, `ST_AsEWKB`, `ST_AsHEXEWKB`, `ST_AsGeoJSON`, `ST_AsGML`, `ST_AsKML`, `ST_AsSVG`, `ST_AsEncodedPolyline`, `ST_AsLatLonText`, `ST_GeoHash` (optional PostGIS parameters exposed as a fixed arity set, following the existing `st_relate_bnr` pattern).

Internal structure change: function declarations move into a `macro_rules!` generator that builds both public modules — `functions` (NOT NULL) and `functions_nullable` (Nullable). Public paths and function names do not change; the existing 22 functions migrate into the generator without API changes.

Out of scope (recorded as such): aggregates and Box2D/Box3D, set-returning functions (`ST_Dump*`), niche formats (`ST_AsMVT*`, Geobuf, FlatGeobuf, TWKB, MARC21, X3D), deprecated aliases (`ST_MakePoint`, `ST_MakePointM`, `ST_MemSize`, `ST_Summary`), curve-specific functions (`ST_ForceCurve`, `ST_CurveToLine`, `ST_HasArc`, `ST_LineToCurve`), rowtype-returning (`ST_IsValidDetail`), SFCGAL/topology/clustering/trajectory, and all geometry-returning functions (next change `add-postgis-geometry-functions`).

## Capabilities

### New Capabilities
- `postgis-sql-functions`: typed bindings of PostGIS SQL functions into the Diesel DSL — declaration rules (names, arities, nullability, `GeoType` generics), the public `functions`/`functions_nullable` modules, and scalar PostGIS 3.x coverage (accessors, measures, validation, SRS, output).

### Modified Capabilities

(none — no existing specifications in `openspec/specs/`)

## Impact

- `src/functions.rs`, `src/functions_nullable.rs` — regenerated from the shared generator; public API is additive.
- `src/sql_types.rs` — possible addition of generator helper items (no changes to `Geometry`/`Geography`/`GeoType`).
- New grouped integration tests (`tests/scalar_*_test.rs`, following the existing `tests/geom_accessors_functions_test.rs` pattern), environment — docker `postgis/postgis:15-3.3`.
- README — section on covered SQL functions; rustdoc on every function.
- Dependencies: none new. Minimum PostGIS version for the new set — 3.2+ (`ST_FrechetDistance`), verified on 3.3.
