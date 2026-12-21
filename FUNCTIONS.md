# Function Catalog

Every SQL function this crate declares, in the thirteen PostGIS-manual categories, with its Rust binding name(s), the minimum PostGIS version it needs, and a one-line description taken from the official PostGIS 3.4 manual.

Every SQL function is exposed in two flavours: `postgis_diesel::functions` (NOT NULL results) and `postgis_diesel::functions_nullable` (nullable results). The *Rust* column lists all Rust declaration names of that SQL name, comma-separated.

Rust names are `st_` + snake_case of the SQL name; each additional optional-parameter arity is a separate function with a suffix (`_maxdd`, `_flags`, `_endian`, `_encoding`, `_rel`, `_precision`, `_format`, `_maxchars`, `_densify`, `_3pts`, `_4pts`, `_options`).

The minimum supported PostGIS version is **3.0**; *Since* gives the minimum version a function needs. Links point to the [PostGIS 3.4 manual](https://postgis.net/docs/manual-3.4/).

*Since* legend: the cell is the version the function became available in per the official documentation — the manual-3.4 page's "Availability:" line, else the oldest archived manual documenting the function (pages with rename notes are traced under the old name). "≤1.4" means the function is documented in manual-1.4, the oldest archived manual. A parenthetical in the cell names a parameter or arity that needs a newer PostGIS than the cell's base version (e.g. `2.0.0 (options: 3.2)`).

## Spatial relationships and processing

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_3DIntersects](https://postgis.net/docs/manual-3.4/ST_3DIntersects.html) | `st_3d_intersects` | 2.0.0 | Tests if two geometries spatially intersect in 3D - only for points, linestrings, polygons, polyhedral surface (area) |
| [ST_Buffer](https://postgis.net/docs/manual-3.4/ST_Buffer.html) | `st_buffer` | ≤1.4 | Computes a geometry covering all points within a given distance from a geometry. |
| [ST_Contains](https://postgis.net/docs/manual-3.4/ST_Contains.html) | `st_contains` | ≤1.4 | Tests if every point of B lies in A, and their interiors have a point in common |
| [ST_ContainsProperly](https://postgis.net/docs/manual-3.4/ST_ContainsProperly.html) | `st_contains_properly` | 1.4.0 | Tests if every point of B lies in the interior of A |
| [ST_CoveredBy](https://postgis.net/docs/manual-3.4/ST_CoveredBy.html) | `st_covered_by` | 1.2.2 | Tests if every point of A lies in B |
| [ST_Covers](https://postgis.net/docs/manual-3.4/ST_Covers.html) | `st_covers` | 1.2.2 | Tests if every point of B lies in A |
| [ST_Crosses](https://postgis.net/docs/manual-3.4/ST_Crosses.html) | `st_crosses` | ≤1.4 | Tests if two geometries have some, but not all, interior points in common |
| [ST_Disjoint](https://postgis.net/docs/manual-3.4/ST_Disjoint.html) | `st_disjoint` | ≤1.4 | Tests if two geometries have no points in common |
| [ST_DWithin](https://postgis.net/docs/manual-3.4/ST_DWithin.html) | `st_d_within` | ≤1.4 | Tests if two geometries are within a given distance |
| [ST_Equals](https://postgis.net/docs/manual-3.4/ST_Equals.html) | `st_equals` | ≤1.4 | Tests if two geometries include the same set of points |
| [ST_Intersects](https://postgis.net/docs/manual-3.4/ST_Intersects.html) | `st_intersects` | ≤1.4 | Tests if two geometries intersect (they have at least one point in common) |
| [ST_LineCrossingDirection](https://postgis.net/docs/manual-3.4/ST_LineCrossingDirection.html) | `st_line_crossing_direction` | 1.4 | Returns a number indicating the crossing behavior of two LineStrings |
| [ST_OrderingEquals](https://postgis.net/docs/manual-3.4/ST_OrderingEquals.html) | `st_ordering_equals` | ≤1.4 | Tests if two geometries represent the same geometry and have points in the same directional order |
| [ST_Overlaps](https://postgis.net/docs/manual-3.4/ST_Overlaps.html) | `st_overlaps` | ≤1.4 | Tests if two geometries have the same dimension and intersect, but each has at least one point not in the other |
| [ST_Relate](https://postgis.net/docs/manual-3.4/ST_Relate.html) | `st_relate_check`, `st_relate`, `st_relate_bnr` | ≤1.4 | Tests if two geometries have a topological relationship matching an Intersection Matrix pattern, or computes their Intersection Matrix |
| [ST_RelateMatch](https://postgis.net/docs/manual-3.4/ST_RelateMatch.html) | `st_relate_match` | 2.0.0 | Tests if a DE-9IM Intersection Matrix matches an Intersection Matrix pattern |
| [ST_Segmentize](https://postgis.net/docs/manual-3.4/ST_Segmentize.html) | `st_segmentize` | 1.2.2 | Returns a modified geometry/geography having no segment longer than a given distance. |
| [ST_Subdivide](https://postgis.net/docs/manual-3.4/ST_Subdivide.html) | `st_subdivide` | 2.2.0 | Computes a rectilinear subdivision of a geometry. |
| [ST_Touches](https://postgis.net/docs/manual-3.4/ST_Touches.html) | `st_touches` | ≤1.4 | Tests if two geometries have at least one point in common, but their interiors do not intersect |
| [ST_Within](https://postgis.net/docs/manual-3.4/ST_Within.html) | `st_within` | ≤1.4 | Tests if every point of A lies in B, and their interiors have a point in common |
| [ST_X](https://postgis.net/docs/manual-3.4/ST_X.html) | `st_x` | ≤1.4 | Returns the X coordinate of a Point. |
| [ST_Y](https://postgis.net/docs/manual-3.4/ST_Y.html) | `st_y` | ≤1.4 | Returns the Y coordinate of a Point. |

## Accessors and SRS

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_CoordDim](https://postgis.net/docs/manual-3.4/ST_CoordDim.html) | `st_coord_dim` | ≤1.4 | Return the coordinate dimension of a geometry. |
| [ST_Dimension](https://postgis.net/docs/manual-3.4/ST_Dimension.html) | `st_dimension` | ≤1.4 | Returns the topological dimension of a geometry. |
| [ST_GeometryType](https://postgis.net/docs/manual-3.4/ST_GeometryType.html) | `st_geometry_type` | ≤1.4 | Returns the SQL-MM type of a geometry as text. |
| [ST_IsClosed](https://postgis.net/docs/manual-3.4/ST_IsClosed.html) | `st_is_closed` | ≤1.4 | Tests if a LineStrings's start and end points are coincident. For a PolyhedralSurface tests if it is closed (volumetric). |
| [ST_IsCollection](https://postgis.net/docs/manual-3.4/ST_IsCollection.html) | `st_is_collection` | 2.0 | Tests if a geometry is a geometry collection type. |
| [ST_IsEmpty](https://postgis.net/docs/manual-3.4/ST_IsEmpty.html) | `st_is_empty` | ≤1.4 | Tests if a geometry is empty. |
| [ST_IsRing](https://postgis.net/docs/manual-3.4/ST_IsRing.html) | `st_is_ring` | ≤1.4 | Tests if a LineString is closed and simple. |
| [ST_IsSimple](https://postgis.net/docs/manual-3.4/ST_IsSimple.html) | `st_is_simple` | ≤1.4 | Tests if a geometry has no points of self-intersection or self-tangency. |
| [ST_M](https://postgis.net/docs/manual-3.4/ST_M.html) | `st_m` | ≤1.4 | Returns the M coordinate of a Point. |
| [ST_NDims](https://postgis.net/docs/manual-3.4/ST_NDims.html) | `st_ndims` | ≤1.4 | Returns the coordinate dimension of a geometry. |
| [ST_NPoints](https://postgis.net/docs/manual-3.4/ST_NPoints.html) | `st_npoints` | ≤1.4 | Returns the number of points (vertices) in a geometry. |
| [ST_NRings](https://postgis.net/docs/manual-3.4/ST_NRings.html) | `st_nrings` | ≤1.4 | Returns the number of rings in a polygonal geometry. |
| [ST_NumGeometries](https://postgis.net/docs/manual-3.4/ST_NumGeometries.html) | `st_num_geometries` | ≤1.4 | Returns the number of elements in a geometry collection. |
| [ST_NumInteriorRing](https://postgis.net/docs/manual-3.4/ST_NumInteriorRing.html) | `st_num_interior_ring` | ≤1.4 | Returns the number of interior rings (holes) of a Polygon. An alias for ST_NumInteriorRings |
| [ST_NumInteriorRings](https://postgis.net/docs/manual-3.4/ST_NumInteriorRings.html) | `st_num_interior_rings` | ≤1.4 | Returns the number of interior rings (holes) of a Polygon. |
| [ST_NumPoints](https://postgis.net/docs/manual-3.4/ST_NumPoints.html) | `st_num_points` | ≤1.4 | Returns the number of points in a LineString or CircularString. |
| [ST_SRID](https://postgis.net/docs/manual-3.4/ST_SRID.html) | `st_srid` | ≤1.4 | Returns the spatial reference identifier for a geometry. |
| [ST_Z](https://postgis.net/docs/manual-3.4/ST_Z.html) | `st_z` | ≤1.4 | Returns the Z coordinate of a Point. |
| [ST_Zmflag](https://postgis.net/docs/manual-3.4/ST_Zmflag.html) | `st_zmflag` | ≤1.4 | Returns a code indicating the ZM coordinate dimension of a geometry. |
| [ST_MemSize](https://postgis.net/docs/manual-3.4/ST_MemSize.html) | `st_mem_size` | ≤1.4 | Returns the amount of memory space a geometry takes. |
| [ST_Summary](https://postgis.net/docs/manual-3.4/ST_Summary.html) | `st_summary` | 1.2.2 | Returns a text summary of the contents of a geometry. |

## Measurements

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_3DDistance](https://postgis.net/docs/manual-3.4/ST_3DDistance.html) | `st_3d_distance` | 2.0.0 | Returns the 3D cartesian minimum distance (based on spatial ref) between two geometries in projected units. |
| [ST_3DLength](https://postgis.net/docs/manual-3.4/ST_3DLength.html) | `st_3d_length` | ≤1.4 | Returns the 3D length of a linear geometry. |
| [ST_3DMaxDistance](https://postgis.net/docs/manual-3.4/ST_3DMaxDistance.html) | `st_3d_max_distance` | 2.0.0 | Returns the 3D cartesian maximum distance (based on spatial ref) between two geometries in projected units. |
| [ST_3DPerimeter](https://postgis.net/docs/manual-3.4/ST_3DPerimeter.html) | `st_3d_perimeter` | ≤1.4 | Returns the 3D perimeter of a polygonal geometry. |
| [ST_Angle](https://postgis.net/docs/manual-3.4/ST_Angle.html) | `st_angle`, `st_angle_3pts`, `st_angle_4pts` | 2.5.0 | Returns the angle between two vectors defined by 3 or 4 points, or 2 lines. |
| [ST_Area](https://postgis.net/docs/manual-3.4/ST_Area.html) | `st_area` | ≤1.4 | Returns the area of a polygonal geometry. |
| [ST_Azimuth](https://postgis.net/docs/manual-3.4/ST_Azimuth.html) | `st_azimuth` | 1.1.0 | Returns the north-based azimuth of a line between two points. |
| [ST_Distance](https://postgis.net/docs/manual-3.4/ST_Distance.html) | `st_distance` | ≤1.4 | Returns the distance between two geometry or geography values. |
| [ST_DistanceSphere](https://postgis.net/docs/manual-3.4/ST_DistanceSphere.html) | `st_distance_sphere` | ≤1.4 | Returns minimum distance in meters between two lon/lat geometries using a spherical earth model. |
| [ST_DistanceSpheroid](https://postgis.net/docs/manual-3.4/ST_Distance_Spheroid.html) | `st_distance_spheroid` | ≤1.4 | Returns the minimum distance between two lon/lat geometries using a spheroidal earth model. |
| [ST_FrechetDistance](https://postgis.net/docs/manual-3.4/ST_FrechetDistance.html) | `st_frechet_distance`, `st_frechet_distance_densify` | 2.4.0 | Returns the Fréchet distance between two geometries. |
| [ST_HausdorffDistance](https://postgis.net/docs/manual-3.4/ST_HausdorffDistance.html) | `st_hausdorff_distance`, `st_hausdorff_distance_densify` | 1.5.0 | Returns the Hausdorff distance between two geometries. |
| [ST_Length](https://postgis.net/docs/manual-3.4/ST_Length.html) | `st_length` | ≤1.4 | Returns the 2D length of a linear geometry. |
| [ST_Length2D](https://postgis.net/docs/manual-3.4/ST_Length2D.html) | `st_length_2d` | ≤1.4 | Returns the 2D length of a linear geometry. Alias for ST_Length |
| [ST_LengthSpheroid](https://postgis.net/docs/manual-3.4/ST_Length_Spheroid.html) | `st_length_spheroid` | 1.2.2 | Returns the 2D or 3D length/perimeter of a lon/lat geometry on a spheroid. |
| [ST_MaxDistance](https://postgis.net/docs/manual-3.4/ST_MaxDistance.html) | `st_max_distance` | 1.5.0 | Returns the 2D largest distance between two geometries in projected units. |
| [ST_MinimumClearance](https://postgis.net/docs/manual-3.4/ST_MinimumClearance.html) | `st_minimum_clearance` | 2.3.0 | Returns the minimum clearance of a geometry, a measure of a geometry's robustness. |
| [ST_Perimeter](https://postgis.net/docs/manual-3.4/ST_Perimeter.html) | `st_perimeter` | ≤1.4 | Returns the length of the boundary of a polygonal geometry or geography. |
| [ST_Perimeter2D](https://postgis.net/docs/manual-3.4/ST_Perimeter2D.html) | `st_perimeter_2d` | ≤1.4 | Returns the 2D perimeter of a polygonal geometry. Alias for ST_Perimeter. |

## Validation

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_IsValid](https://postgis.net/docs/manual-3.4/ST_IsValid.html) | `st_is_valid`, `st_is_valid_flags` | ≤1.4 | Tests if a geometry is well-formed in 2D. |
| [ST_IsValidReason](https://postgis.net/docs/manual-3.4/ST_IsValidReason.html) | `st_is_valid_reason` | 1.4 | Returns text stating if a geometry is valid, or a reason for invalidity. |

## Output formats

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_AsBinary](https://postgis.net/docs/manual-3.4/ST_AsBinary.html) | `st_as_binary`, `st_as_binary_endian` | ≤1.4 | Return the OGC/ISO Well-Known Binary (WKB) representation of the geometry/geography without SRID meta data. |
| [ST_AsEncodedPolyline](https://postgis.net/docs/manual-3.4/ST_AsEncodedPolyline.html) | `st_as_encoded_polyline`, `st_as_encoded_polyline_precision` | 2.2.0 | Returns an Encoded Polyline from a LineString geometry. |
| [ST_AsEWKB](https://postgis.net/docs/manual-3.4/ST_AsEWKB.html) | `st_as_ewkb`, `st_as_ewkb_endian` | ≤1.4 | Return the Extended Well-Known Binary (EWKB) representation of the geometry with SRID meta data. |
| [ST_AsEWKT](https://postgis.net/docs/manual-3.4/ST_AsEWKT.html) | `st_as_ewkt`, `st_as_ewkt_maxdd` | ≤1.4 (precision: 3.1) | Return the Well-Known Text (WKT) representation of the geometry with SRID meta data. |
| [ST_AsGeoJSON](https://postgis.net/docs/manual-3.4/ST_AsGeoJSON.html) | `st_as_geojson`, `st_as_geojson_maxdd`, `st_as_geojson_maxdd_options` | 1.3.4 | Return a geometry as a GeoJSON element. |
| [ST_AsGML](https://postgis.net/docs/manual-3.4/ST_AsGML.html) | `st_as_gml`, `st_as_gml_maxdd`, `st_as_gml_maxdd_options` | 1.3.2 | Return the geometry as a GML version 2 or 3 element. |
| [ST_AsHEXEWKB](https://postgis.net/docs/manual-3.4/ST_AsHEXEWKB.html) | `st_as_hexewkb`, `st_as_hexewkb_encoding` | 1.2.2 | Returns a Geometry in HEXEWKB format (as text) using either little-endian (NDR) or big-endian (XDR) encoding. |
| [ST_AsKML](https://postgis.net/docs/manual-3.4/ST_AsKML.html) | `st_as_kml`, `st_as_kml_maxdd` | ≤1.4 | Return the geometry as a KML element. |
| [ST_AsLatLonText](https://postgis.net/docs/manual-3.4/ST_AsLatLonText.html) | `st_as_latlon_text`, `st_as_latlon_text_format` | 2.0 | Return the Degrees, Minutes, Seconds representation of the given point. |
| [ST_AsSVG](https://postgis.net/docs/manual-3.4/ST_AsSVG.html) | `st_as_svg`, `st_as_svg_rel`, `st_as_svg_rel_maxdd` | ≤1.4 | Returns SVG path data for a geometry. |
| [ST_AsText](https://postgis.net/docs/manual-3.4/ST_AsText.html) | `st_as_text`, `st_as_text_maxdd` | ≤1.4 (precision: 2.5) | Return the Well-Known Text (WKT) representation of the geometry/geography without SRID metadata. |
| [ST_GeoHash](https://postgis.net/docs/manual-3.4/ST_GeoHash.html) | `st_geohash`, `st_geohash_maxchars` | 1.4.0 | Return a GeoHash representation of the geometry. |

## Geometry constructors (parsing)

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_GeogFromText](https://postgis.net/docs/manual-3.4/ST_GeogFromText.html) | `st_geog_from_text` | 1.5 | Return a specified geography value from Well-Known Text representation or extended (WKT). |
| [ST_GeogFromWKB](https://postgis.net/docs/manual-3.4/ST_GeogFromWKB.html) | `st_geog_from_wkb` | 1.5 | Creates a geography instance from a Well-Known Binary geometry representation (WKB) or extended Well Known Binary (EWKB). |
| [ST_GeographyFromText](https://postgis.net/docs/manual-3.4/ST_GeographyFromText.html) | `st_geography_from_text` | 1.5 | Return a specified geography value from Well-Known Text representation or extended (WKT). |
| [ST_GeomCollFromText](https://postgis.net/docs/manual-3.4/ST_GeomCollFromText.html) | `st_geom_coll_from_text`, `st_geom_coll_from_text_srid` | ≤1.4 | Makes a collection Geometry from collection WKT with the given SRID. If SRID is not given, it defaults to 0. |
| [ST_GeomFromEWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromEWKB.html) | `st_geom_from_ewkb` | ≤1.4 | Return a specified ST_Geometry value from Extended Well-Known Binary representation (EWKB). |
| [ST_GeomFromEWKT](https://postgis.net/docs/manual-3.4/ST_GeomFromEWKT.html) | `st_geom_from_ewkt` | ≤1.4 | Return a specified ST_Geometry value from Extended Well-Known Text representation (EWKT). |
| [ST_GeomFromGML](https://postgis.net/docs/manual-3.4/ST_GeomFromGML.html) | `st_geom_from_gml`, `st_geom_from_gml_srid` | 1.5 (default srid: 2.0) | Takes as input GML representation of geometry and outputs a PostGIS geometry object |
| [ST_GeomFromGeoHash](https://postgis.net/docs/manual-3.4/ST_GeomFromGeoHash.html) | `st_geom_from_geo_hash` | 2.1.0 | Return a geometry from a GeoHash string. |
| [ST_GeomFromGeoJSON](https://postgis.net/docs/manual-3.4/ST_GeomFromGeoJSON.html) | `st_geom_from_geo_json` | 2.0.0 | Takes as input a geojson representation of a geometry and outputs a PostGIS geometry object |
| [ST_GeomFromKML](https://postgis.net/docs/manual-3.4/ST_GeomFromKML.html) | `st_geom_from_kml` | 1.5 | Takes as input KML representation of geometry and outputs a PostGIS geometry object |
| [ST_GeomFromText](https://postgis.net/docs/manual-3.4/ST_GeomFromText.html) | `st_geom_from_text`, `st_geom_from_text_srid` | ≤1.4 | Return a specified ST_Geometry value from Well-Known Text representation (WKT). |
| [ST_GeomFromWKB](https://postgis.net/docs/manual-3.4/ST_GeomFromWKB.html) | `st_geom_from_wkb`, `st_geom_from_wkb_srid` | ≤1.4 | Creates a geometry instance from a Well-Known Binary geometry representation (WKB) and optional SRID. |
| [ST_GeometryFromText](https://postgis.net/docs/manual-3.4/ST_GeometryFromText.html) | `st_geometry_from_text`, `st_geometry_from_text_srid` | ≤1.4 | Return a specified ST_Geometry value from Well-Known Text representation (WKT). This is an alias name for ST_GeomFromText |
| [ST_LineFromEncodedPolyline](https://postgis.net/docs/manual-3.4/ST_LineFromEncodedPolyline.html) | `st_line_from_encoded_polyline` | 2.2.0 | Creates a LineString from an Encoded Polyline. |
| [ST_LineFromMultiPoint](https://postgis.net/docs/manual-3.4/ST_LineFromMultiPoint.html) | `st_line_from_multi_point` | ≤1.4 | Creates a LineString from a MultiPoint geometry. |
| [ST_LineFromText](https://postgis.net/docs/manual-3.4/ST_LineFromText.html) | `st_line_from_text`, `st_line_from_text_srid` | ≤1.4 | Makes a Geometry from WKT representation with the given SRID. If SRID is not given, it defaults to 0. |
| [ST_LineFromWKB](https://postgis.net/docs/manual-3.4/ST_LineFromWKB.html) | `st_line_from_wkb`, `st_line_from_wkb_srid` | ≤1.4 | Makes a LINESTRING from WKB with the given SRID |
| [ST_LinestringFromWKB](https://postgis.net/docs/manual-3.4/ST_LinestringFromWKB.html) | `st_linestring_from_wkb`, `st_linestring_from_wkb_srid` | ≤1.4 | Makes a geometry from WKB with the given SRID. |
| [ST_MLineFromText](https://postgis.net/docs/manual-3.4/ST_MLineFromText.html) | `st_m_line_from_text`, `st_m_line_from_text_srid` | ≤1.4 | Return a specified ST_MultiLineString value from WKT representation. |
| [ST_MPointFromText](https://postgis.net/docs/manual-3.4/ST_MPointFromText.html) | `st_m_point_from_text`, `st_m_point_from_text_srid` | ≤1.4 | Makes a Geometry from WKT with the given SRID. If SRID is not given, it defaults to 0. |
| [ST_MPolyFromText](https://postgis.net/docs/manual-3.4/ST_MPolyFromText.html) | `st_m_poly_from_text`, `st_m_poly_from_text_srid` | ≤1.4 | Makes a MultiPolygon Geometry from WKT with the given SRID. If SRID is not given, it defaults to 0. |
| [ST_PointFromGeoHash](https://postgis.net/docs/manual-3.4/ST_PointFromGeoHash.html) | `st_point_from_geo_hash` | 2.1.0 | Return a point from a GeoHash string. |
| [ST_PointFromText](https://postgis.net/docs/manual-3.4/ST_PointFromText.html) | `st_point_from_text`, `st_point_from_text_srid` | ≤1.4 | Makes a point Geometry from WKT with the given SRID. If SRID is not given, it defaults to unknown. |
| [ST_PointFromWKB](https://postgis.net/docs/manual-3.4/ST_PointFromWKB.html) | `st_point_from_wkb`, `st_point_from_wkb_srid` | ≤1.4 | Makes a geometry from WKB with the given SRID |
| [ST_PolygonFromText](https://postgis.net/docs/manual-3.4/ST_PolygonFromText.html) | `st_polygon_from_text`, `st_polygon_from_text_srid` | ≤1.4 | Makes a Geometry from WKT with the given SRID. If SRID is not given, it defaults to 0. |

## Geometry constructors (direct and grid)

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_AddPoint](https://postgis.net/docs/manual-3.4/ST_AddPoint.html) | `st_add_point`, `st_add_point_index` | 1.1.0 | Add a point to a LineString. |
| [ST_ExteriorRing](https://postgis.net/docs/manual-3.4/ST_ExteriorRing.html) | `st_exterior_ring` | ≤1.4 | Returns a LineString representing the exterior ring of a Polygon. |
| [ST_GeometryN](https://postgis.net/docs/manual-3.4/ST_GeometryN.html) | `st_geometry_n` | ≤1.4 | Return an element of a geometry collection. |
| [ST_Hexagon](https://postgis.net/docs/manual-3.4/ST_Hexagon.html) | `st_hexagon` | 3.1.0 | Returns a single hexagon, using the provided edge size and cell coordinate within the hexagon grid space. |
| [ST_InteriorRingN](https://postgis.net/docs/manual-3.4/ST_InteriorRingN.html) | `st_interior_ring_n` | ≤1.4 | Returns the Nth interior ring (hole) of a Polygon. |
| [ST_MakeEnvelope](https://postgis.net/docs/manual-3.4/ST_MakeEnvelope.html) | `st_make_envelope` | 1.5 | Creates a rectangular Polygon from minimum and maximum coordinates. |
| [ST_MakePolygon](https://postgis.net/docs/manual-3.4/ST_MakePolygon.html) | `st_make_polygon` | ≤1.4 | Creates a Polygon from a shell and optional list of holes. |
| [ST_Multi](https://postgis.net/docs/manual-3.4/ST_Multi.html) | `st_multi` | ≤1.4 | Return the geometry as a MULTI* geometry. |
| [ST_PatchN](https://postgis.net/docs/manual-3.4/ST_PatchN.html) | `st_patch_n` | 2.0.0 | Returns the Nth geometry (face) of a PolyhedralSurface. |
| [ST_Point](https://postgis.net/docs/manual-3.4/ST_Point.html) | `st_point`, `st_point_srid` | ≤1.4 | Creates a Point with X, Y and SRID values. |
| [ST_PointInsideCircle](https://postgis.net/docs/manual-3.4/ST_PointInsideCircle.html) | `st_point_inside_circle` | 1.2 | Tests if a point geometry is inside a circle defined by a center and radius |
| [ST_PointM](https://postgis.net/docs/manual-3.4/ST_PointM.html) | `st_point_m` | 3.2 | Creates a Point with X, Y, M and SRID values. |
| [ST_PointN](https://postgis.net/docs/manual-3.4/ST_PointN.html) | `st_point_n` | ≤1.4 | Returns the Nth point in the first LineString or circular LineString in a geometry. |
| [ST_PointOnSurface](https://postgis.net/docs/manual-3.4/ST_PointOnSurface.html) | `st_point_on_surface` | ≤1.4 | Computes a point guaranteed to lie in a polygon, or on a geometry. |
| [ST_PointZ](https://postgis.net/docs/manual-3.4/ST_PointZ.html) | `st_point_z` | 3.2 | Creates a Point with X, Y, Z and SRID values. |
| [ST_PointZM](https://postgis.net/docs/manual-3.4/ST_PointZM.html) | `st_point_zm` | 3.2 | Creates a Point with X, Y, Z, M and SRID values. |
| [ST_Points](https://postgis.net/docs/manual-3.4/ST_Points.html) | `st_points` | 2.3.0 | Returns a MultiPoint containing the coordinates of a geometry. |
| [ST_Polygon](https://postgis.net/docs/manual-3.4/ST_Polygon.html) | `st_polygon` | ≤1.4 | Creates a Polygon from a LineString with a specified SRID. |
| [ST_SetPoint](https://postgis.net/docs/manual-3.4/ST_SetPoint.html) | `st_set_point` | 1.1.0 | Replace point of a linestring with a given point. |
| [ST_Square](https://postgis.net/docs/manual-3.4/ST_Square.html) | `st_square` | 3.1.0 | Returns a single square, using the provided edge size and cell coordinate within the square grid space. |
| [ST_TileEnvelope](https://postgis.net/docs/manual-3.4/ST_TileEnvelope.html) | `st_tile_envelope` | 3.0.0 | Creates a rectangular Polygon in Web Mercator (SRID:3857) using the XYZ tile system. |
| [ST_Letters](https://postgis.net/docs/manual-3.4/ST_Letters.html) | `st_letters` | 3.3.0 | Returns the input letters rendered as geometry with a default start position at the origin and default text height of 100. |
| [ST_MakePoint](https://postgis.net/docs/manual-3.4/ST_MakePoint.html) | `st_make_point`, `st_make_point_z`, `st_make_point_zm` | ≤1.4 | Creates a 2D, 3DZ or 4D Point. |
| [ST_MakePointM](https://postgis.net/docs/manual-3.4/ST_MakePointM.html) | `st_make_point_m` | ≤1.4 | Creates a Point from X, Y and M values. |

## Linear referencing

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_3DLineInterpolatePoint](https://postgis.net/docs/manual-3.4/ST_3DLineInterpolatePoint.html) | `st_3d_line_interpolate_point` | 3.0.0 | Returns a point interpolated along a 3D line at a fractional location. |
| [ST_AddMeasure](https://postgis.net/docs/manual-3.4/ST_AddMeasure.html) | `st_add_measure` | 1.5.0 | Interpolates measures along a linear geometry. |
| [ST_FilterByM](https://postgis.net/docs/manual-3.4/ST_FilterByM.html) | `st_filter_by_m` | 2.5.0 | Removes vertices based on their M value |
| [ST_GeneratePoints](https://postgis.net/docs/manual-3.4/ST_GeneratePoints.html) | `st_generate_points`, `st_generate_points_seed` | 2.3.0 (seed: 3.0) | Generates random points contained in a Polygon or MultiPolygon. |
| [ST_InterpolatePoint](https://postgis.net/docs/manual-3.4/ST_InterpolatePoint.html) | `st_interpolate_point` | 2.0.0 | Returns the interpolated measure of a geometry closest to a point. |
| [ST_LineInterpolatePoint](https://postgis.net/docs/manual-3.4/ST_LineInterpolatePoint.html) | `st_line_interpolate_point` | 0.8.2 | Returns a point interpolated along a line at a fractional location. |
| [ST_LineInterpolatePoints](https://postgis.net/docs/manual-3.4/ST_LineInterpolatePoints.html) | `st_line_interpolate_points` | 2.5.0 | Returns points interpolated along a line at a fractional interval. |
| [ST_LineLocatePoint](https://postgis.net/docs/manual-3.4/ST_LineLocatePoint.html) | `st_line_locate_point` | 1.1.0 | Returns the fractional location of the closest point on a line to a point. |
| [ST_LineSubstring](https://postgis.net/docs/manual-3.4/ST_LineSubstring.html) | `st_line_substring` | 1.1.0 | Returns the part of a line between two fractional locations. |
| [ST_LocateAlong](https://postgis.net/docs/manual-3.4/ST_LocateAlong.html) | `st_locate_along` | 1.1.0 | Returns the point(s) on a geometry that match a measure value. |
| [ST_LocateBetween](https://postgis.net/docs/manual-3.4/ST_LocateBetween.html) | `st_locate_between` | 1.1.0 | Returns the portions of a geometry that match a measure range. |
| [ST_LocateBetweenElevations](https://postgis.net/docs/manual-3.4/ST_LocateBetweenElevations.html) | `st_locate_between_elevations` | 1.4.0 | Returns the portions of a geometry that lie in an elevation (Z) range. |
| [ST_Project](https://postgis.net/docs/manual-3.4/ST_Project.html) | `st_project` | 2.0.0 | Returns a point projected from a start point by a distance and bearing (azimuth). |

## Transform and coordinate operations

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_Affine](https://postgis.net/docs/manual-3.4/ST_Affine.html) | `st_affine`, `st_affine_matrix` | ≤1.4 | Apply a 3D affine transformation to a geometry. |
| [ST_FlipCoordinates](https://postgis.net/docs/manual-3.4/ST_FlipCoordinates.html) | `st_flip_coordinates` | 2.0.0 | Returns a version of a geometry with X and Y axis flipped. |
| [ST_Force2D](https://postgis.net/docs/manual-3.4/ST_Force2D.html) | `st_force2_d` | ≤1.4 | Force the geometries into a "2-dimensional mode". |
| [ST_Force3D](https://postgis.net/docs/manual-3.4/ST_Force_3D.html) | `st_force3_d` | ≤1.4 | Force the geometries into XYZ mode. This is an alias for ST_Force3DZ. |
| [ST_Force3DM](https://postgis.net/docs/manual-3.4/ST_Force_3DM.html) | `st_force3_dm` | ≤1.4 | Force the geometries into XYM mode. |
| [ST_Force3DZ](https://postgis.net/docs/manual-3.4/ST_Force_3DZ.html) | `st_force3_dz` | ≤1.4 | Force the geometries into XYZ mode. |
| [ST_Force4D](https://postgis.net/docs/manual-3.4/ST_Force_4D.html) | `st_force4_d` | ≤1.4 | Force the geometries into XYZM mode. |
| [ST_ForceSFS](https://postgis.net/docs/manual-3.4/ST_ForceSFS.html) | `st_force_sfs`, `st_force_sfs_version` | 2.1 | Force the geometries to use SFS 1.1 geometry types only. |
| [ST_QuantizeCoordinates](https://postgis.net/docs/manual-3.4/ST_QuantizeCoordinates.html) | `st_quantize_coordinates` | 2.5.0 | Sets least significant bits of coordinates to zero |
| [ST_ReducePrecision](https://postgis.net/docs/manual-3.4/ST_ReducePrecision.html) | `st_reduce_precision` | 3.1.0 | Returns a valid geometry with points rounded to a grid tolerance. |
| [ST_Rotate](https://postgis.net/docs/manual-3.4/ST_Rotate.html) | `st_rotate`, `st_rotate_point`, `st_rotate_xyz` | ≤1.4 (origin parameters: 2.0) | Rotates a geometry about an origin point. |
| [ST_RotateX](https://postgis.net/docs/manual-3.4/ST_RotateX.html) | `st_rotate_x` | ≤1.4 | Rotates a geometry about the X axis. |
| [ST_RotateY](https://postgis.net/docs/manual-3.4/ST_RotateY.html) | `st_rotate_y` | ≤1.4 | Rotates a geometry about the Y axis. |
| [ST_RotateZ](https://postgis.net/docs/manual-3.4/ST_RotateZ.html) | `st_rotate_z` | ≤1.4 | Rotates a geometry about the Z axis. |
| [ST_Scale](https://postgis.net/docs/manual-3.4/ST_Scale.html) | `st_scale_factor`, `st_scale_factor_origin`, `st_scale_origin`, `st_scale_xf_yf` | 1.1.0 | Scales a geometry by given factors. |
| [ST_Scroll](https://postgis.net/docs/manual-3.4/ST_Scroll.html) | `st_scroll` | 3.2.0 | Change start point of a closed LineString. |
| [ST_SetSRID](https://postgis.net/docs/manual-3.4/ST_SetSRID.html) | `st_set_srid` | ≤1.4 | Set the SRID on a geometry. |
| [ST_ShiftLongitude](https://postgis.net/docs/manual-3.4/ST_ShiftLongitude.html) | `st_shift_longitude` | ≤1.4 | Shifts the longitude coordinates of a geometry between -180..180 and 0..360. |
| [ST_TransScale](https://postgis.net/docs/manual-3.4/ST_TransScale.html) | `st_trans_scale` | 1.1.0 | Translates and scales a geometry by given offsets and factors. |
| [ST_Transform](https://postgis.net/docs/manual-3.4/ST_Transform.html) | `st_transform`, `st_transform_from_proj_to_srid`, `st_transform_from_to`, `st_transform_to_proj` | ≤1.4 | Return a new geometry with coordinates transformed to a different spatial reference system. |
| [ST_Translate](https://postgis.net/docs/manual-3.4/ST_Translate.html) | `st_translate`, `st_translate_z` | 1.2.2 | Translates a geometry by given offsets. |
| [ST_WrapX](https://postgis.net/docs/manual-3.4/ST_WrapX.html) | `st_wrap_x` | 2.3.0 | Wrap a geometry around an X value. |

## Geometry processing

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_3DClosestPoint](https://postgis.net/docs/manual-3.4/ST_3DClosestPoint.html) | `st_3d_closest_point` | 2.0.0 | Returns the 3D point on g1 that is closest to g2. This is the first point of the 3D shortest line. |
| [ST_3DLongestLine](https://postgis.net/docs/manual-3.4/ST_3DLongestLine.html) | `st_3d_longest_line` | 2.0.0 | Returns the 3D longest line between two geometries |
| [ST_3DShortestLine](https://postgis.net/docs/manual-3.4/ST_3DShortestLine.html) | `st_3d_shortest_line` | 2.0.0 | Returns the 3D shortest line between two geometries |
| [ST_Boundary](https://postgis.net/docs/manual-3.4/ST_Boundary.html) | `st_boundary` | ≤1.4 | Returns the boundary of a geometry. |
| [ST_BoundingDiagonal](https://postgis.net/docs/manual-3.4/ST_BoundingDiagonal.html) | `st_bounding_diagonal` | 2.2.0 | Returns the diagonal of a geometry's bounding box. |
| [ST_BuildArea](https://postgis.net/docs/manual-3.4/ST_BuildArea.html) | `st_build_area` | 1.1.0 | Creates a polygonal geometry formed by the linework of a geometry. |
| [ST_Centroid](https://postgis.net/docs/manual-3.4/ST_Centroid.html) | `st_centroid`, `st_centroid_spheroid` | ≤1.4 | Returns the geometric center of a geometry. |
| [ST_ChaikinSmoothing](https://postgis.net/docs/manual-3.4/ST_ChaikinSmoothing.html) | `st_chaikin_smoothing` | 2.5.0 | Returns a smoothed version of a geometry, using the Chaikin algorithm |
| [ST_ClosestPoint](https://postgis.net/docs/manual-3.4/ST_ClosestPoint.html) | `st_closest_point` | 1.5.0 | Returns the 2D point on g1 that is closest to g2. This is the first point of the shortest line from one geometry to the other. |
| [ST_Collect](https://postgis.net/docs/manual-3.4/ST_Collect.html) | `st_collect` | ≤1.4 | Creates a GeometryCollection or Multi* geometry from a set of geometries. |
| [ST_CollectionExtract](https://postgis.net/docs/manual-3.4/ST_CollectionExtract.html) | `st_collection_extract`, `st_collection_extract_type` | 1.5.0 | Given a geometry collection, returns a multi-geometry containing only elements of a specified type. |
| [ST_CollectionHomogenize](https://postgis.net/docs/manual-3.4/ST_CollectionHomogenize.html) | `st_collection_homogenize` | 2.0.0 | Returns the simplest representation of a geometry collection. |
| [ST_ConcaveHull](https://postgis.net/docs/manual-3.4/ST_ConcaveHull.html) | `st_concave_hull` | 2.0.0 | Computes a possibly concave geometry that contains all input geometry vertices |
| [ST_ConvexHull](https://postgis.net/docs/manual-3.4/ST_ConvexHull.html) | `st_convex_hull` | ≤1.4 | Computes the convex hull of a geometry. |
| [ST_DelaunayTriangles](https://postgis.net/docs/manual-3.4/ST_DelaunayTriangles.html) | `st_delaunay_triangles` | 2.1.0 | Returns the Delaunay triangulation of the vertices of a geometry. |
| [ST_Difference](https://postgis.net/docs/manual-3.4/ST_Difference.html) | `st_difference` | ≤1.4 | Computes a geometry representing the part of geometry A that does not intersect geometry B. |
| [ST_EndPoint](https://postgis.net/docs/manual-3.4/ST_EndPoint.html) | `st_end_point` | ≤1.4 | Returns the last point of a LineString or CircularLineString. |
| [ST_Envelope](https://postgis.net/docs/manual-3.4/ST_Envelope.html) | `st_envelope` | ≤1.4 | Returns a geometry representing the bounding box of a geometry. |
| [ST_ForceCollection](https://postgis.net/docs/manual-3.4/ST_Force_Collection.html) | `st_force_collection` | 1.2.2 | Convert the geometry into a GEOMETRYCOLLECTION. |
| [ST_ForcePolygonCCW](https://postgis.net/docs/manual-3.4/ST_ForcePolygonCCW.html) | `st_force_polygon_ccw` | 2.4.0 | Orients all exterior rings counter-clockwise and all interior rings clockwise. |
| [ST_ForcePolygonCW](https://postgis.net/docs/manual-3.4/ST_ForcePolygonCW.html) | `st_force_polygon_cw` | 2.4.0 | Orients all exterior rings clockwise and all interior rings counter-clockwise. |
| [ST_ForceRHR](https://postgis.net/docs/manual-3.4/ST_ForceRHR.html) | `st_force_rhr` | ≤1.4 | Force the orientation of the vertices in a polygon to follow the Right-Hand-Rule. |
| [ST_GeometricMedian](https://postgis.net/docs/manual-3.4/ST_GeometricMedian.html) | `st_geometric_median` | 2.3.0 | Returns the geometric median of a MultiPoint. |
| [ST_Intersection](https://postgis.net/docs/manual-3.4/ST_Intersection.html) | `st_intersection_gridsize`, `st_intersection` | ≤1.4 (gridSize: 3.1) | Computes a geometry representing the shared portion of geometries A and B. |
| [ST_LongestLine](https://postgis.net/docs/manual-3.4/ST_LongestLine.html) | `st_longest_line` | 1.5.0 | Returns the 2D longest line between two geometries. |
| [ST_MakeLine](https://postgis.net/docs/manual-3.4/ST_MakeLine.html) | `st_make_line` | ≤1.4 | Creates a LineString from Point, MultiPoint, or LineString geometries. |
| [ST_MakeValid](https://postgis.net/docs/manual-3.4/ST_MakeValid.html) | `st_make_valid`, `st_make_valid_params` | 2.0.0 (options: 3.2) | Attempts to make an invalid geometry valid without losing vertices. |
| [ST_MinimumBoundingCircle](https://postgis.net/docs/manual-3.4/ST_MinimumBoundingCircle.html) | `st_minimum_bounding_circle` | 1.4.0 | Returns the smallest circle polygon that contains a geometry. |
| [ST_MinimumClearanceLine](https://postgis.net/docs/manual-3.4/ST_MinimumClearanceLine.html) | `st_minimum_clearance_line` | 2.3.0 | Returns the two-point LineString spanning a geometry's minimum clearance. |
| [ST_Node](https://postgis.net/docs/manual-3.4/ST_Node.html) | `st_node` | 2.0.0 | Nodes a collection of lines. |
| [ST_Normalize](https://postgis.net/docs/manual-3.4/ST_Normalize.html) | `st_normalize` | 2.3.0 | Return the geometry in its canonical form. |
| [ST_OrientedEnvelope](https://postgis.net/docs/manual-3.4/ST_OrientedEnvelope.html) | `st_oriented_envelope` | 2.5.0 | Returns a minimum-area rectangle containing a geometry. |
| [ST_RemovePoint](https://postgis.net/docs/manual-3.4/ST_RemovePoint.html) | `st_remove_point` | 1.1.0 | Remove a point from a linestring. |
| [ST_RemoveRepeatedPoints](https://postgis.net/docs/manual-3.4/ST_RemoveRepeatedPoints.html) | `st_remove_repeated_points` | 2.0 | Returns a version of a geometry with duplicate points removed. |
| [ST_Reverse](https://postgis.net/docs/manual-3.4/ST_Reverse.html) | `st_reverse` | ≤1.4 | Return the geometry with vertex order reversed. |
| [ST_SetEffectiveArea](https://postgis.net/docs/manual-3.4/ST_SetEffectiveArea.html) | `st_set_effective_area` | 2.2.0 | Sets the effective area for each vertex, using the Visvalingam-Whyatt algorithm. |
| [ST_SharedPaths](https://postgis.net/docs/manual-3.4/ST_SharedPaths.html) | `st_shared_paths` | 2.0.0 | Returns a collection containing paths shared by the two input linestrings/multilinestrings. |
| [ST_ShortestLine](https://postgis.net/docs/manual-3.4/ST_ShortestLine.html) | `st_shortest_line` | 1.5.0 | Returns the 2D shortest line between two geometries |
| [ST_Simplify](https://postgis.net/docs/manual-3.4/ST_Simplify.html) | `st_simplify`, `st_simplify_preserved` | 1.2.2 | Returns a simplified version of a geometry, using the Douglas-Peucker algorithm. |
| [ST_SimplifyPolygonHull](https://postgis.net/docs/manual-3.4/ST_SimplifyPolygonHull.html) | `st_simplify_polygon_hull` | 3.3.0 | Computes a simplified topology-preserving outer or inner hull of a polygonal geometry. |
| [ST_SimplifyPreserveTopology](https://postgis.net/docs/manual-3.4/ST_SimplifyPreserveTopology.html) | `st_simplify_preserve_topology` | 1.3.3 | Returns a simplified and valid version of a geometry, using the Douglas-Peucker algorithm. |
| [ST_SimplifyVW](https://postgis.net/docs/manual-3.4/ST_SimplifyVW.html) | `st_simplify_vw` | 2.2.0 | Returns a simplified version of a geometry, using the Visvalingam-Whyatt algorithm |
| [ST_Snap](https://postgis.net/docs/manual-3.4/ST_Snap.html) | `st_snap` | 2.0.0 | Snap segments and vertices of input geometry to vertices of a reference geometry. |
| [ST_SnapToGrid](https://postgis.net/docs/manual-3.4/ST_SnapToGrid.html) | `st_snap_to_grid`, `st_snap_to_grid_origin`, `st_snap_to_grid_pair`, `st_snap_to_grid_sx_sy` | ≤1.4 | Snap all points of the input geometry to a regular grid. |
| [ST_Split](https://postgis.net/docs/manual-3.4/ST_Split.html) | `st_split` | 2.0.0 | Returns a collection of geometries created by splitting a geometry by another geometry. |
| [ST_StartPoint](https://postgis.net/docs/manual-3.4/ST_StartPoint.html) | `st_start_point` | ≤1.4 | Returns the first point of a LineString. |
| [ST_SymDifference](https://postgis.net/docs/manual-3.4/ST_SymDifference.html) | `st_sym_difference` | ≤1.4 | Computes a geometry representing the portions of geometries A and B that do not intersect. |
| [ST_TriangulatePolygon](https://postgis.net/docs/manual-3.4/ST_TriangulatePolygon.html) | `st_triangulate_polygon` | 3.3.0 | Computes the constrained Delaunay triangulation of polygons |
| [ST_UnaryUnion](https://postgis.net/docs/manual-3.4/ST_UnaryUnion.html) | `st_unary_union` | 2.0.0 | Computes the union of the components of a single geometry. |
| [ST_Union](https://postgis.net/docs/manual-3.4/ST_Union.html) | `st_union`, `st_union_gridsize` | ≤1.4 (gridSize: 3.1) | Computes a geometry representing the point-set union of the input geometries. |
| [ST_VoronoiLines](https://postgis.net/docs/manual-3.4/ST_VoronoiLines.html) | `st_voronoi_lines` | 2.3.0 | Returns the boundaries of the Voronoi diagram of the vertices of a geometry. |
| [ST_VoronoiPolygons](https://postgis.net/docs/manual-3.4/ST_VoronoiPolygons.html) | `st_voronoi_polygons` | 2.3.0 | Returns the cells of the Voronoi diagram of the vertices of a geometry. |
| [ST_LineMerge](https://postgis.net/docs/manual-3.4/ST_LineMerge.html) | `st_line_merge`, `st_line_merge_directed` | 1.1.0 (directed: 3.3) | Return the lines formed by sewing together a MultiLineString. |
| [ST_OffsetCurve](https://postgis.net/docs/manual-3.4/ST_OffsetCurve.html) | `st_offset_curve` | 2.0 | Returns an offset line at a given distance and side from an input line. |

## Bounding box

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_Expand](https://postgis.net/docs/manual-3.4/ST_Expand.html) | `st_expand`, `st_expand_dy` | ≤1.4 (multi-axis: 2.3) | Returns a bounding box expanded from another bounding box or a geometry. |

## Distance-based predicates

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| [ST_3DDFullyWithin](https://postgis.net/docs/manual-3.4/ST_3DDFullyWithin.html) | `st_3dd_fully_within` | 2.0.0 | Tests if two 3D geometries are entirely within a given 3D distance |
| [ST_3DDWithin](https://postgis.net/docs/manual-3.4/ST_3DDWithin.html) | `st_3dd_within` | 2.0.0 | Tests if two 3D geometries are within a given 3D distance |
| [ST_DFullyWithin](https://postgis.net/docs/manual-3.4/ST_DFullyWithin.html) | `st_d_fully_within` | 1.5.0 | Tests if two geometries are entirely within a given distance |
| [ST_IsPolygonCCW](https://postgis.net/docs/manual-3.4/ST_IsPolygonCCW.html) | `st_is_polygon_ccw` | 2.4.0 | Tests if Polygons have exterior rings oriented counter-clockwise and interior rings oriented clockwise. |
| [ST_IsPolygonCW](https://postgis.net/docs/manual-3.4/ST_IsPolygonCW.html) | `st_is_polygon_cw` | 2.4.0 | Tests if Polygons have exterior rings oriented clockwise and interior rings oriented counter-clockwise. |

## Measurement completion

| Function | Rust | Since | Description |
| --- | --- | --- | --- |
| ST_Length2DSpheroid‡ | `st_length_2d_spheroid` | 3.0‡ | Returns the 2D length/perimeter of a lon/lat geometry on a spheroid. |
| [ST_NumPatches](https://postgis.net/docs/manual-3.4/ST_NumPatches.html) | `st_num_patches` | 2.0.0 | Return the number of faces on a Polyhedral Surface. Will return null for non-polyhedral geometries. |

‡ `ST_Length2DSpheroid` has no dedicated page in the PostGIS manuals (3.0–3.4 checked); the binding maps to the SQL function of the same name, verified present in the PostGIS 3.3.4 test environment.
