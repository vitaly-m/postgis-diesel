//! Integration tests for geometry return typing — task 8.1 of
//! add-postgis-geometry-functions, requirement "Geometry return typing"
//! (specs/postgis-sql-functions/spec.md:332-355) and design D4
//! (design.md:61-63): exact decode into the concrete struct where PostGIS
//! guarantees the result class (`Point`, `LineString`, `Polygon`), container
//! decode into `GeometryContainer` otherwise, and the `G: GeoType`-generic
//! declarations (`st_set_srid`, `st_intersection`) returning `G`. The
//! `functions_nullable` module wraps every result in `Nullable<T>` with the
//! same mapping. Fixture table modeled on `tests/geom_transform_test.rs`.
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
use postgis_diesel::sql_types::Geometry;
use postgis_diesel::types::{GeometryContainer, LineString, Point, PointZ, Polygon};

static INIT: Once = Once::new();

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_return_typing (id) {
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
        let _ = diesel::sql_query("DROP TABLE geom_return_typing").execute(&mut conn);

        let _ = diesel::sql_query(
            "CREATE TABLE geom_return_typing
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
            "INSERT INTO geom_return_typing (name, geom, geog, geom_nullable) VALUES
             ('base', ST_GeomFromText('POINT(0 0)', 4326), ST_GeogFromText('POINT(37.6173 55.7558)'), ST_GeomFromText('POINT(0 0)', 4326)),
             ('null_row', NULL, NULL, NULL)",
        )
        .execute(&mut conn);
    });
    conn
}

/// Scenario "Exact decode" (spec.md:350-352): `st_centroid` of the 2×2
/// square polygon selected into `Point` loads as `Point { x: 1.0, y: 1.0 }`
/// — the mapping table row `Point ← ST_Centroid`.
#[test]
fn centroid_exact_decode_point_test() {
    let mut conn = initialize();

    let centroid: Point = geom_return_typing::table
        .select(st_centroid(st_geom_from_text(
            "POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))",
        )))
        .get_result(&mut conn)
        .expect("st_centroid must decode exactly into Point");

    assert!(
        (centroid.x - 1.0).abs() < 1e-9,
        "centroid x must be 1.0, got {}",
        centroid.x
    );
    assert!(
        (centroid.y - 1.0).abs() < 1e-9,
        "centroid y must be 1.0, got {}",
        centroid.y
    );
}

/// Mapping table row `LineString ← ST_ExteriorRing` (spec.md:337-355): the
/// exterior ring of an envelope decodes exactly into `LineString<Point>`.
/// Live on the pinned environment (postgis/postgis:15-3.3) the ring is the
/// closed 5-point `LINESTRING(0 0,0 2,2 2,2 0,0 0)`.
#[test]
fn exterior_ring_exact_decode_linestring_test() {
    let mut conn = initialize();

    let ring: LineString<Point> = geom_return_typing::table
        .select(st_exterior_ring(st_make_envelope(0.0, 0.0, 2.0, 2.0, 4326)))
        .get_result(&mut conn)
        .expect("st_exterior_ring must decode exactly into LineString");

    assert_eq!(5, ring.points.len(), "closed ring has 5 points");
    let first = ring.points.first().expect("ring must not be empty");
    let last = ring.points.last().expect("ring must not be empty");
    assert!(
        (first.x - 0.0).abs() < 1e-9 && (first.y - 0.0).abs() < 1e-9,
        "ring starts at (0 0), got ({}, {})",
        first.x,
        first.y
    );
    assert!(
        (last.x - first.x).abs() < 1e-9 && (last.y - first.y).abs() < 1e-9,
        "ring is closed: last point must equal the first"
    );
    // The two opposite corners pin the 2×2 extent (live order: (0 2), (2 2), (2 0)).
    let xs: Vec<f64> = ring.points.iter().map(|p| p.x).collect();
    let ys: Vec<f64> = ring.points.iter().map(|p| p.y).collect();
    assert!(xs.contains(&2.0) && xs.contains(&0.0), "ring xs: {:?}", xs);
    assert!(ys.contains(&2.0) && ys.contains(&0.0), "ring ys: {:?}", ys);
}

/// Mapping table row `Polygon ← ST_Envelope, ST_MakeEnvelope, ST_TileEnvelope`
/// (spec.md:337-355): all three envelope constructors decode exactly into
/// `Polygon<Point>`.
///
/// Live-behavior notes on the pinned environment (postgis/postgis:15-3.3):
/// `ST_Envelope` returns the input point unchanged for POINT inputs, so the
/// Polygon mapping is pinned with a dimension ≥ 1 input (LINESTRING);
/// `ST_TileEnvelope`'s `map_surface` argument must be a BBOX geometry, built
/// here with `ST_MakeBox2D` — not exposed as a Rust declaration, hence the
/// raw SQL fragment. Same spec-vs-live divergence class as §5 (ST_Rotate)
/// and §6 (ST_NumPatches), accepted in review.
#[test]
fn envelope_functions_exact_decode_polygon_test() {
    let mut conn = initialize();

    // ST_MakeEnvelope — 5-arg fixed-arity declaration (design D3).
    let make_env: Polygon<Point> = geom_return_typing::table
        .select(st_make_envelope(0.0, 0.0, 2.0, 2.0, 4326))
        .get_result(&mut conn)
        .expect("st_make_envelope must decode exactly into Polygon");
    assert_eq!(1, make_env.rings.len());
    assert_eq!(5, make_env.rings[0].len(), "closed exterior ring");
    assert_eq!(Some(4326), make_env.srid);

    // ST_Envelope of a LINESTRING → bounding POLYGON.
    let env: Polygon<Point> = geom_return_typing::table
        .select(st_envelope(st_geom_from_text("LINESTRING(0 0, 2 2)")))
        .get_result(&mut conn)
        .expect("st_envelope must decode exactly into Polygon");
    assert_eq!(1, env.rings.len());
    assert_eq!(5, env.rings[0].len(), "closed exterior ring");

    // ST_TileEnvelope — tile (1, 1) of the 2×2 web-Mercator grid over the
    // full-extent bbox, zero margin: POLYGON((0 -85.05,0 0,180 0,180 -85.05,0 -85.05)).
    let bbox =
        diesel::dsl::sql::<Geometry>("ST_MakeBox2D(ST_Point(-180, -85.05), ST_Point(180, 85.05))");
    let tile: Polygon<Point> = geom_return_typing::table
        .select(st_tile_envelope(1, 1, 1, bbox, 0.0))
        .get_result(&mut conn)
        .expect("st_tile_envelope must decode exactly into Polygon");
    assert_eq!(1, tile.rings.len());
    assert_eq!(5, tile.rings[0].len(), "closed exterior ring");
    let ring = &tile.rings[0];
    let min_x = ring.iter().fold(f64::INFINITY, |acc, p| acc.min(p.x));
    let max_x = ring.iter().fold(f64::NEG_INFINITY, |acc, p| acc.max(p.x));
    let min_y = ring.iter().fold(f64::INFINITY, |acc, p| acc.min(p.y));
    let max_y = ring.iter().fold(f64::NEG_INFINITY, |acc, p| acc.max(p.y));
    assert!(
        (min_x - 0.0).abs() < 1e-9 && (max_x - 180.0).abs() < 1e-9,
        "tile x extent: {}..{}",
        min_x,
        max_x
    );
    assert!(
        (min_y + 85.05).abs() < 1e-9 && max_y.abs() < 1e-9,
        "tile y extent: {}..{}",
        min_y,
        max_y
    );
}

/// Constructor types (mapping table, spec.md:337-355): `st_point` decodes
/// exactly into `Point` (row `Point ← ST_Point`), `st_point_z` into
/// `PointZ` (row `Point ← ST_PointZ`). The Rust type annotation on the
/// decoded value **is** the typing check.
#[test]
fn constructor_types_exact_decode_test() {
    let mut conn = initialize();

    let p: Point = geom_return_typing::table
        .select(st_point(1.0, 2.0))
        .get_result(&mut conn)
        .expect("st_point must decode exactly into Point");
    assert!((p.x - 1.0).abs() < 1e-9 && (p.y - 2.0).abs() < 1e-9);
    assert_eq!(None, p.srid, "no SRID was set on the input");

    let pz: PointZ = geom_return_typing::table
        .select(st_point_z(1.0, 2.0, 3.0, 4326))
        .get_result(&mut conn)
        .expect("st_point_z must decode exactly into PointZ");
    assert!((pz.x - 1.0).abs() < 1e-9 && (pz.y - 2.0).abs() < 1e-9 && (pz.z - 3.0).abs() < 1e-9);
    assert_eq!(Some(4326), pz.srid);
}

/// Scenario "Container decode" (spec.md:354-355): `st_buffer` around
/// `st_point(0, 0)` with radius 1.0 loads into `GeometryContainer<Point>`
/// as a polygon-like geometry — the mapping table's fallback row
/// `GeometryContainer ← every other geometry-returning declaration`.
///
/// Spec-vs-live notes: the spec writes the container as
/// `GeometryContainer<Point<2>>`, but the crate's point type parameter is
/// not dimension-generic (`Point` is the 2D type, `PointZ` the 3D one), so
/// the Rust equivalent is `GeometryContainer<Point>`; the legacy `st_buffer`
/// declaration is fixed-arity 3 (design D3), so the third
/// `buffer_style_parameters` argument is passed as `''` (PostGIS default
/// parameters) in place of the spec's two-argument scenario.
#[test]
fn buffer_container_decode_test() {
    let mut conn = initialize();

    let buf: GeometryContainer<Point> = geom_return_typing::table
        .select(st_buffer(st_point(0.0, 0.0), 1.0, ""))
        .get_result(&mut conn)
        .expect("st_buffer must decode into GeometryContainer<Point>");

    match &buf {
        GeometryContainer::Polygon(poly) => {
            assert_eq!(1, poly.rings.len());
            let ring = &poly.rings[0];
            assert!(
                ring.len() >= 30,
                "unit-radius buffer is quantized into ~47 vertices, got {}",
                ring.len()
            );
            let first = ring.first().expect("ring must not be empty");
            let last = ring.last().expect("ring must not be empty");
            assert!(
                (first.x - last.x).abs() < 1e-9 && (first.y - last.y).abs() < 1e-9,
                "buffer ring is closed"
            );
            // Live first vertex of the unit buffer: (1 0) — radius 1 from the origin.
            assert!(
                (first.x - 1.0).abs() < 1e-9 && first.y.abs() < 1e-9,
                "buffer starts at (1 0), got ({}, {})",
                first.x,
                first.y
            );
        }
        _ => panic!(
            "st_buffer must decode as the Polygon variant, got {:?}",
            buf
        ),
    }
}

/// The `G: GeoType`-generic declarations (spec.md:335-336, design D4):
/// `st_set_srid` and `st_intersection` return `G`. The `Geometry`
/// instantiation decodes as the concrete result class; the `Geography`
/// instantiation (turbofish pins `G = Geography`) stays on the geography
/// overload and decodes through the geography reader.
#[test]
fn generic_set_srid_and_intersection_return_g_test() {
    let mut conn = initialize();
    use geom_return_typing::geog;

    // Geometry overload of ST_SetSRID: G = Geometry, SRID stamped on the result.
    let srid_point: Point = geom_return_typing::table
        .select(st_set_srid(st_point(1.0, 2.0), 4326))
        .get_result(&mut conn)
        .expect("generic st_set_srid (Geometry) must decode into Point");
    assert!((srid_point.x - 1.0).abs() < 1e-9 && (srid_point.y - 2.0).abs() < 1e-9);
    assert_eq!(Some(4326), srid_point.srid);

    // ST_Intersection of two overlapping envelopes: G = Geometry, result is
    // the intersection POLYGON((1 2,2 2,2 1,1 1,1 2)) on the pinned version.
    let inter: Polygon<Point> = geom_return_typing::table
        .select(st_intersection(
            st_make_envelope(0.0, 0.0, 2.0, 2.0, 4326),
            st_make_envelope(1.0, 1.0, 3.0, 3.0, 4326),
        ))
        .get_result(&mut conn)
        .expect("generic st_intersection (Geometry) must decode into Polygon");
    assert_eq!(1, inter.rings.len());
    assert_eq!(5, inter.rings[0].len(), "closed intersection ring");

    // Geography overload of ST_SetSRID: the same declaration on a geography
    // column — `G` infers to `Geography` from the argument, geography in /
    // geography out, decoded through the geography reader. (No turbofish:
    // the generated declaration generics over the argument SQL types too.)
    let geog_point: Point = geom_return_typing::table
        .select(st_set_srid(geog, 3857))
        .get_result(&mut conn)
        .expect("generic st_set_srid (Geography) must decode through the geography reader");
    assert!(
        (geog_point.x - 37.6173).abs() < 1e-9 && (geog_point.y - 55.7558).abs() < 1e-9,
        "geography point coordinates, got ({}, {})",
        geog_point.x,
        geog_point.y
    );
}

/// Requirement (spec.md:333-336): the `functions_nullable` module wraps
/// every result in `Nullable<T>` with the same mapping — `st_centroid` on
/// the NULL geometry column decodes to `None` without an error, the
/// non-NULL row (POINT(0 0)) decodes to `Some(Point { x: 0, y: 0 })`.
#[test]
fn nullable_null_input_test() {
    let mut conn = initialize();
    use geom_return_typing::{geom_nullable, name};

    let none_row: Option<Point> = geom_return_typing::table
        .select(functions_nullable::st_centroid(geom_nullable))
        .filter(name.eq("null_row"))
        .get_result(&mut conn)
        .expect("nullable st_centroid query failed");
    assert!(none_row.is_none(), "NULL geometry must decode to None");

    let some_row: Option<Point> = geom_return_typing::table
        .select(functions_nullable::st_centroid(geom_nullable))
        .filter(name.eq("base"))
        .get_result(&mut conn)
        .expect("nullable st_centroid query failed");
    let point = some_row.expect("POINT(0 0) centroid must decode to Some(Point)");
    assert!(point.x.abs() < 1e-9 && point.y.abs() < 1e-9);
}
