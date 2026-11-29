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
use postgis_diesel::types::{GeometryContainer, Point};

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;

    scalar_output_functions (id) {
        id -> Int4,
        name -> Text,
        geom -> Geometry,
        nullable_geom -> Nullable<Geometry>,
    }
}

// Helper to feed the Bytea outputs (WKB/EWKB) back into the library's EWKB
// decoder: ST_GeomFromEWKB parses both plain WKB and EWKB, and the returned
// geometry column is deserialized by postgis_diesel's existing FromSql path.
diesel::define_sql_function! {
    #[sql_name = "ST_GeomFromEWKB"]
    fn geom_from_ewkb(bytes: ::diesel::sql_types::Bytea) -> postgis_diesel::sql_types::Geometry;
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
        let _ = diesel::sql_query("DROP TABLE IF EXISTS scalar_output_functions;")
            .execute(&mut setup);
        let _ = diesel::sql_query(
            "CREATE TABLE scalar_output_functions(
                id SERIAL PRIMARY KEY,
                name TEXT NOT NULL,
                geom geometry NOT NULL,
                nullable_geom geometry
            )",
        )
        .execute(&mut setup);

        // Fixture rows for the output scenarios (spec.md:165-176).
        // `pt` carries full-precision coordinates so the `_maxdd` scenario is
        // observable; `nullpt` mirrors it with a NULL column for the
        // functions_nullable None check.
        let _ = diesel::sql_query(
            "INSERT INTO scalar_output_functions (name, geom, nullable_geom) VALUES
                ('pt', ST_SetSRID(ST_GeomFromText('POINT(1.123456789 2.987654321)'), 4326),
                 ST_SetSRID(ST_GeomFromText('POINT(1.123456789 2.987654321)'), 4326)),
                ('nullpt', ST_SetSRID(ST_GeomFromText('POINT(1.123456789 2.987654321)'), 4326), NULL),
                ('line', ST_SetSRID(ST_GeomFromText('LINESTRING(1.123456789 2.987654321, 3.456 6.789)'), 4326), NULL);",
        )
        .execute(&mut setup);
    });
    connection
}

/// Read a single scalar output result over the NOT NULL `geom` column for
/// the row named `$row`, deserialized as `$ty`.
macro_rules! pick {
    ($conn:ident, $sel:expr, $row:expr, $ty:ty) => {{
        let __v: $ty = scalar_output_functions::table
            .select($sel)
            .filter(scalar_output_functions::name.eq($row))
            .get_result(&mut $conn)
            .expect("scalar output query failed");
        __v
    }};
}

#[test]
fn as_text_roundtrip() {
    let mut conn = initialize();
    use scalar_output_functions::geom;

    let text: String = pick!(conn, st_as_text(geom), "pt", String);
    assert_eq!(text, "POINT(1.123456789 2.987654321)");
}

#[test]
fn as_text_maxdd_rounds_coordinates() {
    let mut conn = initialize();
    use scalar_output_functions::geom;

    // Spec scenario "WKT with digit limit": st_as_text_maxdd(g, 2).
    let text: String = pick!(conn, st_as_text_maxdd(geom, 2), "pt", String);
    assert_eq!(text, "POINT(1.12 2.99)");
}

#[test]
fn geojson_parses_and_is_a_point() {
    let mut conn = initialize();
    use scalar_output_functions::geom;

    // Spec scenario "Valid GeoJSON": parses with serde_json with "type":"Point".
    let text: String = pick!(conn, st_as_geojson(geom), "pt", String);
    let value: serde_json::Value =
        serde_json::from_str(&text).expect("ST_AsGeoJSON output is not valid JSON");
    assert_eq!(value["type"], "Point");
}

#[test]
fn binary_formats_decode_to_equivalent_geometry() {
    let mut conn = initialize();
    use scalar_output_functions::geom;

    // Spec scenario "Binary formats": Vec<u8> values that the library's EWKB
    // decoder parses back into an equivalent geometry.
    let wkb: Vec<u8> = pick!(conn, st_as_binary(geom), "pt", Vec<u8>);
    assert!(!wkb.is_empty());
    let ewkb: Vec<u8> = pick!(conn, st_as_ewkb(geom), "pt", Vec<u8>);
    assert!(!ewkb.is_empty());

    // Decode through the library: EWKB round-trip preserves SRID, WKB does not.
    let decoded_ewkb: GeometryContainer<Point> = pick!(
        conn,
        geom_from_ewkb(st_as_ewkb(geom)),
        "pt",
        GeometryContainer<Point>
    );
    match decoded_ewkb {
        GeometryContainer::Point(p) => {
            assert_eq!((p.x, p.y), (1.123456789, 2.987654321));
            assert_eq!(p.srid, Some(4326));
        }
        other => panic!("decoded EWKB is not a point: {:?}", other),
    }

    let decoded_wkb: GeometryContainer<Point> = pick!(
        conn,
        geom_from_ewkb(st_as_binary(geom)),
        "pt",
        GeometryContainer<Point>
    );
    match decoded_wkb {
        GeometryContainer::Point(p) => {
            assert_eq!((p.x, p.y), (1.123456789, 2.987654321));
            assert_eq!(p.srid, None);
        }
        other => panic!("decoded WKB is not a point: {:?}", other),
    }
}

#[test]
fn gml_and_kml_contain_root_tag() {
    let mut conn = initialize();
    use scalar_output_functions::geom;

    let gml: String = pick!(conn, st_as_gml(geom), "pt", String);
    assert!(
        gml.contains("<gml:Point"),
        "GML {:?} has no <gml:Point root tag",
        gml
    );

    let kml: String = pick!(conn, st_as_kml(geom), "pt", String);
    // PostGIS 3.3 emits the KML root tag without the `kml:` namespace prefix.
    assert!(
        kml.starts_with("<Point"),
        "KML {:?} has no <Point root tag",
        kml
    );
}

#[test]
fn geohash_truncation_is_a_prefix() {
    let mut conn = initialize();
    use scalar_output_functions::geom;

    // st_geohash_maxchars(g, 3) is a prefix of the full st_geohash(g) string.
    let full: String = pick!(conn, st_geohash(geom), "pt", String);
    let short: String = pick!(conn, st_geohash_maxchars(geom, 3), "pt", String);
    assert_eq!(short.chars().count(), 3);
    assert!(
        full.starts_with(&short),
        "geohash {:?} is not a prefix of {:?}",
        short,
        full
    );
}

#[test]
fn latlon_text_is_dms_format() {
    let mut conn = initialize();
    use scalar_output_functions::geom;

    // The default format is degrees/minutes/seconds (D M S) with direction.
    let dms: String = pick!(conn, st_as_latlon_text(geom), "pt", String);
    assert!(
        dms.contains('°'),
        "latlon text {:?} has no degrees mark",
        dms
    );
    assert!(
        dms.contains('\''),
        "latlon text {:?} has no minutes mark",
        dms
    );
    assert!(
        dms.contains('"'),
        "latlon text {:?} has no seconds mark",
        dms
    );
    // POINT(1.12... 2.98...) — northern and eastern hemispheres.
    assert!(
        dms.contains('N') && dms.contains('E'),
        "latlon text {:?} has no hemisphere letters",
        dms
    );

    // The format arity: an explicit text format passes through (PostGIS
    // rejects repeated D/M tokens, hence exactly one of each).
    let explicit: String = pick!(conn, st_as_latlon_text_format(geom, "D M S"), "pt", String);
    assert!(
        explicit.chars().any(|c| c.is_ascii_digit()),
        "explicit-format latlon text {:?} has no coordinates",
        explicit
    );
}

#[test]
fn suffixed_gml_arities_do_not_conflict() {
    let mut conn = initialize();
    use scalar_output_functions::geom;

    // Spec scenario "Suffixed arities do not conflict": all three resolve
    // separately and each calls ST_AsGML with its own arity.
    let base: String = pick!(conn, st_as_gml(geom), "pt", String);
    let maxdd: String = pick!(conn, st_as_gml_maxdd(geom, 2), "pt", String);
    let opts: String = pick!(conn, st_as_gml_maxdd_options(geom, 2, 0), "pt", String);
    assert!(base.contains("<gml:Point"));
    assert!(maxdd.contains("<gml:Point"));
    assert!(opts.contains("<gml:Point"));
    // The maxdd arity rounds coordinates to 2 decimal places.
    assert!(
        maxdd.contains("1.12") && maxdd.contains("2.99"),
        "maxdd arity did not round coordinates: {:?}",
        maxdd
    );
}

#[test]
fn every_output_declaration_resolves_in_sql() {
    let mut conn = initialize();
    use scalar_output_functions::geom;

    // Each of the 27 table declarations calls an existing PostGIS 3.3 SQL name
    // in its own arity.
    let _: String = pick!(conn, st_as_ewkt(geom), "pt", String);
    let _: String = pick!(conn, st_as_ewkt_maxdd(geom, 2), "pt", String);
    let _: Vec<u8> = pick!(conn, st_as_binary_endian(geom, "NDR"), "pt", Vec<u8>);
    let _: Vec<u8> = pick!(conn, st_as_ewkb_endian(geom, "NDR"), "pt", Vec<u8>);
    let hex: String = pick!(conn, st_as_hexewkb(geom), "pt", String);
    assert!(!hex.is_empty() && hex.chars().all(|c| c.is_ascii_hexdigit()));
    let _: String = pick!(conn, st_as_hexewkb_encoding(geom, "NDR"), "pt", String);
    let geojson_2: String = pick!(conn, st_as_geojson_maxdd(geom, 2), "pt", String);
    assert!(geojson_2.contains("1.12"), "geojson maxdd: {:?}", geojson_2);
    let _: String = pick!(conn, st_as_geojson_maxdd_options(geom, 2, 0), "pt", String);
    let kml_2: String = pick!(conn, st_as_kml_maxdd(geom, 2), "pt", String);
    assert!(kml_2.starts_with("<Point"), "kml maxdd: {:?}", kml_2);
    let svg: String = pick!(conn, st_as_svg(geom), "pt", String);
    assert!(svg.contains("cx"), "svg output: {:?}", svg);
    let _: String = pick!(conn, st_as_svg_rel(geom, 0), "pt", String);
    let _: String = pick!(conn, st_as_svg_rel_maxdd(geom, 0, 2), "pt", String);
    // ST_AsEncodedPolyline takes linear geometries, not Point.
    let polyline: String = pick!(conn, st_as_encoded_polyline(geom), "line", String);
    assert!(!polyline.is_empty());
    let _: String = pick!(
        conn,
        st_as_encoded_polyline_precision(geom, 6),
        "line",
        String
    );
}

#[test]
fn nullable_st_as_text_on_null_input_is_none() {
    let mut conn = initialize();
    use scalar_output_functions::nullable_geom;

    // functions_nullable::st_as_text over a NULL geometry column must yield None.
    let none_row: Option<String> = scalar_output_functions::table
        .select(functions_nullable::st_as_text(nullable_geom))
        .filter(scalar_output_functions::name.eq("nullpt"))
        .get_result(&mut conn)
        .expect("nullable st_as_text query failed");
    assert_eq!(none_row, None);

    // …and Some on the non-NULL row of the same column.
    let some_row: Option<String> = scalar_output_functions::table
        .select(functions_nullable::st_as_text(nullable_geom))
        .filter(scalar_output_functions::name.eq("pt"))
        .get_result(&mut conn)
        .expect("nullable st_as_text query failed");
    assert_eq!(some_row.as_deref(), Some("POINT(1.123456789 2.987654321)"));
}
