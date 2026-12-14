//! Integration tests for the geometry constructor (parsing) group —
//! tasks 2.2 of add-postgis-geometry-functions, scenarios
//! specs/postgis-sql-functions/spec.md:74-85: text round trip,
//! WKB+SRID, `st_geog_from_text` -> `Geography`, and NULL input on the
//! nullable module. Fixture table modeled on
//! `tests/geom_accessors_functions_test.rs`.
#![cfg(feature = "postgres")]
#[macro_use]
extern crate diesel;

use std::env;
use std::sync::Once;

use diesel::dsl::sql;
use diesel::pg::PgConnection;
use diesel::sql_types::Bytea;
use diesel::Connection;
use diesel::{QueryDsl, RunQueryDsl};
use dotenvy::dotenv;

use postgis_diesel::functions::*;
use postgis_diesel::functions_nullable;
use postgis_diesel::types::Point;

static INIT: Once = Once::new();

#[derive(Insertable)]
#[diesel(table_name = geom_constructors_parse)]
struct NewConstructorSample {
    name: String,
    wkt: String,
    wkt_nullable: Option<String>,
    point: Point,
}

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_constructors_parse (id) {
        id -> Int4,
        name -> Text,
        wkt -> Text,
        wkt_nullable -> Nullable<Text>,
        point -> Geometry,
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
        let _ = diesel::sql_query("DROP TABLE geom_constructors_parse").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_constructors_parse
(
    id            SERIAL PRIMARY KEY,
    name          TEXT NOT NULL,
    wkt           TEXT NOT NULL,
    wkt_nullable  TEXT,
    point         geometry(POINT, 4326) NOT NULL
)",
        )
        .execute(&mut conn);
        let sample = NewConstructorSample {
            name: "base".to_string(),
            wkt: "POINT(1 2)".to_string(),
            wkt_nullable: None,
            point: Point {
                x: 1.0,
                y: 2.0,
                srid: Some(4326),
            },
        };
        diesel::insert_into(geom_constructors_parse::table)
            .values(&sample)
            .execute(&mut conn)
            .unwrap();
    });
    conn
}

/// Scenario "Text round trip" (spec.md:74-76):
/// `st_as_text(st_geom_from_text("POINT(1 2)"))` is `POINT(1 2)`.
#[test]
fn text_round_trip_test() {
    let mut conn = initialize();
    let wkt: String = geom_constructors_parse::table
        .select(st_as_text(st_geom_from_text(geom_constructors_parse::wkt)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("POINT(1 2)", wkt);

    // The parsed geometry decodes through the library's Geometry reader.
    let point: Point = geom_constructors_parse::table
        .select(st_geom_from_text(geom_constructors_parse::wkt))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1.0, point.x);
    assert_eq!(2.0, point.y);
}

/// Scenario "WKB with SRID" (spec.md:78-80):
/// `st_point_from_wkb_srid(decode('0101...40', 'hex'), 4326)` is a point
/// with SRID 4326. (The scenario's `decode(..., 'base64')` label is a
/// catalog typo: the literal is the 42-digit hex of the 21-byte WKB of
/// POINT(1 2), which only decodes with the `hex` format.)
#[test]
fn wkb_with_srid_test() {
    let mut conn = initialize();
    let wkb = sql::<Bytea>("decode('0101000000000000000000F03F0000000000000040', 'hex')");
    let srid: i32 = geom_constructors_parse::table
        .select(st_srid(st_point_from_wkb_srid(wkb.clone(), 4326)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(4326, srid);

    let point: Point = geom_constructors_parse::table
        .select(st_point_from_wkb_srid(wkb, 4326))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1.0, point.x);
    assert_eq!(2.0, point.y);
    assert_eq!(Some(4326), point.srid);
}

/// `st_geog_from_text` parses into the `Geography` SQL type (the geography
/// flavour of the library readers decodes it back to `Point`).
#[test]
fn geog_from_text_test() {
    let mut conn = initialize();
    let point: Point = geom_constructors_parse::table
        .select(st_geog_from_text(geom_constructors_parse::wkt))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1.0, point.x);
    assert_eq!(2.0, point.y);

    let wkt: String = geom_constructors_parse::table
        .select(st_as_text(st_geog_from_text(geom_constructors_parse::wkt)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("POINT(1 2)", wkt);
}

/// Scenario "NULL input on the nullable module" (spec.md:82-84):
/// `functions_nullable::st_geom_from_text` on a NULL text column is `None`
/// without an error.
#[test]
fn nullable_null_text_test() {
    let mut conn = initialize();
    let point: Option<Point> = geom_constructors_parse::table
        .select(functions_nullable::st_geom_from_text(
            geom_constructors_parse::wkt_nullable,
        ))
        .get_result(&mut conn)
        .unwrap();
    assert!(point.is_none());
}
