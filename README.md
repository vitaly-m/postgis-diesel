# PostGIS Diesel

Extension for Diesel framework to support [PostGIS types](https://postgis.net/). It provides support for both the `postgres` and, optionally, the `sqlite` backends. While the former is enabled by default with the `postgres` feature, the latter requires the `sqlite` feature to be enabled.

## Supported functions

Every SQL function is exposed in two flavours: `postgis_diesel::functions` (NOT NULL results) and `postgis_diesel::functions_nullable` (nullable results). Rust names are `st_` + snake_case of the SQL name; each additional optional-parameter arity is a separate function with a suffix (`_maxdd`, `_flags`, `_endian`, `_encoding`, `_rel`, `_precision`, `_format`, `_maxchars`, `_densify`, `_3pts`, `_4pts`, `_options`). The complete generated API is listed in the rustdoc of those two modules.

The minimum supported PostGIS version is **3.0**; the functions marked with asterisks in the lists below require a newer PostGIS (see the footnotes).

Links point to the [PostGIS 3.4 manual](https://postgis.net/docs/manual-3.4/).

- **Spatial relationships and processing**: [ST_3DIntersects](https://postgis.net/docs/manual-3.4/ST_3DIntersects.html), [ST_Buffer](https://postgis.net/docs/manual-3.4/ST_Buffer.html), [ST_Contains](https://postgis.net/docs/manual-3.4/ST_Contains.html), [ST_ContainsProperly](https://postgis.net/docs/manual-3.4/ST_ContainsProperly.html), [ST_CoveredBy](https://postgis.net/docs/manual-3.4/ST_CoveredBy.html), [ST_Covers](https://postgis.net/docs/manual-3.4/ST_Covers.html), [ST_Crosses](https://postgis.net/docs/manual-3.4/ST_Crosses.html), [ST_Disjoint](https://postgis.net/docs/manual-3.4/ST_Disjoint.html), [ST_DWithin](https://postgis.net/docs/manual-3.4/ST_DWithin.html), [ST_Equals](https://postgis.net/docs/manual-3.4/ST_Equals.html), [ST_Intersects](https://postgis.net/docs/manual-3.4/ST_Intersects.html), [ST_LineCrossingDirection](https://postgis.net/docs/manual-3.4/ST_LineCrossingDirection.html), [ST_OrderingEquals](https://postgis.net/docs/manual-3.4/ST_OrderingEquals.html), [ST_Overlaps](https://postgis.net/docs/manual-3.4/ST_Overlaps.html), [ST_Relate](https://postgis.net/docs/manual-3.4/ST_Relate.html), [ST_RelateMatch](https://postgis.net/docs/manual-3.4/ST_RelateMatch.html), [ST_Segmentize](https://postgis.net/docs/manual-3.4/ST_Segmentize.html), [ST_Subdivide](https://postgis.net/docs/manual-3.4/ST_Subdivide.html), [ST_Touches](https://postgis.net/docs/manual-3.4/ST_Touches.html), [ST_Within](https://postgis.net/docs/manual-3.4/ST_Within.html), [ST_X](https://postgis.net/docs/manual-3.4/ST_X.html), [ST_Y](https://postgis.net/docs/manual-3.4/ST_Y.html)
- **Accessors and SRS**: [ST_CoordDim](https://postgis.net/docs/manual-3.4/ST_CoordDim.html), [ST_Dimension](https://postgis.net/docs/manual-3.4/ST_Dimension.html), [ST_GeometryType](https://postgis.net/docs/manual-3.4/ST_GeometryType.html), [ST_IsClosed](https://postgis.net/docs/manual-3.4/ST_IsClosed.html), [ST_IsCollection](https://postgis.net/docs/manual-3.4/ST_IsCollection.html), [ST_IsEmpty](https://postgis.net/docs/manual-3.4/ST_IsEmpty.html), [ST_IsRing](https://postgis.net/docs/manual-3.4/ST_IsRing.html), [ST_IsSimple](https://postgis.net/docs/manual-3.4/ST_IsSimple.html), [ST_M](https://postgis.net/docs/manual-3.4/ST_M.html), [ST_NDims](https://postgis.net/docs/manual-3.4/ST_NDims.html), [ST_NPoints](https://postgis.net/docs/manual-3.4/ST_NPoints.html), [ST_NRings](https://postgis.net/docs/manual-3.4/ST_NRings.html), [ST_NumGeometries](https://postgis.net/docs/manual-3.4/ST_NumGeometries.html), [ST_NumInteriorRing](https://postgis.net/docs/manual-3.4/ST_NumInteriorRing.html), [ST_NumInteriorRings](https://postgis.net/docs/manual-3.4/ST_NumInteriorRings.html), [ST_NumPoints](https://postgis.net/docs/manual-3.4/ST_NumPoints.html), [ST_SRID](https://postgis.net/docs/manual-3.4/ST_SRID.html), [ST_Z](https://postgis.net/docs/manual-3.4/ST_Z.html), [ST_Zmflag](https://postgis.net/docs/manual-3.4/ST_Zmflag.html)
- **Measurements**: [ST_3DDistance](https://postgis.net/docs/manual-3.4/ST_3DDistance.html), [ST_3DLength](https://postgis.net/docs/manual-3.4/ST_3DLength.html), [ST_3DMaxDistance](https://postgis.net/docs/manual-3.4/ST_3DMaxDistance.html), [ST_3DPerimeter](https://postgis.net/docs/manual-3.4/ST_3DPerimeter.html), [ST_Angle](https://postgis.net/docs/manual-3.4/ST_Angle.html), [ST_Area](https://postgis.net/docs/manual-3.4/ST_Area.html), [ST_Azimuth](https://postgis.net/docs/manual-3.4/ST_Azimuth.html), [ST_Distance](https://postgis.net/docs/manual-3.4/ST_Distance.html), [ST_DistanceSphere](https://postgis.net/docs/manual-3.4/ST_DistanceSphere.html), [ST_DistanceSpheroid](https://postgis.net/docs/manual-3.4/ST_Distance_Spheroid.html), [ST_FrechetDistance](https://postgis.net/docs/manual-3.4/ST_FrechetDistance.html)\*\*, [ST_HausdorffDistance](https://postgis.net/docs/manual-3.4/ST_HausdorffDistance.html), [ST_Length](https://postgis.net/docs/manual-3.4/ST_Length.html), [ST_Length2D](https://postgis.net/docs/manual-3.4/ST_Length2D.html), [ST_LengthSpheroid](https://postgis.net/docs/manual-3.4/ST_Length_Spheroid.html), [ST_MaxDistance](https://postgis.net/docs/manual-3.4/ST_MaxDistance.html), [ST_MinimumClearance](https://postgis.net/docs/manual-3.4/ST_MinimumClearance.html), [ST_Perimeter](https://postgis.net/docs/manual-3.4/ST_Perimeter.html), [ST_Perimeter2D](https://postgis.net/docs/manual-3.4/ST_Perimeter2D.html)
- **Validation**: [ST_IsValid](https://postgis.net/docs/manual-3.4/ST_IsValid.html), [ST_IsValidReason](https://postgis.net/docs/manual-3.4/ST_IsValidReason.html)
- **Output formats**: [ST_AsBinary](https://postgis.net/docs/manual-3.4/ST_AsBinary.html), [ST_AsEncodedPolyline](https://postgis.net/docs/manual-3.4/ST_AsEncodedPolyline.html), [ST_AsEWKB](https://postgis.net/docs/manual-3.4/ST_AsEWKB.html), [ST_AsEWKT](https://postgis.net/docs/manual-3.4/ST_AsEWKT.html), [ST_AsGeoJSON](https://postgis.net/docs/manual-3.4/ST_AsGeoJSON.html), [ST_AsGML](https://postgis.net/docs/manual-3.4/ST_AsGML.html), [ST_AsHEXEWKB](https://postgis.net/docs/manual-3.4/ST_AsHEXEWKB.html), [ST_AsKML](https://postgis.net/docs/manual-3.4/ST_AsKML.html), [ST_AsLatLonText](https://postgis.net/docs/manual-3.4/ST_AsLatLonText.html), [ST_AsSVG](https://postgis.net/docs/manual-3.4/ST_AsSVG.html), [ST_AsText](https://postgis.net/docs/manual-3.4/ST_AsText.html), [ST_GeoHash](https://postgis.net/docs/manual-3.4/ST_GeoHash.html)
- **Geometry constructors (parsing)**: [ST_GeogFromText](https://postgis.net/docs/manual-3.4/ST_GeogFromText.html), [ST_GeogFromWKB](https://postgis.net/docs/manual-3.4/ST_GeogFromWKB.html), [ST_GeographyFromText](https://postgis.net/docs/manual-3.4/ST_GeographyFromText.html), [ST_GeomCollFromText](https://postgis.net/docs/manual-3.4/ST_GeomCollFromText.html), [ST_GeomCollFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html)†, [ST_GeomFromEWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromEWKB.html), [ST_GeomFromEWKT](https://postgis.net/docs/manual-3.4/ST_GeomFromEWKT.html), [ST_GeomFromGML](https://postgis.net/docs/manual-3.4/ST_GeomFromGML.html), [ST_GeomFromGeoHash](https://postgis.net/docs/manual-3.4/ST_GeomFromGeoHash.html), [ST_GeomFromGeoJSON](https://postgis.net/docs/manual-3.4/ST_GeomFromGeoJSON.html), [ST_GeomFromKML](https://postgis.net/docs/manual-3.4/ST_GeomFromKML.html), [ST_GeomFromText](https://postgis.net/docs/manual-3.4/ST_GeomFromText.html), [ST_GeomFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html), [ST_GeometryFromText](https://postgis.net/docs/manual-3.4/ST_GeometryFromText.html), [ST_LineFromEncodedPolyline](https://postgis.net/docs/manual-3.4/ST_LineFromEncodedPolyline.html), [ST_LineFromMultiPoint](https://postgis.net/docs/manual-3.4/ST_LineFromMultiPoint.html), [ST_LineFromText](https://postgis.net/docs/manual-3.4/ST_LineFromText.html), [ST_LineFromWKB](https://postgis.net/docs/manual-3.4/ST_LineFromWKB.html), [ST_LinestringFromWKB](https://postgis.net/docs/manual-3.4/ST_LinestringFromWKB.html), [ST_MLineFromText](https://postgis.net/docs/manual-3.4/ST_MLineFromText.html), [ST_MLineFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html)†, [ST_MPointFromText](https://postgis.net/docs/manual-3.4/ST_MPointFromText.html), [ST_MPointFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html)†, [ST_MPolyFromText](https://postgis.net/docs/manual-3.4/ST_MPolyFromText.html), [ST_MPolyFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html)†, [ST_MultiLineFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html)†, [ST_MultiLineStringFromText](https://postgis.net/docs/manual-3.4/ST_MLineFromText.html)†, [ST_MultiPointFromText](https://postgis.net/docs/manual-3.4/ST_MPointFromText.html)†, [ST_MultiPointFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html)†, [ST_MultiPolyFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html)†, [ST_MultiPolygonFromText](https://postgis.net/docs/manual-3.4/ST_MPolyFromText.html)†, [ST_PointFromGeoHash](https://postgis.net/docs/manual-3.4/ST_PointFromGeoHash.html), [ST_PointFromText](https://postgis.net/docs/manual-3.4/ST_PointFromText.html), [ST_PointFromWKB](https://postgis.net/docs/manual-3.4/ST_PointFromWKB.html), [ST_PolyFromText](https://postgis.net/docs/manual-3.4/ST_GeomFromText.html)†, [ST_PolyFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html)†, [ST_PolygonFromText](https://postgis.net/docs/manual-3.4/ST_PolygonFromText.html), [ST_PolygonFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html)†
- **Geometry constructors (direct and grid)**: [ST_AddPoint](https://postgis.net/docs/manual-3.4/ST_AddPoint.html), [ST_ExteriorRing](https://postgis.net/docs/manual-3.4/ST_ExteriorRing.html), [ST_GeometryN](https://postgis.net/docs/manual-3.4/ST_GeometryN.html), [ST_Hexagon](https://postgis.net/docs/manual-3.4/ST_Hexagon.html)\*, [ST_InteriorRingN](https://postgis.net/docs/manual-3.4/ST_InteriorRingN.html), [ST_MakeEnvelope](https://postgis.net/docs/manual-3.4/ST_MakeEnvelope.html), [ST_MakePolygon](https://postgis.net/docs/manual-3.4/ST_MakePolygon.html), [ST_Multi](https://postgis.net/docs/manual-3.4/ST_Multi.html), [ST_PatchN](https://postgis.net/docs/manual-3.4/ST_PatchN.html), [ST_Point](https://postgis.net/docs/manual-3.4/ST_Point.html), [ST_PointInsideCircle](https://postgis.net/docs/manual-3.4/ST_PointInsideCircle.html), [ST_PointM](https://postgis.net/docs/manual-3.4/ST_PointM.html), [ST_PointN](https://postgis.net/docs/manual-3.4/ST_PointN.html), [ST_PointOnSurface](https://postgis.net/docs/manual-3.4/ST_PointOnSurface.html), [ST_PointZ](https://postgis.net/docs/manual-3.4/ST_PointZ.html), [ST_PointZM](https://postgis.net/docs/manual-3.4/ST_PointZM.html), [ST_Points](https://postgis.net/docs/manual-3.4/ST_Points.html), [ST_Polygon](https://postgis.net/docs/manual-3.4/ST_Polygon.html), [ST_SetPoint](https://postgis.net/docs/manual-3.4/ST_SetPoint.html), [ST_Square](https://postgis.net/docs/manual-3.4/ST_Square.html)\*, [ST_TileEnvelope](https://postgis.net/docs/manual-3.4/ST_TileEnvelope.html)
- **Linear referencing**: [ST_3DLineInterpolatePoint](https://postgis.net/docs/manual-3.4/ST_3DLineInterpolatePoint.html), [ST_AddMeasure](https://postgis.net/docs/manual-3.4/ST_AddMeasure.html), [ST_FilterByM](https://postgis.net/docs/manual-3.4/ST_FilterByM.html), [ST_GeneratePoints](https://postgis.net/docs/manual-3.4/ST_GeneratePoints.html), [ST_InterpolatePoint](https://postgis.net/docs/manual-3.4/ST_InterpolatePoint.html), [ST_LineInterpolatePoint](https://postgis.net/docs/manual-3.4/ST_LineInterpolatePoint.html), [ST_LineInterpolatePoints](https://postgis.net/docs/manual-3.4/ST_LineInterpolatePoints.html), [ST_LineLocatePoint](https://postgis.net/docs/manual-3.4/ST_LineLocatePoint.html), [ST_LineSubstring](https://postgis.net/docs/manual-3.4/ST_LineSubstring.html), [ST_LocateAlong](https://postgis.net/docs/manual-3.4/ST_LocateAlong.html), [ST_LocateBetween](https://postgis.net/docs/manual-3.4/ST_LocateBetween.html), [ST_LocateBetweenElevations](https://postgis.net/docs/manual-3.4/ST_LocateBetweenElevations.html), [ST_Project](https://postgis.net/docs/manual-3.4/ST_Project.html)
- **Transform and coordinate operations**: [ST_Affine](https://postgis.net/docs/manual-3.4/ST_Affine.html), [ST_FlipCoordinates](https://postgis.net/docs/manual-3.4/ST_FlipCoordinates.html), [ST_Force2D](https://postgis.net/docs/manual-3.4/ST_Force2D.html), [ST_Force3D](https://postgis.net/docs/manual-3.4/ST_Force_3D.html), [ST_Force3DM](https://postgis.net/docs/manual-3.4/ST_Force_3DM.html), [ST_Force3DZ](https://postgis.net/docs/manual-3.4/ST_Force_3DZ.html), [ST_Force4D](https://postgis.net/docs/manual-3.4/ST_Force_4D.html), [ST_ForceSFS](https://postgis.net/docs/manual-3.4/ST_ForceSFS.html), [ST_QuantizeCoordinates](https://postgis.net/docs/manual-3.4/ST_QuantizeCoordinates.html), [ST_ReducePrecision](https://postgis.net/docs/manual-3.4/ST_ReducePrecision.html)\*, [ST_Rotate](https://postgis.net/docs/manual-3.4/ST_Rotate.html), [ST_RotateX](https://postgis.net/docs/manual-3.4/ST_RotateX.html), [ST_RotateY](https://postgis.net/docs/manual-3.4/ST_RotateY.html), [ST_RotateZ](https://postgis.net/docs/manual-3.4/ST_RotateZ.html), [ST_Scale](https://postgis.net/docs/manual-3.4/ST_Scale.html), [ST_Scroll](https://postgis.net/docs/manual-3.4/ST_Scroll.html)\*\*, [ST_SetSRID](https://postgis.net/docs/manual-3.4/ST_SetSRID.html), [ST_ShiftLongitude](https://postgis.net/docs/manual-3.4/ST_ShiftLongitude.html), [ST_TransScale](https://postgis.net/docs/manual-3.4/ST_TransScale.html), [ST_Transform](https://postgis.net/docs/manual-3.4/ST_Transform.html), [ST_Translate](https://postgis.net/docs/manual-3.4/ST_Translate.html), [ST_WrapX](https://postgis.net/docs/manual-3.4/ST_WrapX.html)
- **Geometry processing**: [ST_3DClosestPoint](https://postgis.net/docs/manual-3.4/ST_3DClosestPoint.html), [ST_3DLongestLine](https://postgis.net/docs/manual-3.4/ST_3DLongestLine.html), [ST_3DShortestLine](https://postgis.net/docs/manual-3.4/ST_3DShortestLine.html), [ST_Boundary](https://postgis.net/docs/manual-3.4/ST_Boundary.html), [ST_BoundingDiagonal](https://postgis.net/docs/manual-3.4/ST_BoundingDiagonal.html), [ST_BuildArea](https://postgis.net/docs/manual-3.4/ST_BuildArea.html), [ST_Centroid](https://postgis.net/docs/manual-3.4/ST_Centroid.html), [ST_ChaikinSmoothing](https://postgis.net/docs/manual-3.4/ST_ChaikinSmoothing.html), ST_CleanGeometry‡, [ST_ClosestPoint](https://postgis.net/docs/manual-3.4/ST_ClosestPoint.html), [ST_Collect](https://postgis.net/docs/manual-3.4/ST_Collect.html), [ST_CollectionExtract](https://postgis.net/docs/manual-3.4/ST_CollectionExtract.html), [ST_CollectionHomogenize](https://postgis.net/docs/manual-3.4/ST_CollectionHomogenize.html), [ST_ConcaveHull](https://postgis.net/docs/manual-3.4/ST_ConcaveHull.html), [ST_ConvexHull](https://postgis.net/docs/manual-3.4/ST_ConvexHull.html), [ST_DelaunayTriangles](https://postgis.net/docs/manual-3.4/ST_DelaunayTriangles.html), [ST_Difference](https://postgis.net/docs/manual-3.4/ST_Difference.html), [ST_EndPoint](https://postgis.net/docs/manual-3.4/ST_EndPoint.html), [ST_Envelope](https://postgis.net/docs/manual-3.4/ST_Envelope.html), [ST_ForceCollection](https://postgis.net/docs/manual-3.4/ST_Force_Collection.html), [ST_ForcePolygonCCW](https://postgis.net/docs/manual-3.4/ST_ForcePolygonCCW.html), [ST_ForcePolygonCW](https://postgis.net/docs/manual-3.4/ST_ForcePolygonCW.html), [ST_ForceRHR](https://postgis.net/docs/manual-3.4/ST_ForceRHR.html), [ST_GeometricMedian](https://postgis.net/docs/manual-3.4/ST_GeometricMedian.html), [ST_Intersection](https://postgis.net/docs/manual-3.4/ST_Intersection.html), [ST_LongestLine](https://postgis.net/docs/manual-3.4/ST_LongestLine.html), [ST_MakeLine](https://postgis.net/docs/manual-3.4/ST_MakeLine.html), [ST_MakeValid](https://postgis.net/docs/manual-3.4/ST_MakeValid.html), [ST_MinimumBoundingCircle](https://postgis.net/docs/manual-3.4/ST_MinimumBoundingCircle.html), [ST_MinimumClearanceLine](https://postgis.net/docs/manual-3.4/ST_MinimumClearanceLine.html), [ST_Node](https://postgis.net/docs/manual-3.4/ST_Node.html), [ST_Normalize](https://postgis.net/docs/manual-3.4/ST_Normalize.html), [ST_OrientedEnvelope](https://postgis.net/docs/manual-3.4/ST_OrientedEnvelope.html), [ST_RemovePoint](https://postgis.net/docs/manual-3.4/ST_RemovePoint.html), [ST_RemoveRepeatedPoints](https://postgis.net/docs/manual-3.4/ST_RemoveRepeatedPoints.html), [ST_Reverse](https://postgis.net/docs/manual-3.4/ST_Reverse.html), [ST_SetEffectiveArea](https://postgis.net/docs/manual-3.4/ST_SetEffectiveArea.html), [ST_SharedPaths](https://postgis.net/docs/manual-3.4/ST_SharedPaths.html), [ST_ShortestLine](https://postgis.net/docs/manual-3.4/ST_ShortestLine.html), [ST_Simplify](https://postgis.net/docs/manual-3.4/ST_Simplify.html), [ST_SimplifyPolygonHull](https://postgis.net/docs/manual-3.4/ST_SimplifyPolygonHull.html)\*\*\*, [ST_SimplifyPreserveTopology](https://postgis.net/docs/manual-3.4/ST_SimplifyPreserveTopology.html), [ST_SimplifyVW](https://postgis.net/docs/manual-3.4/ST_SimplifyVW.html), [ST_Snap](https://postgis.net/docs/manual-3.4/ST_Snap.html), [ST_SnapToGrid](https://postgis.net/docs/manual-3.4/ST_SnapToGrid.html), [ST_Split](https://postgis.net/docs/manual-3.4/ST_Split.html), [ST_StartPoint](https://postgis.net/docs/manual-3.4/ST_StartPoint.html), [ST_SymDifference](https://postgis.net/docs/manual-3.4/ST_SymDifference.html), [ST_SymmetricDifference](https://postgis.net/docs/manual-3.4/ST_SymDifference.html)†, [ST_TriangulatePolygon](https://postgis.net/docs/manual-3.4/ST_TriangulatePolygon.html)\*\*\*, [ST_UnaryUnion](https://postgis.net/docs/manual-3.4/ST_UnaryUnion.html), [ST_Union](https://postgis.net/docs/manual-3.4/ST_Union.html), [ST_VoronoiLines](https://postgis.net/docs/manual-3.4/ST_VoronoiLines.html), [ST_VoronoiPolygons](https://postgis.net/docs/manual-3.4/ST_VoronoiPolygons.html)
- **Distance-based predicates**: [ST_3DDFullyWithin](https://postgis.net/docs/manual-3.4/ST_3DDFullyWithin.html), [ST_3DDWithin](https://postgis.net/docs/manual-3.4/ST_3DDWithin.html), [ST_DFullyWithin](https://postgis.net/docs/manual-3.4/ST_DFullyWithin.html), [ST_IsPolygonCCW](https://postgis.net/docs/manual-3.4/ST_IsPolygonCCW.html), [ST_IsPolygonCW](https://postgis.net/docs/manual-3.4/ST_IsPolygonCW.html)
- **Measurement completion**: ST_Area2D‡, ST_Length2DSpheroid‡, [ST_NumPatches](https://postgis.net/docs/manual-3.4/ST_NumPatches.html)

\* `ST_Hexagon`, `ST_Square`, `ST_ReducePrecision` require PostGIS ≥ 3.1.
\*\* `ST_FrechetDistance` (and its `_densify` arity), `ST_Scroll` require PostGIS ≥ 3.2.
\*\*\* `ST_SimplifyPolygonHull`, `ST_TriangulatePolygon` require PostGIS ≥ 3.3.
† Legacy name with no dedicated page in the PostGIS 3.4 manual; the link points to the documented function it aliases or wraps (verified against the PostGIS 3.3.4 SQL definitions).
‡ No dedicated page in the PostGIS manuals (3.0–3.4 checked); the binding maps to the SQL function of the same name, verified present in the PostGIS 3.3.4 test environment.

## Example of Usage

To ensure that the `Geometry` type is in scope, read [this guide] and add `postgis_diesel::sql_types::*`
to the import_types key in your `diesel.toml` file.

Assume that the table is defined like this:

```sql
CREATE EXTENSION IF NOT EXISTS postgis;
CREATE TABLE geometry_samples
(
    id         SERIAL                    PRIMARY KEY,
    point      geometry(Point,4326)      NOT NULL,
    linestring geometry(Linestring,4326) NOT NULL
);
```

Or, if you are using `sqlite`, like this:

```sql
CREATE TABLE geometry_samples
(
    id         SERIAL                    PRIMARY KEY,
    point      BLOB                      NOT NULL,
    linestring BLOB                      NOT NULL
);
```

Then Rust code (with either backends) may look like this:

```rust
use postgis_diesel::operators::*;
use postgis_diesel::types::*;
use diesel::prelude::*;

#[derive(Insertable)]
#[diesel(table_name = geometry_samples)]
struct NewGeometrySample {
    point: Point,
    linestring: LineString<Point>,
}

#[derive(Queryable)]
struct GeometrySample {
    id: i32,
    point: Point,
    linestring: LineString<Point>,
}

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geometry_samples (id) {
        id -> Int4,
        point -> Geometry,
        linestring -> Geometry,
    }
}
```

See [integration test](tests/integration_test.rs) for more complete example.

[this guide]: http://diesel.rs/guides/configuring-diesel-cli/

## How to Remove Automatically Generated Types From Schema

1. Generate schema file with diesel `print-schema > src/full_schema.rs`.
2. Remove not required SQL types from it and save to `src/schema.rs`.
3. Run `diff -U6 src/full_schema.rs src/schema.rs > src/schema.patch`.
4. Add `patch_file = "src/schema.patch"` to diesel.toml.
5. Remove `src/full_schema.rs`, check that `diesel print-schema > src/schema.rs` will not add Geometry type.

Example of patch file:

```diff
@@ -1,12 +1,9 @@
 // @generated automatically by Diesel CLI.
 
 pub mod sql_types {
-    #[derive(diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
-    #[diesel(postgres_type(name = "geometry"))]
-    pub struct Geometry;
 
     #[derive(diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
     #[diesel(postgres_type(name = "intensity"))]
     pub struct Intensity;
 
     #[derive(diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
@@ -52,13 +49,12 @@
 
 diesel::table! {
     use diesel::sql_types::*;
     use postgis_diesel::sql_types::*;
     use super::sql_types::Intensity;
     use super::sql_types::Triggermethod;
-    use super::sql_types::Geometry;
 
     laps (activity_id, started_at, manual_track) {
         activity_id -> Uuid,
         started_at -> Timestamptz,
         total_time_seconds -> Float8,
         distance_meters -> Float8,
```

## How to Run Tests

1. Start Postgis DB

```sh
docker compose up
```

2. Run tests

```sh
cargo test
```

## Benchmarking and profiling

The `benches/` directory measures the from-DB / to-DB transformation without any
database engine access (the SQLite round-trip uses an in-process `:memory:`
connection). All workflows below run from the repository root.

> **Note:** the `__bench_internals` feature exposes crate internals to bench and
> budget-test targets. It is unstable and excluded from the semver contract —
> it may change or disappear in any release.

### Criterion benches

`--quick` reduces each benchmark to 100 samples for a fast indicative run; drop
it for full criterion statistics. Results are written to `target/criterion/`.

```sh
# EWKB read/write matrix (pure transformation, no database)
cargo bench --features __bench_internals --bench ewkb_transform -- --quick

# GeoJSON serialize/deserialize matrix
cargo bench --features serde_geojson --bench geojson_transform -- --quick

# Diesel round-trip over in-process :memory: SQLite
cargo bench --features sqlite,__bench_internals --bench sqlite_roundtrip -- --quick
```

### Allocation-budget tests

Exact heap-allocation counts per operation, asserted against the normative
budget table. The counter is process-wide, so the tests must run serialized:

```sh
cargo test --features __bench_internals,serde_geojson --test alloc_budget_test -- --test-threads=1
```

### Per-site allocation attribution (dhat)

`alloc_dhat` runs a fixed EWKB read + write workload under the dhat heap
profiler. Run it from a scratch directory — the `dhat-heap.json` report lands in
the process's working directory:

```sh
cargo bench --features __bench_internals --bench alloc_dhat --no-run
# prints the binary path; run it from wherever you want the JSON to land
./target/release/deps/alloc_dhat-<hash>
```

View the JSON in the DHAT viewer (`dh_view.html`) — no install required, the
file is loaded client-side and never uploaded:
<https://nnethercote.github.io/dh_view/dh_view.html>

### CPU flamegraphs

Prerequisites (optional, not part of this repository): `perf` and the
`cargo-flamegraph` tool — the crate is named `flamegraph`:

```sh
cargo install flamegraph
```

Capture a flamegraph of the EWKB bench (10 seconds of profiling):

```sh
CARGO_PROFILE_RELEASE_DEBUG=1 cargo flamegraph \
  --features __bench_internals --bench ewkb_transform -- --profile-time 10
```

Alternative without `perf`: [samply](https://github.com/mstange/samply)
(`cargo install samply`) records the same bench and opens an interactive profile:

```sh
samply record cargo bench --features __bench_internals --bench ewkb_transform -- --profile-time 10
```
