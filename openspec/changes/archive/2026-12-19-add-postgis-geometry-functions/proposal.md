# Proposal

## Why

Wave 1 (archived `2026-12-10-add-postgis-scalar-functions`) added the 72 scalar declarations and the macro-generator mechanism. The remaining coverage gap versus the PostGIS 3.4 reference is geometry-returning functions plus a few leftover scalars: a full `pg_proc` inventory of the test environment (PostGIS 3.3.4) shows 156 supported-by-this-change SQL names not yet bound. Geometry-returning functions are the natural second wave: they exercise the same generator, introduce the `Geometry`/`Geography` result types and the decode-typing rules, and complete the everyday API (constructors, transforms, processing, linear referencing).

## What Changes

156 PostGIS SQL names are added (204 Rust declarations across arities) in seven groups (exact signatures — in the delta-spec):

- **Geometry constructors (parsing), 38 names / 63 declarations**: text/WKB/GML/KML/GeoJSON/GeoHash parsers and their per-type variants (`ST_GeomFromText`(+`_srid`), `ST_PointFromWKB`(+`_srid`), `ST_GeogFromText`, …).
- **Geometry constructors (direct and grid), 21 names / 23 declarations**: `ST_Point`(+`_srid`), `ST_PointZ/M/ZM`, `ST_MakeEnvelope`, `ST_MakePolygon`, `ST_TileEnvelope`, `ST_Hexagon`/`ST_Square`, `ST_Multi`, `ST_Polygon`, `ST_AddPoint`(+index), `ST_SetPoint`, `ST_RemovePoint`, `ST_ExteriorRing`, `ST_GeometryN`, `ST_InteriorRingN`, `ST_PointN`, `ST_PatchN`, `ST_Points`, `ST_PointOnSurface`, `ST_PointInsideCircle`.
- **Linear referencing, 13 names / 14 declarations**: `ST_LineInterpolatePoint(s)`, `ST_3DLineInterpolatePoint`, `ST_LineLocatePoint`, `ST_LineSubstring`, `ST_LocateAlong`, `ST_LocateBetween(Elevations)`, `ST_AddMeasure`, `ST_FilterByM`, `ST_GeneratePoints`, `ST_InterpolatePoint`, `ST_Project`.
- **Transform and coordinate operations, 22 names / 34 declarations**: `ST_Transform` (4 arities), `ST_SetSRID` (generic), `ST_Affine` (2 arities), `ST_Rotate`/`ST_RotateX/Y/Z`, `ST_Scale` (4 arities), `ST_Translate`(+z), `ST_TransScale`, `ST_Force2D/3D/3DM/3DZ/4D`, `ST_ForceSFS`, `ST_FlipCoordinates`, `ST_QuantizeCoordinates`, `ST_ReducePrecision`, `ST_ShiftLongitude`, `ST_Scroll`, `ST_WrapX`.
- **Geometry processing, 54 names / 63 declarations**: `ST_Intersection` (generic + gridsize), `ST_Union`(+gridsize), `ST_Difference`, `ST_SymDifference`, `ST_SymmetricDifference`, `ST_MakeLine`, `ST_Collect`, `ST_Simplify`(+`PreserveTopology`/`PolygonHull`/`VW`), `ST_MakeValid`(+params), `ST_ConcaveHull`, `ST_ConvexHull`, `ST_OrientedEnvelope`, `ST_Envelope`, `ST_VoronoiPolygons/Lines`, `ST_DelaunayTriangles`, `ST_TriangulatePolygon`, `ST_BuildArea`, `ST_Node`, `ST_Normalize`, `ST_Reverse`, `ST_Snap`, `ST_SnapToGrid` (4 arities), `ST_CleanGeometry`, collection ops (`ST_CollectionExtract/Homogenize`, `ST_ForceCollection`, `ST_ForcePolygonCW/CCW`, `ST_ForceRHR`), `ST_SharedPaths`, `ST_Split`, `ST_UnaryUnion`, `ST_MinimumBoundingCircle`, `ST_MinimumClearanceLine`, `ST_GeometricMedian`, `ST_ChaikinSmoothing`, `ST_Boundary`, `ST_BoundingDiagonal`, `ST_Centroid`, `ST_StartPoint`/`ST_EndPoint`/`ST_ClosestPoint`/`ST_3DClosestPoint`, `ST_LongestLine`/`ST_ShortestLine`/`ST_3DLongestLine`/`ST_3DShortestLine`, `ST_SetEffectiveArea`, `ST_RemoveRepeatedPoints`.
- **Distance-based predicates, 5 names / 5 declarations**: `ST_DFullyWithin`, `ST_3DDFullyWithin`, `ST_3DDWithin`, `ST_IsPolygonCW/CCW`.
- **Scalar measurement completion, 3 names / 3 declarations**: `ST_Area2D`, `ST_Length2DSpheroid`, `ST_NumPatches`.

Mechanism: the wave-1 generator (`src/function_macros.rs`) is extended with seven group macros; the two `G: GeoType`-generic declarations (`st_set_srid`, `st_intersection`) are hand-written in both modules (design D1). Geometry-returning declarations get concrete decode types (`Point`/`LineString`/`Polygon`) only where PostGIS guarantees the result class, `GeometryContainer` otherwise (design D4, spec "Geometry return typing").

Out of scope (recorded in design D6): curve-specific functions, deprecated aliases, niche formats (TWKB/MARC21/X3D/FlatGeobuf/MVT), trajectory/CPA, pure aggregates and `geometry[]` overloads, Box2D/Box3D returns, SRF/record returns, json/jsonb overloads, and `ST_SwapOrdinates` (`cstring` parameter).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `postgis-sql-functions`: extended with geometry-returning coverage — seven new normative tables (constructors, linear referencing, transforms, processing, predicates, measures), the geometry return-typing requirement, and the API-manifest contract for the new names.

## Impact

- `src/function_macros.rs` — seven new group macros; `src/functions.rs` / `src/functions_nullable.rs` — additive declarations plus two hand-written generic ones. Public API is purely additive; `tests/legacy_api_compat_probe.rs` stays green.
- New grouped integration tests (`tests/geom_*_test.rs`, wave-1 pattern), environment — docker `postgis/postgis:15-3.3`.
- README — "Supported functions" extended per group; rustdoc on every declaration.
- Dependencies: none new. All 156 names verified present in PostGIS 3.3.4; per-function availability floors above 3.0 are checked against the 3.4 manual during implementation (design D8).
