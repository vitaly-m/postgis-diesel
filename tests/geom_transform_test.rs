//! Integration tests for the transform and coordinate operations group —
//! task 5.2 of add-postgis-geometry-functions, scenarios
//! specs/postgis-sql-functions/spec.md:201-212: translate+rotate round
//! trip, the generic `st_set_srid` on `Geometry` and `Geography` columns,
//! `st_transform` 4326→3857 SRID/coordinates, and NULL input on the
//! nullable module. Fixture table modeled on `tests/geom_linear_ref_test.rs`.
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

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_transform (id) {
        id -> Int4,
        name -> Text,
        geom -> Geometry,
        geog -> Geography,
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
        let _ = diesel::sql_query("DROP TABLE geom_transform").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_transform
(
    id            SERIAL PRIMARY KEY,
    name          TEXT NOT NULL,
    geom          geometry(GEOMETRY, 4326),
    geog          geography(POINT, 4326),
    geom_nullable geometry(GEOMETRY, 4326)
)",
        )
        .execute(&mut conn);
        let _ = diesel::sql_query(
            "INSERT INTO geom_transform (name, geom, geog, geom_nullable) VALUES
             ('base', ST_GeomFromText('POINT(0 0)', 4326), ST_GeogFromText('POINT(37.6173 55.7558)'), ST_GeomFromText('POINT(0 0)', 4326)),
             ('null_row', NULL, NULL, NULL)",
        )
        .execute(&mut conn);
    });
    conn
}

/// Scenario "Translate and rotate" (spec.md:201-203):
/// `st_rotate(st_translate(st_point(1, 0), 0, 1), 90°)` is `POINT(-1 1)`.
/// NOTE: on the pinned test environment (postgis/postgis:15-3.3)
/// `ST_Rotate` takes the rotation amount in **radians** (`rotRadians`,
/// PostGIS manual), so the scenario's degree literal `90` is expressed as
/// `π/2` here; the live behavior of the raw `90` literal is pinned at the
/// bottom of the test as well. Coordinates are compared within floating
/// point tolerance, per the scenario.
#[test]
fn translate_rotate_round_trip_test() {
    let mut conn = initialize();
    let quarter_turn = std::f64::consts::FRAC_PI_2;

    // Translate (1, 0) by (0, 1) → (1, 1); rotate 90° CCW about the origin
    // → the scenario's POINT(-1 1).
    let translated = st_translate(st_point(1.0, 0.0), 0.0, 1.0);
    let rotated: Point = geom_transform::table
        .select(st_rotate(translated, quarter_turn))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (rotated.x + 1.0).abs() < 1e-9,
        "rotated x must be -1, got {}",
        rotated.x
    );
    assert!(
        (rotated.y - 1.0).abs() < 1e-9,
        "rotated y must be 1, got {}",
        rotated.y
    );

    // Round trip: undo the rotation (−90°) and then the translation
    // (0, −1) — back onto the original POINT(1 0).
    let back: Point = geom_transform::table
        .select(st_translate(
            st_rotate(st_rotate(translated, quarter_turn), -quarter_turn),
            0.0,
            -1.0,
        ))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (back.x - 1.0).abs() < 1e-9,
        "round-trip x must be 1, got {}",
        back.x
    );
    assert!(
        back.y.abs() < 1e-9,
        "round-trip y must be 0, got {}",
        back.y
    );

    // Live behavior of the scenario's raw `90` literal: `ST_Rotate` reads
    // it as radians (90 rad mod 2π ≈ 116.6°), not degrees — the same
    // spec-vs-live divergence class as `ST_LineLocatePoint` in §4.
    let raw_90: Point = geom_transform::table
        .select(st_rotate(st_point(1.0, 1.0), 90.0))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (raw_90.x + 1.342070279729728).abs() < 1e-9,
        "raw 90 (radians) x must be -1.34207…, got {}",
        raw_90.x
    );
    assert!(
        (raw_90.y - 0.445923047471388).abs() < 1e-9,
        "raw 90 (radians) y must be 0.44592…, got {}",
        raw_90.y
    );
}

/// Scenario "Generic SRID setter" (spec.md:205-207): the one `G: GeoType`
/// generic compiles on both column kinds — the `Geometry` column overload
/// returns `Geometry`, the `Geography` column overload returns `Geography`.
#[test]
fn set_srid_generic_geometry_and_geography_test() {
    let mut conn = initialize();
    use geom_transform::{geog, geom, name};

    // Geometry column: the SRID is replaced, the coordinates are untouched.
    let srid: i32 = geom_transform::table
        .select(st_srid(st_set_srid(geom, 3857)))
        .filter(name.eq("base"))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(3857, srid);

    let wkt: String = geom_transform::table
        .select(st_as_text(st_set_srid(geom, 3857)))
        .filter(name.eq("base"))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("POINT(0 0)", wkt);

    // Geography column: the same generic, Geography in / Geography out —
    // `st_as_text` resolves through the `GeoType` generic and prints the
    // geography's WGS84 point (ST_AsText accepts geography natively).
    let geog_wkt: String = geom_transform::table
        .select(st_as_text(st_set_srid(geog, 3857)))
        .filter(name.eq("base"))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("POINT(37.6173 55.7558)", geog_wkt);
}

/// Scenario "CRS transform" (spec.md:209-212):
/// `st_transform(st_set_srid(st_point(0, 0), 4326), 3857)` has SRID 3857
/// and coordinates near (0, 0). A non-trivial point pins that the
/// reprojection actually happened: (37.6173, 55.7558) in 4326 lands at
/// Web Mercator metres ≈ (4187538.681, 7509955.142) on the pinned
/// environment (postgis/postgis:15-3.3).
#[test]
fn transform_4326_to_3857_test() {
    let mut conn = initialize();

    let srid: i32 = geom_transform::table
        .select(st_srid(st_transform(
            st_set_srid(st_point(0.0, 0.0), 4326),
            3857,
        )))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(3857, srid);

    let origin: Point = geom_transform::table
        .select(st_transform(st_set_srid(st_point(0.0, 0.0), 4326), 3857))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        origin.x.abs() < 1e-6,
        "transformed origin x must be ~0, got {}",
        origin.x
    );
    assert!(
        origin.y.abs() < 1e-6,
        "transformed origin y must be ~0, got {}",
        origin.y
    );

    let moscow: Point = geom_transform::table
        .select(st_transform(
            st_set_srid(st_point(37.6173, 55.7558), 4326),
            3857,
        ))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (moscow.x - 4187538.6810178095).abs() < 0.01,
        "Moscow x in 3857 must be ~4187538.681, got {}",
        moscow.x
    );
    assert!(
        (moscow.y - 7509955.142338095).abs() < 0.01,
        "Moscow y in 3857 must be ~7509955.142, got {}",
        moscow.y
    );
}

/// NULL input on the nullable module: `functions_nullable::st_translate`
/// on a NULL geometry column is `None` without an error; the non-NULL row
/// of the same table decodes to `Some` (translated point (1, 1)).
#[test]
fn nullable_null_input_test() {
    let mut conn = initialize();
    use geom_transform::geom_nullable;

    // functions_nullable::st_translate over the NULL geometry column must
    // yield None.
    let none_row: Option<Point> = geom_transform::table
        .select(functions_nullable::st_translate(geom_nullable, 1.0, 1.0))
        .filter(geom_transform::name.eq("null_row"))
        .get_result(&mut conn)
        .expect("nullable st_translate query failed");
    assert!(none_row.is_none());

    // …and Some on the non-NULL row of the same column.
    let some_row: Option<Point> = geom_transform::table
        .select(functions_nullable::st_translate(geom_nullable, 1.0, 1.0))
        .filter(geom_transform::name.eq("base"))
        .get_result(&mut conn)
        .expect("nullable st_translate query failed");
    let point = some_row.expect("non-NULL geometry must produce Some");
    assert_eq!(1.0, point.x);
    assert_eq!(1.0, point.y);
}
