#![cfg(feature = "postgres")]
#[macro_use]
extern crate diesel;

use std::env;
use std::sync::Once;

use diesel::pg::PgConnection;
use diesel::Connection;
use diesel::{QueryDsl, RunQueryDsl};
use dotenvy::dotenv;

use crate::diesel::ExpressionMethods;
use postgis_diesel::functions::*;
use postgis_diesel::functions_nullable;

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;

    scalar_validation_functions (id) {
        id -> Int4,
        name -> Text,
        geom -> Geometry,
        nullable_geom -> Nullable<Geometry>,
    }
}

fn establish_connection() -> PgConnection {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    PgConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}

static INIT: Once = Once::new();

fn initialize() -> PgConnection {
    let connection = establish_connection();
    INIT.call_once(|| {
        let mut setup = establish_connection();
        let _ = diesel::sql_query("CREATE EXTENSION IF NOT EXISTS postgis;")
            .execute(&mut setup);
        let _ = diesel::sql_query("DROP TABLE IF EXISTS scalar_validation_functions;")
            .execute(&mut setup);
        let _ = diesel::sql_query(
            "CREATE TABLE scalar_validation_functions(
                id SERIAL PRIMARY KEY,
                name TEXT NOT NULL,
                geom geometry NOT NULL,
                nullable_geom geometry
            )",
        )
        .execute(&mut setup);

        // Fixture rows for the validation scenarios (spec.md:120-127).
        // `bowtie` is the self-intersecting "butterfly" polygon from the spec;
        // `square` is a valid polygon. `nullable_geom` mirrors `geom` but is
        // NULL on `bowtie`, so functions_nullable yields both None and Some.
        let _ = diesel::sql_query(
            "INSERT INTO scalar_validation_functions (name, geom, nullable_geom) VALUES
                ('bowtie', ST_SetSRID(ST_GeomFromText('POLYGON((0 0, 2 2, 0 2, 2 0, 0 0))'), 4326), NULL),
                ('square', ST_SetSRID(ST_GeomFromText('POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))'), 4326),
                 ST_SetSRID(ST_GeomFromText('POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))'), 4326));",
        )
        .execute(&mut setup);
    });
    connection
}

/// Read a single scalar validation result over the NOT NULL `geom` column for
/// the row named `$row`, deserialized as `$ty`.
macro_rules! pick {
    ($conn:ident, $sel:expr, $row:expr, $ty:ty) => {{
        let __v: $ty = scalar_validation_functions::table
            .select($sel)
            .filter(scalar_validation_functions::name.eq($row))
            .get_result(&mut $conn)
            .expect("scalar validation query failed");
        __v
    }};
}

#[test]
fn invalid_bowtie_is_not_valid() {
    let mut conn = initialize();
    use scalar_validation_functions::geom;

    // Spec scenario "Invalid bowtie polygon": st_is_valid -> false.
    let valid: bool = pick!(conn, st_is_valid(geom), "bowtie", bool);
    assert!(!valid);
}

#[test]
fn bowtie_reason_contains_self_intersection() {
    let mut conn = initialize();
    use scalar_validation_functions::geom;

    // Spec scenario "Invalidity reason": the string contains Self-intersection.
    let reason: String = pick!(conn, st_is_valid_reason(geom), "bowtie", String);
    assert!(
        reason.contains("Self-intersection"),
        "reason {:?} does not contain 'Self-intersection'",
        reason
    );
}

#[test]
fn valid_square_is_valid() {
    let mut conn = initialize();
    use scalar_validation_functions::geom;

    // Valid polygon -> true.
    let valid: bool = pick!(conn, st_is_valid(geom), "square", bool);
    assert!(valid);
}

#[test]
fn flags_arity_returns_validity() {
    let mut conn = initialize();
    use scalar_validation_functions::geom;

    // Flags arity (ST_IsValid with flags): flags=0 -> full check, same as the base arity.
    let valid_bowtie: bool = pick!(conn, st_is_valid_flags(geom, 0), "bowtie", bool);
    let valid_square: bool = pick!(conn, st_is_valid_flags(geom, 0), "square", bool);
    assert!(!valid_bowtie);
    assert!(valid_square);
}

#[test]
fn nullable_validation_on_null_input_is_none() {
    let mut conn = initialize();
    use scalar_validation_functions::nullable_geom;

    // functions_nullable::st_is_valid over a NULL geometry column must yield None.
    let none_row: Option<bool> = scalar_validation_functions::table
        .select(functions_nullable::st_is_valid(nullable_geom))
        .filter(scalar_validation_functions::name.eq("bowtie"))
        .get_result(&mut conn)
        .expect("nullable st_is_valid query failed");
    assert_eq!(none_row, None);

    // …and Some(true) on the non-NULL row of the same column.
    let some_row: Option<bool> = scalar_validation_functions::table
        .select(functions_nullable::st_is_valid(nullable_geom))
        .filter(scalar_validation_functions::name.eq("square"))
        .get_result(&mut conn)
        .expect("nullable st_is_valid query failed");
    assert_eq!(some_row, Some(true));
}
