# Spec Delta

## MODIFIED Requirements

### Requirement: Dual-nullability declaration generator
The library SHALL generate SQL function declarations from the group `macro_rules!` generator modules (root `src/function_macros.rs`, group tables in `src/function_macros/*.rs`): `postgis_diesel::functions` returns `T`, `postgis_diesel::functions_nullable` returns `Nullable<T>`; arity, SQL names and argument order are defined by one shared generator table. Reference: the PostGIS 3.4 manual; in the delta tables `G` = `<G: GeoType>`, `geom` = `Geometry`, types are from `diesel::sql_types`.

#### Scenario: One table — two modules
- **WHEN** function `st_foo(geom) -> Integer` is added to the generator table
- **THEN** both `functions::st_foo(...)` with result type `Integer` and `functions_nullable::st_foo(...)` with result type `Nullable<Integer>` compile

#### Scenario: NULL input on the nullable module
- **WHEN** `functions_nullable::st_area` is called on a column holding SQL NULL and loaded via `.load::<Option<f64>>()`
- **THEN** the result is `None` without an error

### Requirement: Existing public API preserved
All existing public API — 24 Rust declarations corresponding to 22 distinct PostGIS SQL names (listed in the scenario; `st_relate`, `st_relate_check` and `st_relate_bnr` are three arities of the single SQL name `ST_Relate`) — SHALL remain under the same `functions::` / `functions_nullable::` paths, with the same signatures and SQL names, after the migration into the generator.

#### Scenario: List of preserved functions
- **WHEN** the change is applied
- **THEN** the following remain available under both modules with unchanged signatures: `st_3d_intersects`, `st_buffer`, `st_contains`, `st_contains_properly`, `st_covered_by`, `st_covers`, `st_crosses`, `st_disjoint`, `st_d_within`, `st_equals`, `st_intersects`, `st_line_crossing_direction`, `st_ordering_equals`, `st_overlaps`, `st_relate`, `st_relate_check`, `st_relate_bnr`, `st_relate_match`, `st_segmentize`, `st_subdivide`, `st_touches`, `st_within`, `st_x`, `st_y`

#### Scenario: Existing integration tests build unmodified
- **WHEN** the generator is applied and `cargo test --all-features --no-run` is executed
- **THEN** every existing test file compiles without modifications

#### Scenario: Set-returning semantics of st_subdivide
- **WHEN** `st_subdivide` is selected over rows holding lineal geometries
- **THEN** PostgreSQL expands the set-returning `ST_Subdivide` in the SELECT list, yielding one row per sub-geometry, and each row loads as `Geometry`; the declaration remains the fixed-arity 3-argument form `(geom, max_vertices, grid_size)`

### Requirement: Scalar geometry accessors
The library SHALL provide 21 scalar accessor/SRS functions per the normative table in the scenario below, in both nullability modules.

#### Scenario: Normative accessors table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| SQL | Rust | Arguments | Returns |
|---|---|---|---|
| ST_MemSize | st_mem_size | geom | Integer |
| ST_Summary | st_summary | geog | Text |
| ST_CoordDim | st_coord_dim | geom | SmallInt |
| ST_Dimension | st_dimension | geom | Integer |
| ST_GeometryType | st_geometry_type | geom | Text |
| ST_IsClosed | st_is_closed | geom | Bool |
| ST_IsCollection | st_is_collection | geom | Bool |
| ST_IsEmpty | st_is_empty | geom | Bool |
| ST_IsRing | st_is_ring | geom | Bool |
| ST_IsSimple | st_is_simple | geom | Bool |
| ST_M | st_m | geom | Float8 |
| ST_NDims | st_ndims | geom | SmallInt |
| ST_NPoints | st_npoints | geom | Integer |
| ST_NRings | st_nrings | geom | Integer |
| ST_NumGeometries | st_num_geometries | geom | Integer |
| ST_NumInteriorRing | st_num_interior_ring | geom | Integer |
| ST_NumInteriorRings | st_num_interior_rings | geom | Integer |
| ST_NumPoints | st_num_points | geom | Integer |
| ST_SRID | st_srid | geom | Integer |
| ST_Z | st_z | geom | Float8 |
| ST_Zmflag | st_zmflag | geom | SmallInt |

#### Scenario: Measurements on a 3D point
- **WHEN** `st_z`, `st_ndims`, `st_zmflag` are selected for `POINT Z (1 2 3)`
- **THEN** the results are `3.0`, `3`, `2` respectively

#### Scenario: Geometry type as text
- **WHEN** `st_geometry_type` is selected for a `POLYGON`
- **THEN** the result is the string `ST_Polygon`

### Requirement: Geometry constructors (parsing)
The library SHALL provide 25 geometry-constructor SQL names (39 Rust declarations) per the normative table in the scenario below, in both nullability modules: parsers of text/binary/WKB-variants/geohash/GML/KML/GeoJSON encodings. Optional PostGIS parameters are exposed as fixed-arity overloads with the `_srid` suffix where applicable; SQL `DEFAULT` values are not exposed (callers pass explicit arguments).

#### Scenario: Normative parsing-constructors table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| ST_GeogFromText | st_geog_from_text | p1: Text | Geography |
| ST_GeogFromWKB | st_geog_from_wkb | p1: Bytea | Geography |
| ST_GeographyFromText | st_geography_from_text | p1: Text | Geography |
| ST_GeomCollFromText | st_geom_coll_from_text | p1: Text | Geometry |
| ST_GeomCollFromText | st_geom_coll_from_text_srid | p1: Text, p2: Integer | Geometry |
| ST_GeomFromEWKB | st_geom_from_ewkb | p1: Bytea | Geometry |
| ST_GeomFromEWKT | st_geom_from_ewkt | p1: Text | Geometry |
| ST_GeomFromGML | st_geom_from_gml | p1: Text | Geometry |
| ST_GeomFromGML | st_geom_from_gml_srid | p1: Text, p2: Integer | Geometry |
| ST_GeomFromGeoHash | st_geom_from_geo_hash | p1: Text, p2: Integer | Geometry |
| ST_GeomFromGeoJSON | st_geom_from_geo_json | p1: Text | Geometry |
| ST_GeomFromKML | st_geom_from_kml | p1: Text | Geometry |
| ST_GeomFromText | st_geom_from_text | p1: Text | Geometry |
| ST_GeomFromText | st_geom_from_text_srid | p1: Text, p2: Integer | Geometry |
| ST_GeomFromWKB | st_geom_from_wkb | p1: Bytea | Geometry |
| ST_GeomFromWKB | st_geom_from_wkb_srid | p1: Bytea, p2: Integer | Geometry |
| ST_GeometryFromText | st_geometry_from_text | p1: Text | Geometry |
| ST_GeometryFromText | st_geometry_from_text_srid | p1: Text, p2: Integer | Geometry |
| ST_LineFromEncodedPolyline | st_line_from_encoded_polyline | txtin: Text, nprecision: Integer | Geometry |
| ST_LineFromMultiPoint | st_line_from_multi_point | p1: Geometry | Geometry |
| ST_LineFromText | st_line_from_text | p1: Text | Geometry |
| ST_LineFromText | st_line_from_text_srid | p1: Text, p2: Integer | Geometry |
| ST_LineFromWKB | st_line_from_wkb | p1: Bytea | Geometry |
| ST_LineFromWKB | st_line_from_wkb_srid | p1: Bytea, p2: Integer | Geometry |
| ST_LinestringFromWKB | st_linestring_from_wkb | p1: Bytea | Geometry |
| ST_LinestringFromWKB | st_linestring_from_wkb_srid | p1: Bytea, p2: Integer | Geometry |
| ST_MLineFromText | st_m_line_from_text | p1: Text | Geometry |
| ST_MLineFromText | st_m_line_from_text_srid | p1: Text, p2: Integer | Geometry |
| ST_MPointFromText | st_m_point_from_text | p1: Text | Geometry |
| ST_MPointFromText | st_m_point_from_text_srid | p1: Text, p2: Integer | Geometry |
| ST_MPolyFromText | st_m_poly_from_text | p1: Text | Geometry |
| ST_MPolyFromText | st_m_poly_from_text_srid | p1: Text, p2: Integer | Geometry |
| ST_PointFromGeoHash | st_point_from_geo_hash | p1: Text, p2: Integer | Geometry |
| ST_PointFromText | st_point_from_text | p1: Text | Geometry |
| ST_PointFromText | st_point_from_text_srid | p1: Text, p2: Integer | Geometry |
| ST_PointFromWKB | st_point_from_wkb | p1: Bytea | Geometry |
| ST_PointFromWKB | st_point_from_wkb_srid | p1: Bytea, p2: Integer | Geometry |
| ST_PolygonFromText | st_polygon_from_text | p1: Text | Geometry |
| ST_PolygonFromText | st_polygon_from_text_srid | p1: Text, p2: Integer | Geometry |

#### Scenario: Text round trip
- **WHEN** `st_as_text(st_geom_from_text("POINT(1 2)"))` is selected
- **THEN** the result is `POINT(1 2)`

#### Scenario: WKB with SRID
- **WHEN** `st_point_from_wkb_srid(decode('0101000000000000000000F03F0000000000000040', 'base64'), 4326)` is selected
- **THEN** the result is a point with SRID 4326 (`st_srid` returns 4326)

#### Scenario: NULL input on the nullable module
- **WHEN** `functions_nullable::st_geom_from_text` is called on a NULL text column
- **THEN** the result is `None` without an error

### Requirement: Geometry constructors (direct and grid)
The library SHALL provide 24 direct/grid geometry-constructor SQL names (28 Rust declarations) per the normative table in the scenario below, in both nullability modules.

#### Scenario: Normative direct-constructors table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| ST_AddPoint | st_add_point | geom1: Geometry, geom2: Geometry | Geometry |
| ST_AddPoint | st_add_point_index | p1: Geometry, p2: Geometry, p3: Integer | Geometry |
| ST_ExteriorRing | st_exterior_ring | p1: Geometry | Geometry |
| ST_GeometryN | st_geometry_n | p1: Geometry, p2: Integer | Geometry |
| ST_Hexagon | st_hexagon | size: Float8, cell_i: Integer, cell_j: Integer, origin: Geometry | Geometry |
| ST_InteriorRingN | st_interior_ring_n | p1: Geometry, p2: Integer | Geometry |
| ST_Letters | st_letters | p1: Text | Geometry |
| ST_MakeEnvelope | st_make_envelope | p1: Float8, p2: Float8, p3: Float8, p4: Float8, p5: Integer | Geometry |
| ST_MakePoint | st_make_point | p1: Float8, p2: Float8 | Geometry |
| ST_MakePoint | st_make_point_z | p1: Float8, p2: Float8, p3: Float8 | Geometry |
| ST_MakePoint | st_make_point_zm | p1: Float8, p2: Float8, p3: Float8, p4: Float8 | Geometry |
| ST_MakePointM | st_make_point_m | p1: Float8, p2: Float8, p3: Float8 | Geometry |
| ST_MakePolygon | st_make_polygon | p1: Geometry | Geometry |
| ST_Multi | st_multi | p1: Geometry | Geometry |
| ST_PatchN | st_patch_n | p1: Geometry, p2: Integer | Geometry |
| ST_Point | st_point | p1: Float8, p2: Float8 | Geometry |
| ST_Point | st_point_srid | p1: Float8, p2: Float8, p3: Integer | Geometry |
| ST_PointInsideCircle | st_point_inside_circle | p1: Geometry, p2: Float8, p3: Float8, p4: Float8 | Bool |
| ST_PointM | st_point_m | xcoordinate: Float8, ycoordinate: Float8, mcoordinate: Float8, srid: Integer | Geometry |
| ST_PointN | st_point_n | p1: Geometry, p2: Integer | Geometry |
| ST_PointOnSurface | st_point_on_surface | p1: Geometry | Geometry |
| ST_PointZ | st_point_z | xcoordinate: Float8, ycoordinate: Float8, zcoordinate: Float8, srid: Integer | Geometry |
| ST_PointZM | st_point_zm | xcoordinate: Float8, ycoordinate: Float8, zcoordinate: Float8, mcoordinate: Float8, srid: Integer | Geometry |
| ST_Points | st_points | p1: Geometry | Geometry |
| ST_Polygon | st_polygon | p1: Geometry, p2: Integer | Geometry |
| ST_SetPoint | st_set_point | p1: Geometry, p2: Integer, p3: Geometry | Geometry |
| ST_Square | st_square | size: Float8, cell_i: Integer, cell_j: Integer, origin: Geometry | Geometry |
| ST_TileEnvelope | st_tile_envelope | zoom: Integer, x: Integer, y: Integer, bounds: Geometry, margin: Float8 | Geometry |

#### Scenario: Point from coordinates
- **WHEN** `st_as_text(st_point(1.0, 2.0))` is selected
- **THEN** the result is `POINT(1 2)`

#### Scenario: Envelope constructors
- **WHEN** `st_make_envelope(0, 0, 1, 1, 4326)` is selected and decoded
- **THEN** the result is a POLYGON with SRID 4326

#### Scenario: Grid cell
- **WHEN** `st_hexagon(1.0, 0, 0)` is selected
- **THEN** the result decodes as a POLYGON (6 rings + closure)

### Requirement: Geometry processing functions
The library SHALL provide 54 geometry-processing SQL names (64 Rust declarations) per the normative table in the scenario below, in both nullability modules. Union-like functions (`ST_Union`, `ST_Collect`, `ST_MakeLine`) are included in their non-array `f`-overloads only; array-argument overloads are out of scope. `st_intersection` is declared with the `G: GeoType` generic (one declaration covers the `geometry` and `geography` overloads) plus a separate gridsize arity.

#### Scenario: Normative processing table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| ST_3DClosestPoint | st_3d_closest_point | geom1: Geometry, geom2: Geometry | Geometry |
| ST_3DLongestLine | st_3d_longest_line | geom1: Geometry, geom2: Geometry | Geometry |
| ST_3DShortestLine | st_3d_shortest_line | geom1: Geometry, geom2: Geometry | Geometry |
| ST_Boundary | st_boundary | p1: Geometry | Geometry |
| ST_BoundingDiagonal | st_bounding_diagonal | geom: Geometry, fits: Bool | Geometry |
| ST_BuildArea | st_build_area | p1: Geometry | Geometry |
| ST_Centroid | st_centroid | p1: Geometry | Geometry |
| ST_Centroid | st_centroid_spheroid | p1: Geography, p2: Bool | Geography |
| ST_ChaikinSmoothing | st_chaikin_smoothing | p1: Geometry, p2: Integer, p3: Bool | Geometry |
| ST_ClosestPoint | st_closest_point | geom1: Geometry, geom2: Geometry | Geometry |
| ST_Collect | st_collect | geom1: Geometry, geom2: Geometry | Geometry |
| ST_CollectionExtract | st_collection_extract | p1: Geometry | Geometry |
| ST_CollectionExtract | st_collection_extract_type | p1: Geometry, p2: Integer | Geometry |
| ST_CollectionHomogenize | st_collection_homogenize | p1: Geometry | Geometry |
| ST_ConcaveHull | st_concave_hull | param_geom: Geometry, param_pctconvex: Float8, param_allow_holes: Bool | Geometry |
| ST_ConvexHull | st_convex_hull | p1: Geometry | Geometry |
| ST_DelaunayTriangles | st_delaunay_triangles | g1: Geometry, tolerance: Float8, flags: Integer | Geometry |
| ST_Difference | st_difference | geom1: Geometry, geom2: Geometry, gridsize: Float8 | Geometry |
| ST_EndPoint | st_end_point | p1: Geometry | Geometry |
| ST_Envelope | st_envelope | p1: Geometry | Geometry |
| ST_ForceCollection | st_force_collection | p1: Geometry | Geometry |
| ST_ForcePolygonCCW | st_force_polygon_ccw | p1: Geometry | Geometry |
| ST_ForcePolygonCW | st_force_polygon_cw | p1: Geometry | Geometry |
| ST_ForceRHR | st_force_rhr | p1: Geometry | Geometry |
| ST_GeometricMedian | st_geometric_median | g: Geometry, tolerance: Float8, max_iter: Integer, fail_if_not_converged: Bool | Geometry |
| ST_Intersection | st_intersection | p1: Geography, p2: Geography | Geography |
| ST_Intersection | st_intersection_gridsize | geom1: Geometry, geom2: Geometry, gridsize: Float8 | Geometry |
| ST_LineMerge | st_line_merge | p1: Geometry | Geometry |
| ST_LineMerge | st_line_merge_directed | p1: Geometry, p2: Bool | Geometry |
| ST_LongestLine | st_longest_line | geom1: Geometry, geom2: Geometry | Geometry |
| ST_MakeLine | st_make_line | geom1: Geometry, geom2: Geometry | Geometry |
| ST_MakeValid | st_make_valid | p1: Geometry | Geometry |
| ST_MakeValid | st_make_valid_params | geom: Geometry, params: Text | Geometry |
| ST_MinimumBoundingCircle | st_minimum_bounding_circle | inputgeom: Geometry, segs_per_quarter: Integer | Geometry |
| ST_MinimumClearanceLine | st_minimum_clearance_line | p1: Geometry | Geometry |
| ST_Node | st_node | g: Geometry | Geometry |
| ST_Normalize | st_normalize | geom: Geometry | Geometry |
| ST_OffsetCurve | st_offset_curve | p1: Geometry, p2: Float8, p3: Text | Geometry |
| ST_OrientedEnvelope | st_oriented_envelope | p1: Geometry | Geometry |
| ST_RemovePoint | st_remove_point | p1: Geometry, p2: Integer | Geometry |
| ST_RemoveRepeatedPoints | st_remove_repeated_points | geom: Geometry, tolerance: Float8 | Geometry |
| ST_Reverse | st_reverse | p1: Geometry | Geometry |
| ST_SetEffectiveArea | st_set_effective_area | p1: Geometry, p2: Float8, p3: Integer | Geometry |
| ST_SharedPaths | st_shared_paths | geom1: Geometry, geom2: Geometry | Geometry |
| ST_ShortestLine | st_shortest_line | geom1: Geometry, geom2: Geometry | Geometry |
| ST_Simplify | st_simplify | p1: Geometry, p2: Float8 | Geometry |
| ST_Simplify | st_simplify_preserved | p1: Geometry, p2: Float8, p3: Bool | Geometry |
| ST_SimplifyPolygonHull | st_simplify_polygon_hull | geom: Geometry, vertex_fraction: Float8, is_outer: Bool | Geometry |
| ST_SimplifyPreserveTopology | st_simplify_preserve_topology | p1: Geometry, p2: Float8 | Geometry |
| ST_SimplifyVW | st_simplify_vw | p1: Geometry, p2: Float8 | Geometry |
| ST_Snap | st_snap | p1: Geometry, p2: Geometry, p3: Float8 | Geometry |
| ST_SnapToGrid | st_snap_to_grid | p1: Geometry, p2: Float8 | Geometry |
| ST_SnapToGrid | st_snap_to_grid_origin | p1: Geometry, p2: Float8, p3: Float8, p4: Float8, p5: Float8 | Geometry |
| ST_SnapToGrid | st_snap_to_grid_pair | p1: Geometry, p2: Geometry, p3: Float8, p4: Float8, p5: Float8, p6: Float8 | Geometry |
| ST_SnapToGrid | st_snap_to_grid_sx_sy | p1: Geometry, p2: Float8, p3: Float8 | Geometry |
| ST_Split | st_split | geom1: Geometry, geom2: Geometry | Geometry |
| ST_StartPoint | st_start_point | p1: Geometry | Geometry |
| ST_SymDifference | st_sym_difference | geom1: Geometry, geom2: Geometry, gridsize: Float8 | Geometry |
| ST_TriangulatePolygon | st_triangulate_polygon | g1: Geometry | Geometry |
| ST_UnaryUnion | st_unary_union | p1: Geometry, p2: Float8 | Geometry |
| ST_Union | st_union | geom1: Geometry, geom2: Geometry | Geometry |
| ST_Union | st_union_gridsize | geom1: Geometry, geom2: Geometry, gridsize: Float8 | Geometry |
| ST_VoronoiLines | st_voronoi_lines | g1: Geometry, tolerance: Float8, extend_to: Geometry | Geometry |
| ST_VoronoiPolygons | st_voronoi_polygons | g1: Geometry, tolerance: Float8, extend_to: Geometry | Geometry |

#### Scenario: Buffer
- **WHEN** `st_area(st_buffer(st_point(0.0, 0.0), 1.0))` is selected
- **THEN** the result is `π ± 0.01`

#### Scenario: Union of two squares
- **WHEN** `st_area(st_union(st_make_envelope(0,0,1,1,0), st_make_envelope(1,0,2,1,0)))` is selected
- **THEN** the result is `2.0`

#### Scenario: MakeValid on a bowtie
- **WHEN** `st_is_valid(st_make_valid(st_geom_from_text('POLYGON((0 0, 2 2, 0 2, 2 0, 0 0))')))` is selected
- **THEN** the result is `true`

### Requirement: Scalar measurement completion
The library SHALL provide 2 remaining scalar measurement SQL names (2 Rust declarations) per the normative table in the scenario below, in both nullability modules.

#### Scenario: Normative measures-completion table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| ST_Length2DSpheroid | st_length_2d_spheroid | p1: Geometry, p2: Text | Float8 |
| ST_NumPatches | st_num_patches | p1: Geometry | Integer |

#### Scenario: Area2D and NumPatches
- **WHEN** `st_num_patches(st_geom_from_text('CURVEPOLYGON(CIRCULARSTRING(0 0, 2 1, 4 0, 2 -1, 0 0))'))` is selected
- **THEN** the result is `1`

### Requirement: Geometry return typing
Functions whose SQL return type is `geometry` SHALL be declared with a Rust result type chosen by the mapping table in the scenario below: a concrete geometry struct where PostGIS guarantees the result class, `GeometryContainer` otherwise. Functions declared with the `G: GeoType` generic SHALL return `G`. The `functions_nullable` module wraps every result in `Nullable<T>` with the same mapping.

#### Scenario: Return-type mapping table
- **WHEN** geometry-returning declarations are generated
- **THEN** exactly these mappings apply:

| Rust result | SQL names |
|---|---|
| `Point` | ST_Centroid, ST_ClosestPoint, ST_3DClosestPoint, ST_EndPoint, ST_LineInterpolatePoint, ST_PointOnSurface, ST_StartPoint, ST_Point, ST_PointZ, ST_PointM, ST_PointZM, ST_MakePoint, ST_MakePointM |
| `LineString` | ST_ExteriorRing |
| `Polygon` | ST_Envelope, ST_MakeEnvelope, ST_TileEnvelope |
| `Geography` | ST_GeogFromText, ST_GeogFromWKB, ST_GeographyFromText, ST_Project, ST_Centroid (geography overload) |
| `G` (generic) | ST_SetSRID, ST_Intersection (geometry/geography overloads) |
| `GeometryContainer` | every other geometry-returning declaration |

#### Scenario: Exact decode
- **WHEN** `st_centroid(st_geom_from_text('POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))'))` is selected into a `Point`
- **THEN** the result loads as `Point { x: 1.0, y: 1.0 }`

#### Scenario: Container decode
- **WHEN** `st_buffer(st_point(0.0, 0.0), 1.0)` is selected into a `GeometryContainer<Point<2>>`
- **THEN** the result loads without an error and decodes as a polygon-like geometry

### Requirement: API manifest
The change SHALL keep a verification script that checks the per-group declaration counts against the design D2 breakdown, that the total declaration count equals 285 (282 macro declarations in `src/function_macros.rs` and `src/function_macros/*.rs` plus 3 hand-written generics in `src/functions.rs` / `src/functions_nullable.rs`), that the 27 removed legacy Rust declarations (16 SQL names) are absent, that the 11 new group-macro Rust names are present exactly once and the hand-written `st_summary` is present in both hand-written modules, that no name intersects another, and that the extraction step sees every declaration line. Name-level pinning of the full public surface is provided by the integration tests and `tests/legacy_api_compat_probe.rs`.

#### Scenario: Manifest check passes
- **WHEN** the script `openspec/changes/cleanup-function-surface/scripts/check_api_manifest.sh` is run from the repository root
- **THEN** it exits 0 and prints the per-group declaration counts

## ADDED Requirements

### Requirement: Bounding box functions
The library SHALL provide the bounding-box SQL name `ST_Expand` (2 Rust declarations) per the normative table in the scenario below, in both nullability modules.

#### Scenario: Normative bounding-box table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| ST_Expand | st_expand | geom: Geometry, dx: Float8 | Geometry |
| ST_Expand | st_expand_dy | geom: Geometry, dx: Float8, dy: Float8, dz: Float8, dm: Float8 | Geometry |

#### Scenario: NULL input on the nullable module
- **WHEN** `functions_nullable::st_expand` is called on a column holding SQL NULL and loaded via `.load::<Option<GeometryContainer>>()`
- **THEN** the result is `None` without an error

### Requirement: Source documentation policy
Comments in `src/` and `tests/` SHALL NOT reference OpenSpec change artifacts (`design.md`, `proposal.md`, spec files, `tasks.md`, or the `openspec/` directory). Every public function declaration SHALL document its behavior with Rust Doc — a behavior description, the SQL name, and an executable doc test that compiles the expression builder and runs with the test suite. Behavioral semantics SHALL be pinned by integration tests that run with the suite.

#### Scenario: No artifact references in comments
- **WHEN** `grep -rnE '//.*(design\.md|design D[0-9]|proposal|spec\.md|specs/|tasks\.md|openspec)' src/ tests/` is run from the repository root
- **THEN** it finds no matches — no comment in `src/` or `tests/` names a change artifact

#### Scenario: New declarations carry executable documentation
- **WHEN** the 12 declarations added by this change are inspected
- **THEN** each carries a Rust Doc block with a behavior description, an `SQL: <name>.` line, and a doc test that compiles the expression builder (no database required) and passes with `cargo test --all-features`

#### Scenario: Existing references are removed
- **WHEN** the documentation-cleanup task of this change is complete
- **THEN** the 93 pre-existing artifact references in `src/` and `tests/` comments are gone, rewritten as self-contained behavior documentation with no loss of normative content

### Requirement: Function catalog
The repository SHALL keep a root-level `FUNCTIONS.md` cataloging every unique SQL name declared by the crate exactly once: thirteen PostGIS-manual categories, each a table of SQL name (linked to its PostGIS 3.4 manual page), Rust name(s), documentation-verified availability version, and a one-line description from the official PostGIS documentation. `README.md` SHALL keep only usage-oriented information plus a pointer to the catalog.

#### Scenario: Catalog consistency check passes
- **WHEN** the script `openspec/changes/cleanup-function-surface/scripts/check_function_catalog.sh` is run from the repository root
- **THEN** it exits 0: every unique `#[sql_name="…"]` value in `src/` appears exactly once as a Function link target in `FUNCTIONS.md`, the catalog row count equals the number of unique SQL names, every Function link matches the PostGIS 3.4 manual URL pattern except the documented `ST_Length2DSpheroid` exception, every Since cell matches the verified per-function dataset embedded inline in the script (source data: `openspec/changes/cleanup-function-surface/data/function-since.tsv`), and the README contains no manual-3.4 function links and links to `FUNCTIONS.md`

#### Scenario: README keeps usage information only
- **WHEN** the README is inspected after the change
- **THEN** it contains the introduction, "Example of Usage", "How to Remove Automatically Generated Types From Schema", "How to Run Tests", "Benchmarking and profiling", and a pointer to `FUNCTIONS.md` — and no per-function listing
