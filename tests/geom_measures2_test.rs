//! Integration tests for the scalar measurement completion group — task 7.2
//! of add-postgis-geometry-functions, scenarios
//! specs/postgis-sql-functions/spec.md:317-331 (normative measures-completion
//! table, Area2D and NumPatches) plus the card's coverage list:
//! `st_length_2d_spheroid` with the WGS 84 spheroid WKT and NULL input on
//! the nullable module. Fixture table modeled on
//! `tests/geom_processing_test.rs`; the spheroid SQL-literal helper mirrors
//! the precedent in `tests/scalar_measures_test.rs`.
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
    geom_measures2 (id) {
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
        let _ = diesel::sql_query("DROP TABLE geom_measures2").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_measures2
(
    id            SERIAL PRIMARY KEY,
    name          TEXT NOT NULL,
    geom          geometry(GEOMETRY, 4326),
    geom_nullable geometry(GEOMETRY, 4326)
)",
        )
        .execute(&mut conn);
        let _ = diesel::sql_query(
            "INSERT INTO geom_measures2 (name, geom, geom_nullable) VALUES
             ('square', ST_GeomFromText('POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))', 4326), ST_GeomFromText('POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))', 4326)),
             ('null_row', NULL, NULL)",
        )
        .execute(&mut conn);
    });
    conn
}

// The spheroid WKT is passed as a SQL *literal* fragment, not a bind:
// PostGIS 3.3 has no implicit `text -> spheroid` cast entry (pg_cast), so a
// prepared statement with a bind typed `text` fails, while a literal
// (unknown-type) argument resolves via the input function. This is the
// documented fallback from design.md Risks (precedent:
// tests/scalar_measures_test.rs).
const SPHEROID_WKT: &str = "SPHEROID[\"WGS 84\",6378137,298.257223563]";

fn spheroid_sql() -> String {
    format!("'{}'", SPHEROID_WKT)
}

/// Scenario "Area2D and NumPatches" (spec.md:322-325, area half): the 2D
/// area of the 2×2 envelope is exactly 4.0. NOTE: the scenario literal
/// `st_make_envelope(0,0,2,0,0,0)` is degenerate as written (ymax = 0) and
/// carries the 6-argument PostGIS shape, while the declared arity is 5
/// (design D3 keeps SQL DEFAULT values unexposed); the intended 2×2
/// envelope is (0, 0, 2, 2) with srid 0 — same divergence class as the §6
/// buffer tolerance, follow-up spec fix recommended. The 3D guard pins the
/// "2D only" contract: Z coordinates do not affect the area.
#[test]
fn area_2d_test() {
    let mut conn = initialize();

    let area: f64 = geom_measures2::table
        .select(st_area_2d(st_make_envelope(0.0, 0.0, 2.0, 2.0, 0)))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (area - 4.0).abs() < 1e-9,
        "st_area_2d of the 2x2 envelope must be 4.0, got {}",
        area
    );

    let area_z: f64 = geom_measures2::table
        .select(st_area_2d(st_geom_from_text(
            "POLYGON((0 0 5, 2 0 5, 2 2 5, 0 2 5, 0 0 5))",
        )))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (area_z - 4.0).abs() < 1e-9,
        "st_area_2d must ignore Z coordinates, got {}",
        area_z
    );
}

/// Scenario "Area2D and NumPatches" (spec.md:322-325, NumPatches half):
/// NOTE — spec-vs-live divergence (same class as §6's buffer tolerance and
/// §5's ST_Rotate radians): the scenario expects `st_num_patches` of the
/// CURVEPOLYGON literal to be `1`, but on the pinned environment
/// (postgis/postgis:15-3.3) `ST_NumPatches` counts the faces of a
/// POLYHEDRALSURFACE and returns NULL for every other geometry class — the
/// pg_proc source is `CASE WHEN GeometryType = 'ST_PolyhedralSurface' THEN
/// ST_NumGeometries ELSE NULL END`, verified live: the scenario's
/// CURVEPOLYGON literal evaluates to NULL. The live behavior is pinned here
/// (a 2-face POLYHEDRALSURFACE Z counts as 2; the scenario literal is NULL,
/// decoded through the nullable module since the strict decoder rejects
/// NULL) — follow-up spec fix recommended, mirroring the §6 reviewer note.
#[test]
fn num_patches_test() {
    let mut conn = initialize();

    let faces: i32 = geom_measures2::table
        .select(st_num_patches(st_geom_from_text(
            "POLYHEDRALSURFACE Z(((0 0 0, 0 1 0, 1 1 0, 0 0 0)), ((0 0 0, 0 1 0, 0 1 1, 0 0 0)))",
        )))
        .get_result(&mut conn)
        .unwrap();
    assert_eq!(
        2, faces,
        "the 2-face POLYHEDRALSURFACE must count as 2 patches"
    );

    // The scenario literal (spec.md:324): NULL on the live 3.3 — pinned via
    // the nullable module.
    let curve_polygon: Option<i32> = geom_measures2::table
        .select(functions_nullable::st_num_patches(
            functions_nullable::st_geom_from_text(
                "CURVEPOLYGON(CIRCULARSTRING(0 0, 2 1, 4 0, 2 -1, 0 0))",
            ),
        ))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        curve_polygon.is_none(),
        "the scenario's CURVEPOLYGON literal must be NULL on PostGIS 3.3, got {:?}",
        curve_polygon
    );
}

/// `st_length_2d_spheroid` with the WGS 84 spheroid WKT: one degree of
/// longitude along the equator is exactly a·Δλ = 6378137·π/180 ≈
/// 111319.49079327358 meters; the value is pinned with a 1 mm tolerance and
/// cross-checked against the scalar-module `st_length_spheroid` (same
/// spheroid, same line — the two declarations must agree).
#[test]
fn length_2d_spheroid_test() {
    let mut conn = initialize();
    let line = st_geom_from_text("LINESTRING(0 0, 1 0)");

    let expected = 6378137.0 * std::f64::consts::PI / 180.0;

    let length: f64 = geom_measures2::table
        .select(st_length_2d_spheroid(
            line,
            diesel::dsl::sql::<diesel::sql_types::Text>(&spheroid_sql()),
        ))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (length - expected).abs() < 1e-3,
        "equatorial degree on WGS 84 must be {} m, got {}",
        expected,
        length
    );
    assert!(
        length > 100_000.0,
        "the spheroid must actually apply (planar degree length is 1.0), got {}",
        length
    );

    let scalar_length: f64 = geom_measures2::table
        .select(st_length_spheroid(
            line,
            diesel::dsl::sql::<diesel::sql_types::Text>(&spheroid_sql()),
        ))
        .get_result(&mut conn)
        .unwrap();
    assert!(
        (length - scalar_length).abs() < 1e-9,
        "st_length_2d_spheroid must agree with the scalar st_length_spheroid: {} vs {}",
        length,
        scalar_length
    );
}

/// NULL input on the nullable module: `functions_nullable::st_area_2d` and
/// `functions_nullable::st_num_patches` over the NULL geometry column are
/// `None` without an error; the non-NULL square row decodes to `Some(4.0)`.
#[test]
fn nullable_null_input_test() {
    let mut conn = initialize();
    use geom_measures2::geom_nullable;

    let none_area: Option<f64> = geom_measures2::table
        .select(functions_nullable::st_area_2d(geom_nullable))
        .filter(geom_measures2::name.eq("null_row"))
        .get_result(&mut conn)
        .expect("nullable st_area_2d query failed");
    assert!(none_area.is_none());

    let some_area: Option<f64> = geom_measures2::table
        .select(functions_nullable::st_area_2d(geom_nullable))
        .filter(geom_measures2::name.eq("square"))
        .get_result(&mut conn)
        .expect("nullable st_area_2d query failed");
    let area = some_area.expect("non-NULL geometry must produce Some");
    assert!(
        (area - 4.0).abs() < 1e-9,
        "the square row must decode to area 4.0, got {}",
        area
    );

    let none_patches: Option<i32> = geom_measures2::table
        .select(functions_nullable::st_num_patches(geom_nullable))
        .filter(geom_measures2::name.eq("null_row"))
        .get_result(&mut conn)
        .expect("nullable st_num_patches query failed");
    assert!(none_patches.is_none());
}
