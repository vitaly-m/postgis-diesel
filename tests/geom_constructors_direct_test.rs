//! Integration tests for the geometry constructor (direct and grid) group —
//! tasks 3.2 of add-postgis-geometry-functions, scenarios
//! specs/postgis-sql-functions/spec.md:117-128: point from coordinates
//! round trip, `st_make_envelope` -> POLYGON with SRID, `st_hexagon` grid
//! cell decoded as POLYGON, `st_point_z`/`st_point_zm` coordinate checks,
//! and NULL input on the nullable module. Fixture table modeled on
//! `tests/geom_constructors_parse_test.rs`.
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

#[derive(Insertable)]
#[diesel(table_name = geom_constructors_direct)]
struct NewConstructorSample {
    name: String,
    point_nullable: Option<Point>,
}

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_constructors_direct (id) {
        id -> Int4,
        name -> Text,
        point_nullable -> Nullable<Geometry>,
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
        let _ = diesel::sql_query("DROP TABLE geom_constructors_direct").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_constructors_direct
(
    id             SERIAL PRIMARY KEY,
    name           TEXT NOT NULL,
    point_nullable geometry(POINT, 4326)
)",
        )
        .execute(&mut conn);
        let sample = NewConstructorSample {
            name: "base".to_string(),
            point_nullable: Some(Point {
                x: 1.0,
                y: 2.0,
                srid: Some(4326),
            }),
        };
        diesel::insert_into(geom_constructors_direct::table)
            .values(&sample)
            .execute(&mut conn)
            .unwrap();
        let null_sample = NewConstructorSample {
            name: "null_row".to_string(),
            point_nullable: None,
        };
        diesel::insert_into(geom_constructors_direct::table)
            .values(&null_sample)
            .execute(&mut conn)
            .unwrap();
    });
    conn
}

/// Scenario "Point from coordinates" (spec.md:117-119):
/// `st_as_text(st_point(1.0, 2.0))` is `POINT(1 2)`. The `_srid` arity of
/// the same SQL name carries the explicit SRID.
#[test]
fn point_from_coordinates_round_trip_test() {
    let mut conn = initialize();

    let wkt: String = geom_constructors_direct::table
        .select(st_as_text(st_point(1.0, 2.0)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("POINT(1 2)", wkt);

    let point: Point = geom_constructors_direct::table
        .select(st_point(1.0, 2.0))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1.0, point.x);
    assert_eq!(2.0, point.y);

    let srid: i32 = geom_constructors_direct::table
        .select(st_srid(st_point_srid(1.0, 2.0, 4326)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(4326, srid);
}

/// Scenario "Envelope constructors" (spec.md:121-123):
/// `st_make_envelope(0, 0, 1, 1, 4326)` decoded is a POLYGON with SRID 4326.
#[test]
fn make_envelope_polygon_with_srid_test() {
    let mut conn = initialize();

    let srid: i32 = geom_constructors_direct::table
        .select(st_srid(st_make_envelope(0.0, 0.0, 1.0, 1.0, 4326)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(4326, srid);

    let wkt: String = geom_constructors_direct::table
        .select(st_as_text(st_make_envelope(0.0, 0.0, 1.0, 1.0, 4326)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("POLYGON((0 0,0 1,1 1,1 0,0 0))", wkt);

    // The envelope decodes through the library's Polygon reader: one closed
    // exterior ring of 5 points (4 corners + closure).
    let polygon: Polygon<Point> = geom_constructors_direct::table
        .select(st_make_envelope(0.0, 0.0, 1.0, 1.0, 4326))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1, polygon.rings.len());
    assert_eq!(5, polygon.rings[0].len());
    assert_eq!(polygon.rings[0].first(), polygon.rings[0].last());
}

/// Scenario "Grid cell" (spec.md:125-128): `st_hexagon(1.0, 0, 0)` decodes
/// as a POLYGON (6 sides + closure). The fixed-arity declaration (design D3:
/// SQL DEFAULT values are not exposed) takes the grid origin explicitly —
/// `st_point(0.0, 0.0)` reproduces the PostGIS default origin.
#[test]
fn hexagon_grid_cell_test() {
    let mut conn = initialize();

    let wkt: String = geom_constructors_direct::table
        .select(st_as_text(st_hexagon(1.0, 0, 0, st_point(0.0, 0.0))))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        wkt.starts_with("POLYGON"),
        "hexagon cell must be a POLYGON, got: {}",
        wkt
    );

    let npoints: i32 = geom_constructors_direct::table
        .select(st_npoints(st_hexagon(1.0, 0, 0, st_point(0.0, 0.0))))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(7, npoints);

    let polygon: Polygon<Point> = geom_constructors_direct::table
        .select(st_hexagon(1.0, 0, 0, st_point(0.0, 0.0)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1, polygon.rings.len());
    // 6 ring points + closure vertex.
    assert_eq!(7, polygon.rings[0].len());
    assert_eq!(polygon.rings[0].first(), polygon.rings[0].last());
}

/// `st_point_z`/`st_point_zm` coordinate checks: the constructed coordinates
/// come back through the ST_X/ST_Y/ST_Z/ST_M accessors with the explicit SRID.
#[test]
fn point_z_zm_coordinate_checks_test() {
    let mut conn = initialize();

    let point_z = st_point_z(1.0, 2.0, 3.0, 4326);
    let x: f64 = geom_constructors_direct::table
        .select(st_x(point_z))
        .get_result(&mut conn)
        .unwrap();
    let y: f64 = geom_constructors_direct::table
        .select(st_y(point_z))
        .get_result(&mut conn)
        .unwrap();
    let z: f64 = geom_constructors_direct::table
        .select(st_z(point_z))
        .get_result(&mut conn)
        .unwrap();
    let srid: i32 = geom_constructors_direct::table
        .select(st_srid(point_z))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1.0, x);
    assert_eq!(2.0, y);
    assert_eq!(3.0, z);
    assert_eq!(4326, srid);

    let point_zm = st_point_zm(1.0, 2.0, 3.0, 4.0, 4326);
    let x: f64 = geom_constructors_direct::table
        .select(st_x(point_zm))
        .get_result(&mut conn)
        .unwrap();
    let y: f64 = geom_constructors_direct::table
        .select(st_y(point_zm))
        .get_result(&mut conn)
        .unwrap();
    let z: f64 = geom_constructors_direct::table
        .select(st_z(point_zm))
        .get_result(&mut conn)
        .unwrap();
    let m: f64 = geom_constructors_direct::table
        .select(st_m(point_zm))
        .get_result(&mut conn)
        .unwrap();
    let srid: i32 = geom_constructors_direct::table
        .select(st_srid(point_zm))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(1.0, x);
    assert_eq!(2.0, y);
    assert_eq!(3.0, z);
    assert_eq!(4.0, m);
    assert_eq!(4326, srid);
}

/// NULL input on the nullable module: `functions_nullable::st_point_on_surface`
/// on a NULL geometry column is `None` without an error; the non-NULL column
/// of the same table decodes to `Some`.
#[test]
fn nullable_null_input_test() {
    let mut conn = initialize();
    use geom_constructors_direct::point_nullable;

    // functions_nullable::st_point_on_surface over the NULL geometry column
    // must yield None.
    let none_row: Option<Point> = geom_constructors_direct::table
        .select(functions_nullable::st_point_on_surface(point_nullable))
        .filter(geom_constructors_direct::name.eq("null_row"))
        .get_result(&mut conn)
        .expect("nullable st_point_on_surface query failed");
    assert!(none_row.is_none());

    // …and Some on the non-NULL row of the same column.
    let some_row: Option<Point> = geom_constructors_direct::table
        .select(functions_nullable::st_point_on_surface(point_nullable))
        .filter(geom_constructors_direct::name.eq("base"))
        .get_result(&mut conn)
        .expect("nullable st_point_on_surface query failed");
    let point = some_row.expect("non-NULL geometry must produce Some");
    assert_eq!(1.0, point.x);
    assert_eq!(2.0, point.y);
}
