//! Integration tests for the linear referencing group — task 4.2 of
//! add-postgis-geometry-functions, scenarios
//! specs/postgis-sql-functions/spec.md:151-158: interpolated point on a
//! known line, `st_line_locate_point` measure, `st_add_measure` round trip,
//! `st_project` distance/azimuth sanity, and NULL input on the nullable
//! module. Fixture table modeled on `tests/geom_constructors_direct_test.rs`.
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
use postgis_diesel::types::Point;

static INIT: Once = Once::new();

/// WKT fixtures shared by the tests (spec scenarios and the fixture row).
const LINE2: &str = "LINESTRING(0 0, 2 0)";
const LINE10: &str = "LINESTRING(0 0, 10 0)";
const PT4: &str = "POINT(4 0)";

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_linear_ref (id) {
        id -> Int4,
        name -> Text,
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
        let _ = diesel::sql_query("DROP TABLE geom_linear_ref").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_linear_ref
(
    id            SERIAL PRIMARY KEY,
    name          TEXT NOT NULL,
    geom_nullable geometry(GEOMETRY, 4326)
)",
        )
        .execute(&mut conn);
        let _ = diesel::sql_query(
            "INSERT INTO geom_linear_ref (name, geom_nullable) VALUES
             ('base', ST_GeomFromText('LINESTRING(0 0, 10 0)', 4326)),
             ('null_row', NULL)",
        )
        .execute(&mut conn);
    });
    conn
}

/// Scenario "Interpolated point" (spec.md:151-154):
/// `st_line_interpolate_point(LINESTRING(0 0, 2 0), 0.5)` decodes as the
/// `Point` `(1, 0)`.
#[test]
fn interpolated_point_on_known_line_test() {
    let mut conn = initialize();

    let point: Point = geom_linear_ref::table
        .select(st_line_interpolate_point(st_geom_from_text(LINE2), 0.5))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1.0, point.x);
    assert_eq!(0.0, point.y);

    let wkt: String = geom_linear_ref::table
        .select(st_as_text(st_line_interpolate_point(
            st_geom_from_text(LINE2),
            0.5,
        )))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("POINT(1 0)", wkt);
}

/// Scenario "Locate along" (spec.md:156-158): the point `POINT(4 0)` sits at
/// position 4 along `LINESTRING(0 0, 10 0)`. NOTE: on the pinned test
/// environment (postgis/postgis:15-3.3, per design.md inventory basis)
/// `ST_LineLocatePoint` returns the *fraction* of the line length, so the
/// measure is `0.4`; the spec scenario's `4.0` reflects the PostGIS 3.5+
/// distance semantics. The test asserts the live behavior and pins the
/// scenario's intent through the round trip: interpolating the line back at
/// the returned fraction lands on `POINT(4 0)`.
#[test]
fn line_locate_point_measure_test() {
    let mut conn = initialize();

    let measure: f64 = geom_linear_ref::table
        .select(st_line_locate_point(
            st_geom_from_text(LINE10),
            st_geom_from_text(PT4),
        ))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(0.4, measure);

    // Round trip: the located fraction, interpolated back on the line, is
    // the scenario's position 4 units from the line start.
    let position: Point = geom_linear_ref::table
        .select(st_line_interpolate_point(
            st_geom_from_text(LINE10),
            st_line_locate_point(st_geom_from_text(LINE10), st_geom_from_text(PT4)),
        ))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(4.0, position.x);
    assert_eq!(0.0, position.y);
}

/// `st_add_measure` round trip: `ST_AddMeasure(LINESTRING(0 0, 10 0), 1, 3)`
/// inserts start/end measures, so the point interpolated at fraction 0.5
/// carries the midpoint M (2.0) at geometry (5, 0); the line start keeps its
/// explicit measure (1.0). The interpolated points are read through the
/// ST_X/ST_M accessors — they are measured (M) points, which the plain
/// `Point` reader rejects by design.
#[test]
fn add_measure_round_trip_test() {
    let mut conn = initialize();

    let measured = st_add_measure(st_geom_from_text(LINE10), 1.0, 3.0);

    let midpoint_x: f64 = geom_linear_ref::table
        .select(st_x(st_line_interpolate_point(measured, 0.5)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(5.0, midpoint_x);

    let midpoint_m: f64 = geom_linear_ref::table
        .select(st_m(st_line_interpolate_point(measured, 0.5)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(2.0, midpoint_m);

    let start_m: f64 = geom_linear_ref::table
        .select(st_m(st_line_interpolate_point(measured, 0.0)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1.0, start_m);
}

/// `st_project` distance/azimuth sanity: projecting 1 metre from
/// `POINT(0 0)` moves the point by ~1 m of latitude for azimuth 0 (north,
/// longitude stays 0) and by ~1 m of longitude for azimuth 90 (east);
/// a zero-distance projection is the identity.
#[test]
fn project_distance_azimuth_sanity_test() {
    let mut conn = initialize();

    let origin = st_geog_from_text("POINT(0 0)");

    // Distance sanity: the projected geography stays ~1 m from the origin
    // (ST_Distance on geography returns metres).
    let d_north: f64 = geom_linear_ref::table
        .select(st_distance(origin, st_project(origin, 1.0, 0.0)))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (d_north - 1.0).abs() < 0.01,
        "projected distance must be ~1 m, got {}",
        d_north
    );

    // Azimuth sanity: north keeps the longitude and adds ~1 m of latitude
    // (~9e-6 degrees); east keeps the latitude and adds ~1 m of longitude.
    let north: Point = geom_linear_ref::table
        .select(st_project(origin, 1.0, 0.0))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        north.x.abs() < 1e-6,
        "north projection must keep longitude ~0"
    );
    assert!(
        (5e-6..1.5e-5).contains(&north.y),
        "north projection must advance latitude by ~1 m, got y={}",
        north.y
    );

    let east: Point = geom_linear_ref::table
        .select(st_project(origin, 1.0, std::f64::consts::FRAC_PI_2))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        east.y.abs() < 1e-6,
        "east projection must keep latitude ~0, got y={}",
        east.y
    );
    assert!(
        (5e-6..1.5e-5).contains(&east.x),
        "east projection must advance longitude by ~1 m, got x={}",
        east.x
    );

    // Zero-distance projection is the identity regardless of azimuth.
    let same: Point = geom_linear_ref::table
        .select(st_project(origin, 0.0, std::f64::consts::FRAC_PI_2))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(0.0, same.x);
    assert_eq!(0.0, same.y);
}

/// NULL input on the nullable module: `functions_nullable::st_line_interpolate_point`
/// on a NULL geometry column is `None` without an error; the non-NULL row of
/// the same table decodes to `Some` (midpoint (5, 0) of the stored line).
#[test]
fn nullable_null_input_test() {
    let mut conn = initialize();
    use geom_linear_ref::geom_nullable;

    // functions_nullable::st_line_interpolate_point over the NULL geometry
    // column must yield None.
    let none_row: Option<Point> = geom_linear_ref::table
        .select(functions_nullable::st_line_interpolate_point(
            geom_nullable,
            0.5,
        ))
        .filter(geom_linear_ref::name.eq("null_row"))
        .get_result(&mut conn)
        .expect("nullable st_line_interpolate_point query failed");
    assert!(none_row.is_none());

    // …and Some on the non-NULL row of the same column.
    let some_row: Option<Point> = geom_linear_ref::table
        .select(functions_nullable::st_line_interpolate_point(
            geom_nullable,
            0.5,
        ))
        .filter(geom_linear_ref::name.eq("base"))
        .get_result(&mut conn)
        .expect("nullable st_line_interpolate_point query failed");
    let point = some_row.expect("non-NULL geometry must produce Some");
    assert_eq!(5.0, point.x);
    assert_eq!(0.0, point.y);
}
