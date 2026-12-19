#![cfg(feature = "postgres")]
#[macro_use]
extern crate diesel;

use std::env;
use std::sync::Once;

use diesel::pg::PgConnection;
use diesel::Connection;
use diesel::{QueryDsl, RunQueryDsl};
use dotenvy::dotenv;

use postgis_diesel::functions::*;
use postgis_diesel::functions_nullable;
use postgis_diesel::types::Point;

use crate::diesel::ExpressionMethods;
static INIT: Once = Once::new();

#[derive(Insertable)]
#[diesel(table_name = geom_accessor_functions)]
struct NewGeometrySample {
    name: String,
    point: Point,
}

#[derive(Queryable)]
#[diesel(table_name = geom_accessor_functions)]
#[allow(dead_code)]
struct GeometrySample {
    id: i32,
    name: String,
    point: Point,
    geom_nullable: Option<Point>,
}

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_accessor_functions (id) {
        id -> Int4,
        name -> Text,
        point -> Geometry,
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
        let _ = diesel::sql_query("DROP TABLE geom_accessor_functions").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_accessor_functions
(
    id                SERIAL PRIMARY KEY,
    name              TEXT NOT NULL,
    point             geometry(POINT, 4326) NOT NULL,
    geom_nullable     geometry(GEOMETRY, 4326)
)",
        )
        .execute(&mut conn);
        let north_sample = NewGeometrySample {
            name: "northern".to_string(),
            point: Point {
                x: 1.0,
                y: 0.0,
                srid: Some(4326),
            },
        };
        let east_sample = NewGeometrySample {
            name: "eastern".to_string(),
            point: Point {
                x: 0.0,
                y: 1.0,
                srid: Some(4326),
            },
        };
        let samples = vec![north_sample, east_sample];
        diesel::insert_into(geom_accessor_functions::table)
            .values(&samples)
            .execute(&mut conn)
            .unwrap();
        // Nullable-geometry fixture: `northern` carries a non-NULL
        // geometry, `null_geom` exercises the SQL NULL path.
        let _ = diesel::sql_query(
            "UPDATE geom_accessor_functions
             SET geom_nullable = ST_GeomFromText('POINT(1 0)', 4326)
             WHERE name = 'northern'",
        )
        .execute(&mut conn);
        let _ = diesel::sql_query(
            "INSERT INTO geom_accessor_functions (name, point)
             VALUES ('null_geom', ST_GeomFromText('POINT(0 0)', 4326))",
        )
        .execute(&mut conn);
    });
    conn
}

#[test]
fn point_x_test() {
    let mut conn = initialize();
    let found_samples: Vec<GeometrySample> = geom_accessor_functions::table
        .filter(st_x(geom_accessor_functions::point).lt(0.0))
        .get_results(&mut conn)
        .unwrap();
    assert_eq!(0, found_samples.len());
    let found_samples: Vec<GeometrySample> = geom_accessor_functions::table
        .filter(st_x(geom_accessor_functions::point).gt(0.0))
        .get_results(&mut conn)
        .unwrap();
    assert_eq!(1, found_samples.len());
    for gs in found_samples {
        assert_eq!("northern".to_string(), gs.name);
    }
}

#[test]
fn point_y_test() {
    let mut conn = initialize();
    let found_samples: Vec<GeometrySample> = geom_accessor_functions::table
        .filter(st_y(geom_accessor_functions::point).lt(0.0))
        .get_results(&mut conn)
        .unwrap();
    assert_eq!(0, found_samples.len());
    let found_samples: Vec<GeometrySample> = geom_accessor_functions::table
        .filter(st_y(geom_accessor_functions::point).gt(0.0))
        .get_results(&mut conn)
        .unwrap();
    assert_eq!(1, found_samples.len());
    for gs in found_samples {
        assert_eq!("eastern".to_string(), gs.name);
    }
}

/// `ST_MemSize` returns the number of bytes used by a geometry: the
/// result is positive and grows with geometry complexity (pinned live on
/// postgis/postgis:15-3.3: POINT(1 2) = 32 bytes, the 5-point
/// LINESTRING = 112 bytes).
#[test]
fn mem_size_grows_with_complexity_test() {
    let mut conn = initialize();
    let point = st_mem_size(st_geom_from_text("POINT(1 2)"));
    let line = st_mem_size(st_geom_from_text("LINESTRING(0 0, 1 1, 2 0, 3 1, 4 0)"));

    let (point_bytes, line_bytes): (i32, i32) = geom_accessor_functions::table
        .select((point, line))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        point_bytes > 0,
        "ST_MemSize must be positive, got {}",
        point_bytes
    );
    assert_eq!(32, point_bytes, "POINT(1 2) footprint pinned live");
    assert!(
        line_bytes > point_bytes,
        "the 5-point linestring must use more memory than the point: {} !> {}",
        line_bytes,
        point_bytes
    );
    assert_eq!(
        112, line_bytes,
        "5-point linestring footprint pinned live"
    );
}

/// `ST_Summary` returns the ASCII summary of a geometry/geography —
/// type, flags, SRID marker and vertex count. The hand-written generic
/// covers both overloads: the geometry summary of POINT(1 2) with
/// SRID 4326 is `Point[S]`, the geography summary of POINT(1 2) is
/// `Point[GS]` (pinned live on postgis/postgis:15-3.3).
#[test]
fn summary_geometry_and_geography_test() {
    let mut conn = initialize();

    let geom_summary: String = geom_accessor_functions::table
        .select(st_summary(st_geom_from_text_srid("POINT(1 2)", 4326)))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("Point[S]", geom_summary);

    let geog_summary: String = geom_accessor_functions::table
        .select(st_summary(st_geog_from_text("POINT(1 2)")))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!("Point[GS]", geog_summary);
}

/// NULL input on the nullable module: `functions_nullable::st_mem_size`
/// and `functions_nullable::st_summary` over the NULL geometry column
/// are `None` without an error; the non-NULL row (POINT(1 0), SRID 4326)
/// decodes to `Some` — a positive byte count and the summary `Point[S]`.
#[test]
fn nullable_mem_size_and_summary_test() {
    let mut conn = initialize();
    use geom_accessor_functions::geom_nullable;

    let none_mem: Option<i32> = geom_accessor_functions::table
        .select(functions_nullable::st_mem_size(geom_nullable))
        .filter(geom_accessor_functions::name.eq("null_geom"))
        .get_result(&mut conn)
        .expect("nullable st_mem_size query failed");
    assert!(none_mem.is_none());

    let some_mem: Option<i32> = geom_accessor_functions::table
        .select(functions_nullable::st_mem_size(geom_nullable))
        .filter(geom_accessor_functions::name.eq("northern"))
        .get_result(&mut conn)
        .expect("nullable st_mem_size query failed");
    let bytes = some_mem.expect("non-NULL geometry must produce Some");
    assert!(bytes > 0, "ST_MemSize must be positive, got {}", bytes);

    let none_summary: Option<String> = geom_accessor_functions::table
        .select(functions_nullable::st_summary(geom_nullable))
        .filter(geom_accessor_functions::name.eq("null_geom"))
        .get_result(&mut conn)
        .expect("nullable st_summary query failed");
    assert!(none_summary.is_none());

    let some_summary: Option<String> = geom_accessor_functions::table
        .select(functions_nullable::st_summary(geom_nullable))
        .filter(geom_accessor_functions::name.eq("northern"))
        .get_result(&mut conn)
        .expect("nullable st_summary query failed");
    let summary = some_summary.expect("non-NULL geometry must produce Some");
    assert_eq!("Point[S]", summary);
}
