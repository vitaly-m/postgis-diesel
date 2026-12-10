#![cfg(feature = "serde_geojson")]
//! Characterization tests pinning
//! `openspec/changes/optimize-transform-hot-paths/specs/transform-performance/spec.md:51-82`
//! ("GeoJSON serialization output stays byte-identical" / "GeoJSON parsing
//! preserves results with constant-per-geometry allocations").
//!
//! Golden `serde_json::to_vec` byte constants for `Point`, `PointZ`,
//! `MultiPoint`, `LineString`, `MultiLineString`, `Polygon`, `MultiPolygon`
//! (WGS84, n=10 fixtures) are pinned from the pre-change output — the byte
//! identity must hold after improvement C. Error-message pins cover the
//! non-WGS84 serialize rejection (`check_srid_wgs84!` semantics) and the
//! string-in-coordinate deserialize error. A parse-result parity fixture
//! asserts that deserializing the canonical (golden) bytes yields the same
//! value the pre-change parser produced.
//!
//! The allocation-budget assertions live in `tests/alloc_budget_test.rs`
//! and are intentionally RED until tasks 4.2–4.3 land (expected RED: 1009 /
//! 1022 allocs per `evidence/exp3-geojson.md` vs the ≤ 8 / ≤ 16 budget).

use postgis_diesel::types::{
    GeometryContainer, LineString, MultiLineString, MultiPoint, MultiPolygon, Point, PointZ,
    Polygon,
};

/// SRID carried by every fixture.
const SRID: Option<u32> = Some(4326);

// ---------------------------------------------------------------- fixtures

fn point_fixture() -> Point {
    Point::new(1.5, 2.5, SRID)
}

fn point_z_fixture() -> PointZ {
    PointZ::new(1.5, 2.5, 3.5, SRID)
}

fn multi_point_fixture() -> MultiPoint<Point> {
    let mut mp = MultiPoint::with_capacity(SRID, 10);
    mp.add_points((1..=10).map(|i| Point::new(i as f64, 2.0 * i as f64, SRID)));
    mp
}

fn line_string_fixture() -> LineString<Point> {
    let mut line = LineString::with_capacity(SRID, 10);
    line.add_points((1..=10).map(|i| Point::new(i as f64, 2.0 * i as f64, SRID)))
        .unwrap();
    line
}

fn multi_line_string_fixture() -> MultiLineString<Point> {
    let mut mls = MultiLineString::new(SRID);
    for k in 0..2 {
        mls.add_line_with_cap(5);
        mls.add_points((1..=5).map(|i| Point::new((k * 5 + i) as f64, 2.0 * i as f64, SRID)))
            .unwrap();
    }
    mls
}

fn polygon_fixture() -> Polygon<Point> {
    let mut poly = Polygon::with_capacity(SRID, 2);
    poly.add_points((1..=5).map(|i| Point::new(i as f64, 2.0 * i as f64, SRID)))
        .unwrap();
    poly.add_ring_with_capacity(5);
    poly.add_points((1..=5).map(|i| Point::new(10.0 + i as f64, 2.0 * i as f64, SRID)))
        .unwrap();
    poly
}

fn multi_polygon_fixture() -> MultiPolygon<Point> {
    let mut mp = MultiPolygon::with_capacity(SRID, 2);
    for k in 0..2 {
        mp.add_empty_polygon_with_capacity(5);
        mp.add_points((1..=5).map(|i| Point::new((k * 5 + i) as f64, 2.0 * i as f64, SRID)))
            .unwrap();
    }
    mp
}

// ------------------------------------------------- golden bytes (n=10)

const POINT_GOLDEN: &[u8] = br#"{"type":"Point","coordinates":[1.5,2.5]}"#;
const POINT_Z_GOLDEN: &[u8] = br#"{"type":"Point","coordinates":[1.5,2.5,3.5]}"#;
const MULTI_POINT_GOLDEN: &[u8] = br#"{"type":"MultiPoint","coordinates":[[1.0,2.0],[2.0,4.0],[3.0,6.0],[4.0,8.0],[5.0,10.0],[6.0,12.0],[7.0,14.0],[8.0,16.0],[9.0,18.0],[10.0,20.0]]}"#;
const LINE_STRING_GOLDEN: &[u8] = br#"{"type":"LineString","coordinates":[[1.0,2.0],[2.0,4.0],[3.0,6.0],[4.0,8.0],[5.0,10.0],[6.0,12.0],[7.0,14.0],[8.0,16.0],[9.0,18.0],[10.0,20.0]]}"#;
const MULTI_LINE_STRING_GOLDEN: &[u8] = br#"{"type":"MultiLineString","coordinates":[[[1.0,2.0],[2.0,4.0],[3.0,6.0],[4.0,8.0],[5.0,10.0]],[[6.0,2.0],[7.0,4.0],[8.0,6.0],[9.0,8.0],[10.0,10.0]]]}"#;
const POLYGON_GOLDEN: &[u8] = br#"{"type":"Polygon","coordinates":[[[1.0,2.0],[2.0,4.0],[3.0,6.0],[4.0,8.0],[5.0,10.0]],[[11.0,2.0],[12.0,4.0],[13.0,6.0],[14.0,8.0],[15.0,10.0]]]}"#;
const MULTI_POLYGON_GOLDEN: &[u8] = br#"{"type":"MultiPolygon","coordinates":[[[[1.0,2.0],[2.0,4.0],[3.0,6.0],[4.0,8.0],[5.0,10.0]]],[[[6.0,2.0],[7.0,4.0],[8.0,6.0],[9.0,8.0],[10.0,10.0]]]]}"#;

// -------------------------------------------------------- byte identity

#[test]
fn serialize_point_matches_golden_bytes() {
    assert_eq!(serde_json::to_vec(&point_fixture()).unwrap(), POINT_GOLDEN);
}

#[test]
fn serialize_pointz_matches_golden_bytes() {
    assert_eq!(
        serde_json::to_vec(&point_z_fixture()).unwrap(),
        POINT_Z_GOLDEN
    );
}

#[test]
fn serialize_multi_point_matches_golden_bytes() {
    assert_eq!(
        serde_json::to_vec(&multi_point_fixture()).unwrap(),
        MULTI_POINT_GOLDEN
    );
}

#[test]
fn serialize_line_string_matches_golden_bytes() {
    assert_eq!(
        serde_json::to_vec(&line_string_fixture()).unwrap(),
        LINE_STRING_GOLDEN
    );
}

#[test]
fn serialize_multi_line_string_matches_golden_bytes() {
    assert_eq!(
        serde_json::to_vec(&multi_line_string_fixture()).unwrap(),
        MULTI_LINE_STRING_GOLDEN
    );
}

#[test]
fn serialize_polygon_matches_golden_bytes() {
    assert_eq!(
        serde_json::to_vec(&polygon_fixture()).unwrap(),
        POLYGON_GOLDEN
    );
}

#[test]
fn serialize_multi_polygon_matches_golden_bytes() {
    assert_eq!(
        serde_json::to_vec(&multi_polygon_fixture()).unwrap(),
        MULTI_POLYGON_GOLDEN
    );
}

// ------------------------------------------------- non-WGS84 serialize

#[test]
fn serialize_non_wgs84_point_rejected_with_same_message() {
    let point = Point::new(1.5, 2.5, Some(4324));
    let err = serde_json::to_string(&point).unwrap_err();
    assert_eq!(err.to_string(), "Invalid SRID 4324");
}

#[test]
fn serialize_non_wgs84_line_string_rejected_with_same_message() {
    let mut line = LineString::<Point>::with_capacity(Some(4324), 2);
    line.add_points((1..=2).map(|i| Point::new(i as f64, i as f64, Some(4324))))
        .unwrap();
    let err = serde_json::to_string(&line).unwrap_err();
    assert_eq!(err.to_string(), "Invalid SRID 4324");
}

// ------------------------------------------- string-in-coordinate pins

#[test]
fn deserialize_string_in_coordinate_line_string_message_pinned() {
    let bad = "{\"type\":\"LineString\",\"coordinates\":[[\"a\",2.0],[3.0,4.0]]}";
    let err = serde_json::from_str::<LineString<Point>>(bad).unwrap_err();
    assert_eq!(
        err.to_string(),
        "invalid type: string \"a\", expected f64 at line 1 column 40"
    );
}

#[test]
fn deserialize_string_in_coordinate_polygon_message_pinned() {
    let bad = "{\"type\":\"Polygon\",\"coordinates\":[[[1.0,2.0],[\"a\",4.0]]]}";
    let err = serde_json::from_str::<Polygon<Point>>(bad).unwrap_err();
    assert_eq!(
        err.to_string(),
        "invalid type: string \"a\", expected f64 at line 1 column 48"
    );
}

// ------------------------------------------------ parse-result parity

#[test]
fn parse_point_matches_fixture() {
    let decoded: Point = serde_json::from_slice(POINT_GOLDEN).unwrap();
    assert_eq!(decoded, point_fixture());
}

#[test]
fn parse_pointz_matches_fixture() {
    let decoded: PointZ = serde_json::from_slice(POINT_Z_GOLDEN).unwrap();
    assert_eq!(decoded, point_z_fixture());
}

#[test]
fn parse_multi_point_matches_fixture() {
    let decoded: MultiPoint<Point> = serde_json::from_slice(MULTI_POINT_GOLDEN).unwrap();
    assert_eq!(decoded, multi_point_fixture());
}

#[test]
fn parse_line_string_matches_fixture() {
    let decoded: LineString<Point> = serde_json::from_slice(LINE_STRING_GOLDEN).unwrap();
    assert_eq!(decoded, line_string_fixture());
}

#[test]
fn parse_multi_line_string_matches_fixture() {
    let decoded: MultiLineString<Point> = serde_json::from_slice(MULTI_LINE_STRING_GOLDEN).unwrap();
    assert_eq!(decoded, multi_line_string_fixture());
}

#[test]
fn parse_polygon_matches_fixture() {
    let decoded: Polygon<Point> = serde_json::from_slice(POLYGON_GOLDEN).unwrap();
    assert_eq!(decoded, polygon_fixture());
}

#[test]
fn parse_multi_polygon_matches_fixture() {
    let decoded: MultiPolygon<Point> = serde_json::from_slice(MULTI_POLYGON_GOLDEN).unwrap();
    assert_eq!(decoded, multi_polygon_fixture());
}

// ------------------------------------- short-coordinate message pin

// The streaming deserialize parser (task 4.3) produces an error whose text
// differs from the pre-change serde-based parser for malformed short
// coordinates: the pre-change parser emitted the per-type suffix via
// `T::from_geo_coordinates` ("invalid size N for Point"), while the streaming
// parser — which validates the raw stack-resident coordinate before calling
// `T::new_point` — reports only the arity ("invalid size N"). The error *kind*
// (a `serde_json::Error` wrapping a `PointConstructorError` from coordinate
// validation, mapped through the same "invalid coordinates: " prefix) is
// unchanged; only the size-message text diverges. This pin documents that
// divergence and locks the new message so it cannot drift silently.
#[test]
fn deserialize_short_coordinate_message_pinned() {
    let bad = "{\"type\":\"LineString\",\"coordinates\":[[1.0],[3.0,4.0]]}";
    let err = serde_json::from_str::<LineString<Point>>(bad).unwrap_err();
    assert_eq!(
        err.to_string(),
        "invalid coordinates: can't construct point: invalid size 1 at line 1 column 42"
    );
}

// ---------------------------------------------------------------------------
// GeoJsonGeometry surface pin (design D4, change `optimize-transform-hot-paths`).
//
// The `to_geo_coordinates` / `from_geo_coordinates` methods were removed as
// dead code (design D4): after the streaming rewrite (tasks 4.2–4.3) they
// had no production caller. The `GeoJsonGeometry` trait stays as a marker —
// it backs the `T: GeoJsonGeometry<f64> + PointT` deserialize bound on
// `GeometryContainer` (`src/types.rs:364-374`), `Feature`
// (`src/types.rs:415-423`), `FeatureCollection` (`src/types.rs:429-437`) and
// the manual composite `Deserialize` impls. The compile-time pins below fail
// to build if any impl satisfying those bounds for the concrete point types
// disappears; the round-trip test pins the derived `Deserialize` impls
// behaviorally.
#[test]
fn geojson_geometry_trait_bounds_stay_satisfiable() {
    use postgis_diesel::types::{Feature, FeatureCollection};

    fn require_deserialize<'de, T: serde::Deserialize<'de>>() {}

    require_deserialize::<GeometryContainer<Point>>();
    require_deserialize::<GeometryContainer<PointZ>>();
    require_deserialize::<Feature<Point, serde_json::Value>>();
    require_deserialize::<FeatureCollection<Point, serde_json::Value>>();
}

#[test]
fn geometry_container_geojson_round_trip() {
    let point_container = GeometryContainer::Point(point_fixture());
    let json = serde_json::to_string(&point_container).unwrap();
    let back: GeometryContainer<Point> = serde_json::from_str(&json).unwrap();
    assert_eq!(back, point_container);

    let line_container = GeometryContainer::LineString(line_string_fixture());
    let json = serde_json::to_string(&line_container).unwrap();
    let back: GeometryContainer<Point> = serde_json::from_str(&json).unwrap();
    assert_eq!(back, line_container);
}
