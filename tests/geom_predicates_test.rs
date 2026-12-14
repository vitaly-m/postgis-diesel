//! Integration tests for the distance-based predicate group — task 7.2 of
//! add-postgis-geometry-functions, scenarios
//! specs/postgis-sql-functions/spec.md:296-316 (normative predicates table,
//! DWithin, polygon orientation) plus the card's coverage list:
//! `st_3dd_within` and NULL input on the nullable module. Fixture table
//! modeled on `tests/geom_processing_test.rs`.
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

static INIT: Once = Once::new();

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_predicates (id) {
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
        let _ = diesel::sql_query("DROP TABLE geom_predicates").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_predicates
(
    id            SERIAL PRIMARY KEY,
    name          TEXT NOT NULL,
    geom          geometry(GEOMETRYZ, 4326),
    geom_nullable geometry(GEOMETRYZ, 4326)
)",
        )
        .execute(&mut conn);
        // The base row carries an explicit Z so the 3D predicate group has a
        // column fixture to exercise (the GEOMETRYZ modifier accepts Z).
        let _ = diesel::sql_query(
            "INSERT INTO geom_predicates (name, geom, geom_nullable) VALUES
             ('base', ST_GeomFromText('POINT(0 0 0)', 4326), ST_GeomFromText('POINT(0 0 0)', 4326)),
             ('null_row', NULL, NULL)",
        )
        .execute(&mut conn);
    });
    conn
}

/// Scenario "DWithin" (spec.md:309-312): `st_d_within` (wave-1 declaration,
/// real SQL name since wave 1) is `true` for the pair within the distance
/// and `false` for the pair outside it.
#[test]
fn d_within_true_false_test() {
    let mut conn = initialize();

    let near: bool = geom_predicates::table
        .select(st_d_within(st_point(0.0, 0.0), st_point(1.0, 0.0), 1.5))
        .get_result(&mut conn)
        .unwrap();
    assert!(near, "points 1.0 apart must be within 1.5, got false");

    let far: bool = geom_predicates::table
        .select(st_d_within(st_point(0.0, 0.0), st_point(3.0, 0.0), 1.5))
        .get_result(&mut conn)
        .unwrap();
    assert!(!far, "points 3.0 apart must not be within 1.5, got true");
}

/// `st_3dd_within` (new group): true for a pair within the 3D distance, and
/// the 3D semantics guard — for the vertical pair (0 0 0)/(0 0 3) the 3D
/// distance is 3.0 (> 2.0, so `st_3dd_within` is false) while the 2D
/// distance is 0.0 (so wave-1 `st_d_within` is true): the predicate really
/// measures the 3D distance, not the 2D one.
#[test]
fn d_within_3dd_within_test() {
    let mut conn = initialize();
    let origin = st_geom_from_text("POINT(0 0 0)");

    let within: bool = geom_predicates::table
        .select(st_3dd_within(
            origin,
            st_geom_from_text("POINT(1 0 0)"),
            1.5,
        ))
        .get_result(&mut conn)
        .unwrap();
    assert!(within, "3D distance 1.0 must be within 1.5, got false");

    let vertical = st_geom_from_text("POINT(0 0 3)");
    let vertical_3d: bool = geom_predicates::table
        .select(st_3dd_within(origin, vertical, 2.0))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        !vertical_3d,
        "3D distance 3.0 must not be within 2.0, got true"
    );

    let vertical_2d: bool = geom_predicates::table
        .select(st_d_within(origin, vertical, 2.0))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        vertical_2d,
        "the same pair is within 2.0 in 2D (distance 0.0), got false"
    );
}

/// Scenario "Polygon orientation" (spec.md:314-316): for a clockwise ring
/// `st_is_polygon_cw` is true and `st_is_polygon_ccw` is false; the
/// counter-clockwise ring inverts both. Ring orientations verified by the
/// shoelace sign: (0 0, 0 2, 2 2, 2 0) is negative (CW), its mirror
/// (0 0, 2 0, 2 2, 0 2) positive (CCW).
#[test]
fn polygon_orientation_test() {
    let mut conn = initialize();
    let cw = st_geom_from_text("POLYGON((0 0, 0 2, 2 2, 2 0, 0 0))");
    let ccw = st_geom_from_text("POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))");

    let (cw_cw, cw_ccw): (bool, bool) = geom_predicates::table
        .select((st_is_polygon_cw(cw), st_is_polygon_ccw(cw)))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        cw_cw,
        "the clockwise ring must report st_is_polygon_cw = true"
    );
    assert!(
        !cw_ccw,
        "the clockwise ring must report st_is_polygon_ccw = false"
    );

    let (ccw_cw, ccw_ccw): (bool, bool) = geom_predicates::table
        .select((st_is_polygon_cw(ccw), st_is_polygon_ccw(ccw)))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        !ccw_cw,
        "the counter-clockwise ring must report st_is_polygon_cw = false"
    );
    assert!(
        ccw_ccw,
        "the counter-clockwise ring must report st_is_polygon_ccw = true"
    );
}

/// NULL input on the nullable module: `functions_nullable::st_3dd_within`
/// over the NULL geometry column is `None` without an error; the non-NULL
/// row (POINT(0 0 0) against itself, 3D distance 0.0) decodes to `Some(true)`.
#[test]
fn nullable_null_input_test() {
    let mut conn = initialize();
    use geom_predicates::geom_nullable;

    // SRID 4326 to match the fixture column — the 3D distance predicate
    // rejects mixed-SRID inputs.
    let other = functions_nullable::st_geom_from_text_srid("POINT(0 0 0)", 4326);

    let none_row: Option<bool> = geom_predicates::table
        .select(functions_nullable::st_3dd_within(geom_nullable, other, 2.0))
        .filter(geom_predicates::name.eq("null_row"))
        .get_result(&mut conn)
        .expect("nullable st_3dd_within query failed");
    assert!(none_row.is_none());

    let some_row: Option<bool> = geom_predicates::table
        .select(functions_nullable::st_3dd_within(geom_nullable, other, 2.0))
        .filter(geom_predicates::name.eq("base"))
        .get_result(&mut conn)
        .expect("nullable st_3dd_within query failed");
    assert_eq!(
        Some(true),
        some_row,
        "the non-NULL row (3D distance 0.0) must decode to Some(true)"
    );
}
