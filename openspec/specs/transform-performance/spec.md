# transform-performance Specification

## Purpose
Defines the observable contracts for geometry transformations between Rust values and SQL (EWKB) / GeoJSON representations: output byte stability, error-kind parity, allocation budgets, and the benchmark reporting that proves each performance improvement.

## Requirements

### Requirement: SQLite geometry blob write performs exactly one allocation

Serializing any EWKB-serializable geometry to a SQLite `Geometry` value SHALL perform exactly one heap allocation whose capacity equals the exact EWKB byte length of that value, and the produced blob bytes SHALL be identical to the current `write_to_sql(true, ..)` output.

#### Scenario: LineString one-allocation budget

- **WHEN** a `LineString<Point>` (n=1000, SRID 4326) is serialized through `ToSql<Geometry, Sqlite>` under the counting allocator
- **THEN** exactly 1 allocation occurs and its requested capacity equals the emitted blob length

#### Scenario: Blob byte identity

- **WHEN** the SQLite blob bytes are compared with `write_to_sql(true, ..)` into a plain buffer for each EWKB-serializable type
- **THEN** the byte sequences are equal for every type covered by the `impl_to_sql_geometry!` / `impl_point_to_sql_geometry!` macros

### Requirement: EWKB read preserves values and error kinds after acceleration

Rewiring the EWKB read path SHALL preserve, for every geometry type, the decoded values, the accepted/rejected input classification, and the error kinds of the current implementation; truncated input SHALL keep surfacing `std::io::ErrorKind::UnexpectedEof`.

#### Scenario: Dimensional matrix decode parity

- **WHEN** EWKB bytes for 2D, Z, M and ZM points inside `LineString`, `MultiPoint`, `Polygon`, `MultiLineString`, `MultiPolygon` and `GeometryCollection` are decoded in little-endian and big-endian
- **THEN** decoded values equal the fixture values, including SRID and dimension flags

#### Scenario: Truncation error parity

- **WHEN** an EWKB buffer is truncated at any offset inside the coordinate payload
- **THEN** `read_from_sql` returns `Err` with `ErrorKind::UnexpectedEof` for every composite type, as before

### Requirement: EWKB read performs no per-coordinate allocation

Decoding a composite geometry SHALL allocate no heap memory per coordinate beyond the storage of the resulting point (sub)vectors; the point count read from the wire SHALL be used to reserve capacity once.

#### Scenario: LineString read allocation budget

- **WHEN** a `LineString<Point>` with n=1000 is decoded under the counting allocator
- **THEN** the number of allocations does not exceed the current baseline of 1 (the points vector) and no allocation occurs per coordinate

#### Scenario: Polygon ring allocation budget

- **WHEN** a `Polygon` with k rings is decoded under the counting allocator
- **THEN** allocations do not exceed one points vector per ring plus the rings container

### Requirement: GeoJSON serialization output stays byte-identical

Streaming GeoJSON `Serialize` SHALL emit byte-identical JSON for every geometry type compared with the pre-change serde_json output for the same value, and SHALL keep rejecting non-WGS84 SRIDs with the current error semantics.

#### Scenario: LineString byte identity

- **WHEN** a `LineString<Point>` (WGS84, n=10 and n=1000) is serialized with `serde_json::to_vec`
- **THEN** the bytes equal the pre-change golden bytes captured by the characterization test

#### Scenario: Non-WGS84 SRID still rejected

- **WHEN** a geometry whose SRID is not 4326 is serialized
- **THEN** serialization fails with the same error as before the change

### Requirement: GeoJSON parsing preserves results with constant-per-geometry allocations

Streaming GeoJSON `Deserialize` SHALL produce values equal to the current parser for valid input and error text for the malformed-coordinate cases pinned by the characterization tests; parsing SHALL use no per-coordinate heap vectors.

#### Scenario: Parse result parity

- **WHEN** canonical GeoJSON for each affected type is deserialized
- **THEN** the decoded value equals the value produced by the pre-change parser

#### Scenario: String coordinate element error parity

- **WHEN** a coordinate array contains a string element instead of a number
- **THEN** deserialization fails with the same serde error message as the pre-change parser

#### Scenario: No per-coordinate intermediate allocation

- **WHEN** a `LineString<Point>` GeoJSON with n=1000 is deserialized under the counting allocator
- **THEN** the allocation count is within the streaming budget (≤ 16) and does not grow with n

### Requirement: Before/after benchmark report per improvement

Each improvement section of the change SHALL conclude with a benchmark report saved under `openspec/changes/optimize-transform-hot-paths/reports/` that lists, for every geometry type touched by that improvement, the median time and allocation count before and after, produced with the criterion configuration recorded in the report.

#### Scenario: Report content after an improvement

- **WHEN** an improvement section is implemented and its report is written
- **THEN** the report contains a before/after table with a row for every touched geometry type, the criterion command line, run count, and the date

#### Scenario: Baseline captured before implementation

- **WHEN** any implementation task of this change is started
- **THEN** `reports/baseline.md` already exists and contains the pre-change medians for the EWKB, GeoJSON and SQLite bench groups under the recorded configuration
