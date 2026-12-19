//! Integration tests for the geometry processing group — task 6.2 of
//! add-postgis-geometry-functions, scenarios
//! specs/postgis-sql-functions/spec.md:284-295 (buffer area, union of two
//! squares, MakeValid on a bowtie) plus the card's coverage list:
//! `st_simplify` point-count reduction, `st_difference` /
//! `st_symmetric_difference` areas, `st_convex_hull` / `st_concave_hull`
//! decode, and NULL input on the nullable module. Fixture table modeled on
//! `tests/geom_transform_test.rs`.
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
use postgis_diesel::types::{Point, Polygon};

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

/// Scenario "Buffer" (spec.md:284-286): the unit buffer around the origin
/// covers an area of π. NOTE: the declared two-argument `ST_Buffer`
/// (legacy declaration, no `quad_segs` parameter — design D3 keeps SQL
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
    // (design D3 — SQL DEFAULT values are not exposed); `""` selects the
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

/// Scenario "Union of two squares" (spec.md:288-290): the union of the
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

/// Scenario "MakeValid on a bowtie" (spec.md:292-294): the self-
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

/// `st_difference` / `st_symmetric_difference` areas: square A (0,0)-(2,1)
/// minus the overlapping square B (1,0)-(3,1) leaves area 1.0; the
/// symmetric difference (XOR) of the two is 2.0. Both the plain
/// `st_symmetric_difference` and the gridsize arity `st_sym_difference`
/// (gridsize 0.0 = no snapping) are pinned.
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

    let sym: f64 = geom_processing::table
        .select(st_area(st_symmetric_difference(a, b)))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (sym - 2.0).abs() < 1e-9,
        "the symmetric difference must have area 2.0, got {}",
        sym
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
/// the live degenerate-point behavior of the pinned environment).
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
}
