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
use postgis_diesel::types::{GeometryContainer, Point};

static INIT: Once = Once::new();

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_subdivide (id) {
        id -> Int4,
        name -> Text,
        geom -> Geometry,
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
        let _ = diesel::sql_query("DROP TABLE geom_subdivide").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_subdivide
(
    id    SERIAL PRIMARY KEY,
    name  TEXT NOT NULL,
    geom  geometry(GEOMETRY, 4326) NOT NULL
)",
        )
        .execute(&mut conn);
        // A 12-vertex zigzag LINESTRING: with `max_vertices = 5` PostgreSQL
        // must split it into more than one sub-geometry. (PostGIS 3.3
        // rejects `max_vertices < 5` for lineal geometries — `lwgeom_subdivide_prec:
        // cannot subdivide to fewer than 5 vertices per output` — so 5 is
        // the smallest value that subdivides a line at all.)
        let _ = diesel::sql_query(
            "INSERT INTO geom_subdivide (name, geom)
             VALUES ('zigzag', ST_GeomFromText('LINESTRING(0 0, 1 1, 2 0, 3 1, 4 0, 5 1, 6 0, 7 0, 8 1, 9 0, 10 1, 11 0)', 4326))",
        )
        .execute(&mut conn);
    });
    conn
}

/// `ST_Subdivide` is set-returning in PostgreSQL: selected over rows, the
/// SELECT list expands it into one output row per sub-geometry. The Rust
/// declaration stays the scalar fixed-arity 3-arg form `(geom, max_vertices,
/// grid_size)` — Diesel cannot express set-returning functions — and every
/// expanded row still decodes as the `Geometry` SQL type (`GeometryContainer`
/// load class). Characterization pinned live on postgis/postgis:15-3.3: the
/// 12-vertex LINESTRING subdivided with `max_vertices = 5`, `grid_size = -1`
/// yields twelve 2-vertex pieces (5 is the minimum PostGIS 3.3 accepts for
/// lineal geometries; smaller values raise `lwgeom_subdivide_prec`).
#[test]
fn subdivide_expands_to_one_row_per_sub_geometry_test() {
    let mut conn = initialize();

    let rows: Vec<GeometryContainer<Point>> = geom_subdivide::table
        .select(st_subdivide(geom_subdivide::geom, 5, -1.0))
        .get_results(&mut conn)
        .unwrap();

    assert!(
        rows.len() > 1,
        "the set-returning expansion must yield MORE THAN ONE row, got {}",
        rows.len()
    );
    assert_eq!(
        12,
        rows.len(),
        "piece count pinned live on postgis/postgis:15-3.3"
    );
    for (i, row) in rows.iter().enumerate() {
        match row {
            GeometryContainer::LineString(line) => assert!(
                line.points.len() <= 5,
                "piece {} must respect max_vertices = 5, got {} points",
                i,
                line.points.len()
            ),
            _ => panic!("piece {} must decode as a LineString geometry", i),
        }
    }
}
