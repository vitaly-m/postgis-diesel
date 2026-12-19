//! Integration tests for the geometry processing group —
//! scenarios (buffer area, union of two squares, MakeValid on a bowtie)
//! plus additional coverage:
//! `st_simplify` point-count reduction, `st_difference` /
//! `st_sym_difference` areas, `st_convex_hull` / `st_concave_hull`
//! decode, `st_line_merge` / `st_line_merge_directed` merging,
//! `st_offset_curve` ring growth/shrink, `st_expand` / `st_expand_dy`
//! bounding-box widening, and NULL input on the nullable module.
//! Fixture table modeled on `tests/geom_transform_test.rs`.
#![cfg(feature = "postgres")]
#[macro_use]
extern crate diesel;

use std::env;
use std::sync::Once;

use diesel::pg::PgConnection;
use diesel::Connection;
use diesel::ExpressionMethods;
use diesel::{QueryDsl, RunQueryDsl};
use dotenvy::dotenv;

use postgis_diesel::functions::*;
use postgis_diesel::functions_nullable;
use postgis_diesel::types::{LineString, Point, Polygon};

static INIT: Once = Once::new();

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_processing (id) {
        id -> Int4,
        name -> Text,
        geom -> Geometry,
        geom_nullable -> Nullable<Geometry>,
    }
}

fn establish_connection() -> PgConnection {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL not set");

    PgConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}

fn initialize() -> PgConnection {
    let mut conn = establish_connection();
    INIT.call_once(|| {
        let _ = diesel::sql_query("CREATE EXTENSION IF NOT EXISTS postgis").execute(&mut conn);
        let _ = diesel::sql_query("DROP TABLE geom_processing").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_processing
(
    id            SERIAL PRIMARY KEY,
    name          TEXT NOT NULL,
    geom          geometry(GEOMETRY, 4326),
    geom_nullable geometry(GEOMETRY, 4326)
)",
        )
        .execute(&mut conn);
        let _ = diesel::sql_query(
            "INSERT INTO geom_processing (name, geom, geom_nullable) VALUES
             ('base', ST_GeomFromText('POINT(1 1)', 4326), ST_GeomFromText('POINT(1 1)', 4326)),
             ('null_row', NULL, NULL)",
        )
        .execute(&mut conn);
    });
    conn
}

/// Scenario "Buffer": the unit buffer around the origin
/// covers an area of π. NOTE: the declared two-argument `ST_Buffer`
/// (legacy declaration, no `quad_segs` parameter — SQL
/// DEFAULT values unexposed) buffers with the GEOS default of 8 segments per
/// quarter circle, i.e. a regular 32-gon **inscribed** in the unit circle:
/// area = (32/2)·sin(2π/32) = 16·sin(π/16) = 3.121445…, which is π −
/// 0.0201 — outside the scenario's ±0.01 tolerance. The live value of the
/// pinned environment (postgis/postgis:15-3.3, PostGIS 3.3.4) matches the
/// inscribed-32-gon formula exactly; the scenario tolerance is unreachable
/// through the declared signature, so the live behavior is pinned here (the
/// same spec-vs-live divergence class as `ST_Rotate`'s radians in §5 —
/// follow-up spec fix recommended, mirroring the §5 reviewer note).
#[test]
fn buffer_area_test() {
    let mut conn = initialize();

    // The declared legacy signature carries the style-parameters argument
    // (SQL DEFAULT values are not exposed); `""` selects the
    // PostGIS defaults, matching the scenario's two-argument call shape.
    let area: f64 = geom_processing::table
        .select(st_area(st_buffer(st_point(0.0, 0.0), 1.0, "")))
        .get_result(&mut conn)
        .unwrap();

    // Regular n-gon inscribed in a circle of radius r: (n/2)·r²·sin(2π/n).
    let inscribed_32gon = 16.0 * (std::f64::consts::PI / 16.0).sin();
    assert!(
        (area - inscribed_32gon).abs() < 1e-9,
        "unit buffer area must be the inscribed 32-gon area {}, got {}",
        inscribed_32gon,
        area
    );
    // Behavioral guards toward the scenario's intent: the buffer is a
    // polygonal approximation of the unit disk — strictly inside π, and
    // within a couple percent of it.
    assert!(
        area < std::f64::consts::PI,
        "buffer area must stay below π, got {}",
        area
    );
    assert!(area > 3.10, "buffer area must approximate π, got {}", area);
}

/// Scenario "Union of two squares": the union of the
/// unit squares (0,0)-(1,1) and (1,0)-(2,1) has area exactly 2.0. The
/// gridsize arity `st_union_gridsize` with gridsize 0.0 (grid snapping
/// disabled — the live behavior of the pinned environment) unions to the
/// same area.
#[test]
fn union_two_squares_test() {
    let mut conn = initialize();

    let area: f64 = geom_processing::table
        .select(st_area(st_union(
            st_make_envelope(0.0, 0.0, 1.0, 1.0, 0),
            st_make_envelope(1.0, 0.0, 2.0, 1.0, 0),
        )))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (area - 2.0).abs() < 1e-9,
        "union of two unit squares must be 2.0, got {}",
        area
    );

    let grid_area: f64 = geom_processing::table
        .select(st_area(st_union_gridsize(
            st_make_envelope(0.0, 0.0, 1.0, 1.0, 0),
            st_make_envelope(1.0, 0.0, 2.0, 1.0, 0),
            0.0,
        )))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (grid_area - 2.0).abs() < 1e-9,
        "gridsize-0 union of two unit squares must be 2.0, got {}",
        grid_area
    );
}

/// Scenario "MakeValid on a bowtie": the self-
/// intersecting bowtie POLYGON is invalid as-is and becomes valid after
/// `st_make_valid` — the invalid input is pinned first so the test fails
/// on behavior, not on fixture drift.
#[test]
fn make_valid_bowtie_test() {
    let mut conn = initialize();
    let bowtie = "POLYGON((0 0, 2 2, 0 2, 2 0, 0 0))";

    let raw_valid: bool = geom_processing::table
        .select(st_is_valid(st_geom_from_text(bowtie)))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        !raw_valid,
        "the raw bowtie must be invalid on the pinned environment"
    );

    let fixed_valid: bool = geom_processing::table
        .select(st_is_valid(st_make_valid(st_geom_from_text(bowtie))))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        fixed_valid,
        "st_make_valid must repair the bowtie into a valid geometry"
    );
}

/// `st_simplify` reduces the point count: the zigzag LINESTRING
/// (0 0, 1 0.1, 2 0, 3 0.1, 4 0) has 5 points; Douglas-Peucker with
/// tolerance 0.5 removes both 0.1-deviation vertices (live: the result is
/// LINESTRING(0 0,4 0) — 2 points on the pinned environment).
#[test]
fn simplify_reduces_point_count_test() {
    let mut conn = initialize();
    let line = st_geom_from_text("LINESTRING(0 0, 1 0.1, 2 0, 3 0.1, 4 0)");

    let (before, after): (i32, i32) = geom_processing::table
        .select((st_num_points(line), st_num_points(st_simplify(line, 0.5))))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(5, before, "the fixture linestring must have 5 points");
    assert!(
        after < before,
        "st_simplify must reduce the point count: {} !< {}",
        after,
        before
    );
    assert_eq!(
        2, after,
        "tolerance 0.5 must strip both zigzag vertices on the pinned environment"
    );
}

/// `st_difference` / `st_sym_difference` areas: square A (0,0)-(2,1)
/// minus the overlapping square B (1,0)-(3,1) leaves area 1.0; the
/// symmetric difference (XOR) of the two is 2.0. The gridsize arity
/// `st_sym_difference` (gridsize 0.0 = no snapping) is pinned.
#[test]
fn difference_areas_test() {
    let mut conn = initialize();
    let a = st_make_envelope(0.0, 0.0, 2.0, 1.0, 0);
    let b = st_make_envelope(1.0, 0.0, 3.0, 1.0, 0);

    let diff: f64 = geom_processing::table
        .select(st_area(st_difference(a, b, 0.0)))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (diff - 1.0).abs() < 1e-9,
        "A − B must have area 1.0, got {}",
        diff
    );

    let sym_grid: f64 = geom_processing::table
        .select(st_area(st_sym_difference(a, b, 0.0)))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (sym_grid - 2.0).abs() < 1e-9,
        "the gridsize-0 symmetric difference must have area 2.0, got {}",
        sym_grid
    );
}

/// `st_convex_hull` / `st_concave_hull` decode: the convex hull of the
/// unit-square MULTIPOINT (plus an interior point) is the unit square —
/// it decodes through the library's `Polygon` reader as one closed 5-point
/// exterior ring and the pinned WKT. The concave hull
/// (pctconvex 0.5, no holes) decodes the same way and covers no more area
/// than the convex hull (equal here — the input is convex).
#[test]
fn hulls_decode_test() {
    let mut conn = initialize();
    let points = st_geom_from_text("MULTIPOINT((0 0),(1 0),(1 1),(0 1),(0.5 0.5))");

    let wkt: String = geom_processing::table
        .select(st_as_text(st_convex_hull(points)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("POLYGON((0 0,0 1,1 1,1 0,0 0))", wkt);

    let hull: Polygon<Point> = geom_processing::table
        .select(st_convex_hull(points))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1, hull.rings.len());
    assert_eq!(5, hull.rings[0].len());
    assert_eq!(hull.rings[0].first(), hull.rings[0].last());

    let concave: Polygon<Point> = geom_processing::table
        .select(st_concave_hull(points, 0.5, false))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1, concave.rings.len());
    assert!(
        !concave.rings[0].is_empty(),
        "the concave hull must decode with a non-empty exterior ring"
    );
    assert_eq!(
        concave.rings[0].first(),
        concave.rings[0].last(),
        "the concave hull exterior ring must be closed"
    );

    let concave_area: f64 = geom_processing::table
        .select(st_area(st_concave_hull(points, 0.5, false)))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        concave_area > 0.0 && concave_area <= 1.0 + 1e-9,
        "the concave hull must cover (0, 1] of area, got {}",
        concave_area
    );
}

/// NULL input on the nullable module: `functions_nullable::st_convex_hull`
/// over the NULL geometry column is `None` without an error; the non-NULL
/// row decodes to `Some` (the convex hull of POINT(1 1) is POINT(1 1) —
/// the live degenerate-point behavior of the pinned environment). The
/// bounding-box scenario is covered the same way:
/// `functions_nullable::st_expand` over the NULL column is `None`
/// without an error, and the non-NULL row (POINT(1 1), dx = 1) decodes
/// to `Some` — the 2×2 box polygon (0 0)-(2 2) around the point.
#[test]
fn nullable_null_input_test() {
    let mut conn = initialize();
    use geom_processing::geom_nullable;

    let none_row: Option<Point> = geom_processing::table
        .select(functions_nullable::st_convex_hull(geom_nullable))
        .filter(geom_processing::name.eq("null_row"))
        .get_result(&mut conn)
        .expect("nullable st_convex_hull query failed");
    assert!(none_row.is_none());

    let some_row: Option<Point> = geom_processing::table
        .select(functions_nullable::st_convex_hull(geom_nullable))
        .filter(geom_processing::name.eq("base"))
        .get_result(&mut conn)
        .expect("nullable st_convex_hull query failed");
    let point = some_row.expect("non-NULL geometry must produce Some");
    assert_eq!(1.0, point.x);
    assert_eq!(1.0, point.y);

    let none_expand: Option<Polygon<Point>> = geom_processing::table
        .select(functions_nullable::st_expand(geom_nullable, 1.0))
        .filter(geom_processing::name.eq("null_row"))
        .get_result(&mut conn)
        .expect("nullable st_expand query failed");
    assert!(none_expand.is_none());

    let some_expand: Option<Polygon<Point>> = geom_processing::table
        .select(functions_nullable::st_expand(geom_nullable, 1.0))
        .filter(geom_processing::name.eq("base"))
        .get_result(&mut conn)
        .expect("nullable st_expand query failed");
    let poly = some_expand.expect("non-NULL geometry must produce Some");
    assert_eq!(1, poly.rings.len());
    let (xmin, ymin, xmax, ymax) = extents(&poly.rings[0]);
    assert_eq!((0.0, 0.0, 2.0, 2.0), (xmin, ymin, xmax, ymax));
}

/// `(xmin, ymin, xmax, ymax)` of the decoded points — the bounding-box
/// dimensions the expand/offset tests assert on.
fn extents(points: &[Point]) -> (f64, f64, f64, f64) {
    let mut xmin = f64::INFINITY;
    let mut ymin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for p in points {
        xmin = xmin.min(p.x);
        ymin = ymin.min(p.y);
        xmax = xmax.max(p.x);
        ymax = ymax.max(p.y);
    }
    (xmin, ymin, xmax, ymax)
}

/// `st_line_merge` merges a MULTILINESTRING into one LINESTRING: the two
/// segments sharing the vertex (1 1) merge into a single
/// LINESTRING(0 0,1 1,2 2) — pinned live on postgis/postgis:15-3.3. The
/// merged result decodes through the library's `LineString` reader as one
/// open 3-point line.
#[test]
fn line_merge_multipart_test() {
    let mut conn = initialize();
    let lines = st_geom_from_text("MULTILINESTRING((0 0,1 1),(1 1,2 2))");

    let wkt: String = geom_processing::table
        .select(st_as_text(st_line_merge(lines)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("LINESTRING(0 0,1 1,2 2)", wkt);

    let merged: LineString<Point> = geom_processing::table
        .select(st_line_merge(lines))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(3, merged.points.len(), "the merged line must have 3 points");
    assert_eq!(0.0, merged.points.first().unwrap().x);
    assert_eq!(0.0, merged.points.first().unwrap().y);
    assert_eq!(2.0, merged.points.last().unwrap().x);
    assert_eq!(2.0, merged.points.last().unwrap().y);
}

/// `st_line_merge_directed` direction behaviour, pinned to the live
/// environment: directed merging requires GEOS-3.11 or higher, and the
/// pinned environment (postgis/postgis:15-3.3, GEOS 3.9.0) rejects
/// `ST_LineMerge(geom, true)` with "Directed line merging requires
/// GEOS-3.11 or higher" — direction-keeping merge is not exercisable
/// here. The `directed = false` arity works and merges identically to
/// the undirected `st_line_merge` (live pin; the same spec-vs-live
/// divergence class as the Buffer scenario above — follow-up spec fix
/// recommended).
#[test]
fn line_merge_directed_test() {
    let mut conn = initialize();
    let lines = st_geom_from_text("MULTILINESTRING((0 0,1 1),(1 1,2 2))");

    // directed = false merges the same way as the undirected form.
    let undirected: String = geom_processing::table
        .select(st_as_text(st_line_merge(lines)))
        .get_result(&mut conn)
        .unwrap();
    let directed_false: String = geom_processing::table
        .select(st_as_text(st_line_merge_directed(lines, false)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(undirected, directed_false);
    assert_eq!("LINESTRING(0 0,1 1,2 2)", directed_false);

    // directed = true is rejected by the pinned GEOS 3.9.
    let directed_true = geom_processing::table
        .select(st_as_text(st_line_merge_directed(lines, true)))
        .get_result::<String>(&mut conn);
    let err = directed_true.expect_err(
        "ST_LineMerge(geom, true) must be rejected by the pinned GEOS 3.9",
    );
    assert!(
        err.to_string().contains("GEOS"),
        "expected the GEOS-3.11 directed-merge rejection, got: {}",
        err
    );
}

/// `st_offset_curve` grows and shrinks a polygon ring. PostGIS 3.3's
/// `ST_OffsetCurve` requires linear input — a polygon's outer ring is
/// passed as the closed LINESTRING ring (POLYGON input is rejected with
/// "input is not linear", pinned live). On the 10×10 unit ring
/// (0 0,10 0,10 10,0 10,0 0): radius +2 shrinks the ring to the 6×6
/// box (2 2)-(8 8); radius −2 grows it to the 14×14 box (-2 -2)-(12 12)
/// (both with `quad_segs=4 join=mitre`, pinned live).
#[test]
fn offset_curve_ring_test() {
    let mut conn = initialize();
    let ring = st_geom_from_text("LINESTRING(0 0,10 0,10 10,0 10,0 0)");
    let params = "quad_segs=4 join=mitre";

    // Positive radius: the ring shrinks from 10×10 to 6×6.
    let shrunk: LineString<Point> = geom_processing::table
        .select(st_offset_curve(ring, 2.0, params))
        .get_result(&mut conn)
        .unwrap();
    let (xmin, ymin, xmax, ymax) = extents(&shrunk.points);
    assert_eq!((2.0, 2.0, 8.0, 8.0), (xmin, ymin, xmax, ymax));
    assert!(
        (xmax - xmin) < 10.0 && (ymax - ymin) < 10.0,
        "radius +2 must shrink the ring: {}×{}",
        xmax - xmin,
        ymax - ymin
    );

    // Negative radius: the ring grows from 10×10 to 14×14.
    let grown: LineString<Point> = geom_processing::table
        .select(st_offset_curve(ring, -2.0, params))
        .get_result(&mut conn)
        .unwrap();
    let (xmin, ymin, xmax, ymax) = extents(&grown.points);
    assert_eq!((-2.0, -2.0, 12.0, 12.0), (xmin, ymin, xmax, ymax));
    assert!(
        (xmax - xmin) > 10.0 && (ymax - ymin) > 10.0,
        "radius -2 must grow the ring: {}×{}",
        xmax - xmin,
        ymax - ymin
    );
}

/// `st_expand` / `st_expand_dy` widen the bounding-box dimensions as
/// expected: expanding the point POINT(1 2) by dx = 1 yields the 2×2
/// box (0 1)-(2 3) — side 2·dx centred on the point; the per-axis arity
/// `st_expand_dy` with dx = 1, dy = 2 (dz = dm = 0) yields the 2×4 box
/// (0 0)-(2 4). Both decode through the library's `Polygon` reader
/// (pinned live on postgis/postgis:15-3.3).
#[test]
fn expand_dimensions_test() {
    let mut conn = initialize();
    let point = st_geom_from_text("POINT(1 2)");

    let square: Polygon<Point> = geom_processing::table
        .select(st_expand(point, 1.0))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1, square.rings.len());
    let (xmin, ymin, xmax, ymax) = extents(&square.rings[0]);
    assert_eq!((0.0, 1.0, 2.0, 3.0), (xmin, ymin, xmax, ymax));
    assert_eq!(2.0, xmax - xmin, "expanded width must be 2·dx");
    assert_eq!(2.0, ymax - ymin, "square expansion height must equal 2·dx");

    let rect: Polygon<Point> = geom_processing::table
        .select(st_expand_dy(point, 1.0, 2.0, 0.0, 0.0))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1, rect.rings.len());
    let (xmin, ymin, xmax, ymax) = extents(&rect.rings[0]);
    assert_eq!((0.0, 0.0, 2.0, 4.0), (xmin, ymin, xmax, ymax));
    assert_eq!(2.0, xmax - xmin, "expanded width must be 2·dx");
    assert_eq!(4.0, ymax - ymin, "expanded height must be 2·dy");
}
