# postgis-sql-functions Specification

## Purpose

Scalar `ST_*` SQL function bindings for `postgis_diesel`: the dual-nullability declaration generator (`functions::` returns `T`, `functions_nullable::` returns `Nullable<T>`) and the scalar function surface built on it — accessors, measures, validation and output formats — so Diesel queries can call PostGIS scalar SQL functions with correct nullability and SQL names. Reference: the PostGIS 3.4 manual.

## Requirements

### Requirement: Dual-nullability declaration generator
The library SHALL generate SQL function declarations from a single `macro_rules!` generator (`src/function_macros.rs`): `postgis_diesel::functions` returns `T`, `postgis_diesel::functions_nullable` returns `Nullable<T>`; arity, SQL names and argument order are defined by one shared generator table. Reference: the PostGIS 3.4 manual; in the delta tables `G` = `<G: GeoType>`, `geom` = `Geometry`, types are from `diesel::sql_types`.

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

### Requirement: Scalar geometry accessors
The library SHALL provide 19 scalar accessor/SRS functions per the normative table in the scenario below, in both nullability modules.

#### Scenario: Normative accessors table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| SQL | Rust | Arguments | Returns |
|---|---|---|---|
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

### Requirement: Measurement functions
The library SHALL provide 23 measurement declarations (19 SQL names) per the normative table in the scenario below, in both nullability modules.

#### Scenario: Normative measurements table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| SQL | Rust | Arguments | Returns |
|---|---|---|---|
| ST_Angle | st_angle | line1: geom, line2: geom | Float8 |
| ST_Angle | st_angle_3pts | p1: geom, p2: geom, p3: geom | Float8 |
| ST_Angle | st_angle_4pts | p1: geom, p2: geom, p3: geom, p4: geom | Float8 |
| ST_Area | st_area | G | Float8 |
| ST_Azimuth | st_azimuth | origin: G, target: G | Float8 |
| ST_Distance | st_distance | left: G, right: G | Float8 |
| ST_DistanceSphere | st_distance_sphere | left: geom, right: geom | Float8 |
| ST_DistanceSpheroid | st_distance_spheroid | left: geom, right: geom, spheroid: Text | Float8 |
| ST_FrechetDistance | st_frechet_distance | left: geom, right: geom | Float8 |
| ST_FrechetDistance | st_frechet_distance_densify | left: geom, right: geom, densify_frac: Float8 | Float8 |
| ST_HausdorffDistance | st_hausdorff_distance | left: geom, right: geom | Float8 |
| ST_HausdorffDistance | st_hausdorff_distance_densify | left: geom, right: geom, densify_frac: Float8 | Float8 |
| ST_Length | st_length | G | Float8 |
| ST_Length2D | st_length_2d | geom | Float8 |
| ST_LengthSpheroid | st_length_spheroid | geom, spheroid: Text | Float8 |
| ST_MaxDistance | st_max_distance | left: geom, right: geom | Float8 |
| ST_MinimumClearance | st_minimum_clearance | geom | Float8 |
| ST_Perimeter | st_perimeter | G | Float8 |
| ST_Perimeter2D | st_perimeter_2d | geom | Float8 |
| ST_3DDistance | st_3d_distance | left: geom, right: geom | Float8 |
| ST_3DLength | st_3d_length | geom | Float8 |
| ST_3DPerimeter | st_3d_perimeter | geom | Float8 |
| ST_3DMaxDistance | st_3d_max_distance | left: geom, right: geom | Float8 |

#### Scenario: Area and perimeter of a square
- **WHEN** `st_area` and `st_perimeter` are selected for `POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))`
- **THEN** the results are `4.0` and `8.0`

#### Scenario: 3D length of a Z line
- **WHEN** `st_length` and `st_3d_length` are selected for `LINESTRING Z (0 0 0, 0 0 4)`
- **THEN** the results are `4.0` and `4.0`, and for `LINESTRING Z (3 4 0, 3 4 12)` — `0.0` (2D projection) and `12.0` (3D) respectively

#### Scenario: Spherical distance
- **WHEN** `st_distance_sphere` is computed between `(0 0)` and `(0 1)` (SRID 4326)
- **THEN** the result is ≈ 111195 m (1 % tolerance)

### Requirement: Geometry validation
The library SHALL provide the validation functions of the normative table in the scenario below, in both nullability modules.

#### Scenario: Normative validation table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| SQL | Rust | Arguments | Returns |
|---|---|---|---|
| ST_IsValid | st_is_valid | geom | Bool |
| ST_IsValid | st_is_valid_flags | geom, flags: Integer | Bool |
| ST_IsValidReason | st_is_valid_reason | geom | Text |

#### Scenario: Invalid bowtie polygon
- **WHEN** `st_is_valid` is selected for `POLYGON((0 0, 2 2, 0 2, 2 0, 0 0))`
- **THEN** the result is `false`

#### Scenario: Invalidity reason
- **WHEN** `st_is_valid_reason` is selected for the same geometry
- **THEN** the result is a string containing `Self-intersection`

### Requirement: Geometry output formats
The library SHALL provide 27 output declarations (12 SQL names) per the normative table in the scenario below, in both nullability modules. The overall change scope — 52 PostGIS SQL functions, 72 Rust declarations (19 accessors/SRS + 23 measures + 3 validation + 27 output).

#### Scenario: Normative output table
- **WHEN** modules `functions` and `functions_nullable` are built
- **THEN** exactly these declarations are available:

| SQL | Rust | Arguments | Returns |
|---|---|---|---|
| ST_AsText | st_as_text | G | Text |
| ST_AsText | st_as_text_maxdd | G, maxdd: Integer | Text |
| ST_AsEWKT | st_as_ewkt | G | Text |
| ST_AsEWKT | st_as_ewkt_maxdd | G, maxdd: Integer | Text |
| ST_AsBinary | st_as_binary | G | Bytea |
| ST_AsBinary | st_as_binary_endian | G, endian: Text | Bytea |
| ST_AsEWKB | st_as_ewkb | geom | Bytea |
| ST_AsEWKB | st_as_ewkb_endian | geom, endian: Text | Bytea |
| ST_AsHEXEWKB | st_as_hexewkb | geom | Text |
| ST_AsHEXEWKB | st_as_hexewkb_encoding | geom, encoding: Text | Text |
| ST_AsGeoJSON | st_as_geojson | G | Text |
| ST_AsGeoJSON | st_as_geojson_maxdd | G, maxdd: Integer | Text |
| ST_AsGeoJSON | st_as_geojson_maxdd_options | G, maxdd: Integer, options: Integer | Text |
| ST_AsGML | st_as_gml | G | Text |
| ST_AsGML | st_as_gml_maxdd | G, maxdd: Integer | Text |
| ST_AsGML | st_as_gml_maxdd_options | G, maxdd: Integer, options: Integer | Text |
| ST_AsKML | st_as_kml | G | Text |
| ST_AsKML | st_as_kml_maxdd | G, maxdd: Integer | Text |
| ST_AsSVG | st_as_svg | G | Text |
| ST_AsSVG | st_as_svg_rel | G, rel: Integer | Text |
| ST_AsSVG | st_as_svg_rel_maxdd | G, rel: Integer, maxdd: Integer | Text |
| ST_AsEncodedPolyline | st_as_encoded_polyline | geom | Text |
| ST_AsEncodedPolyline | st_as_encoded_polyline_precision | geom, precision: Integer | Text |
| ST_AsLatLonText | st_as_latlon_text | geom | Text |
| ST_AsLatLonText | st_as_latlon_text_format | geom, format: Text | Text |
| ST_GeoHash | st_geohash | geom | Text |
| ST_GeoHash | st_geohash_maxchars | geom, maxchars: Integer | Text |

#### Scenario: WKT with digit limit
- **WHEN** `st_as_text_maxdd(g, 2)` is selected for `POINT(1.123456789 2.987654321)`
- **THEN** the result is `POINT(1.12 2.99)`

#### Scenario: Valid GeoJSON
- **WHEN** `st_as_geojson` is selected for `POINT(1 2)`
- **THEN** the result parses as GeoJSON containing `"type":"Point"`

#### Scenario: Binary formats
- **WHEN** `st_as_binary` and `st_as_ewkb` are selected for `POINT(1 2)`
- **THEN** `Vec<u8>` values are returned that the library's existing EWKB decoder parses back into an equivalent geometry

### Requirement: Naming and arity conventions
The Rust name of every function SHALL be `st_` + snake_case(SQL name); the base Rust name carries the canonical (most general) arity, each additional arity of an optional parameter gets a suffix named after the first extra parameter (`_maxdd`, `_flags`, `_endian`, `_encoding`, `_rel`, `_precision`, `_format`, `_maxchars`, `_densify`, `_3pts`, `_4pts`, `_options` — cumulative). Names in the normative tables are the public contract.

#### Scenario: Suffixed arities do not conflict
- **WHEN** `st_as_gml`, `st_as_gml_maxdd` and `st_as_gml_maxdd_options` are declared in one module
- **THEN** all three resolve separately and each invokes SQL name `ST_AsGML` with its own arity

### Requirement: Minimum PostGIS version
Every new function SHALL exist in PostGIS 3.3 (the docker-compose environment); library documentation MUST state the general minimum of PostGIS ≥ 3.0 and explicitly mark `st_frechet_distance`/`st_frechet_distance_densify` as requiring PostGIS ≥ 3.2.

#### Scenario: Missing function detected in the test environment
- **WHEN** an integration test calls a function absent from PostGIS 3.3
- **THEN** the test fails with `function ... does not exist`, and such a function does not ship until confirmed
