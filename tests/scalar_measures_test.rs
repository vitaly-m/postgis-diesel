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

    scalar_measure_functions (id) {
        id -> Int4,
        name -> Text,
        geom -> Geometry,
        geom_b -> Geometry,
        geom_c -> Geometry,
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
        let _ = diesel::sql_query("DROP TABLE IF EXISTS scalar_measure_functions;")
            .execute(&mut setup);
        let _ = diesel::sql_query(
            "CREATE TABLE scalar_measure_functions(
                id SERIAL PRIMARY KEY,
                name TEXT NOT NULL,
                geom geometry NOT NULL,
                geom_b geometry NOT NULL,
                geom_c geometry NOT NULL,
                nullable_geom geometry
            )",
        )
        .execute(&mut setup);

        // Fixture rows cover every measure. `geom_b`/`geom_c` are second and
        // third operands for the binary/ternary functions (`POINT(0 0)` filler
        // elsewhere). `nullable_geom` is NULL everywhere except on `square`, so
        // the nullable module can yield both a None (NULL geom) and a Some for
        // st_area. All values are SRID 4326.
        let _ = diesel::sql_query(
            "INSERT INTO scalar_measure_functions (name, geom, geom_b, geom_c, nullable_geom) VALUES
                ('square',       ST_SetSRID(ST_GeomFromText('POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))'), 4326)),
                ('line_z_rise',  ST_SetSRID(ST_GeomFromText('LINESTRING Z (0 0 0, 0 0 4)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('line_z_flat',  ST_SetSRID(ST_GeomFromText('LINESTRING Z (3 4 0, 3 4 12)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('line_z_diag',  ST_SetSRID(ST_GeomFromText('LINESTRING Z (0 0 0, 3 4 5)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('poly_z_flat',  ST_SetSRID(ST_GeomFromText('POLYGON Z ((0 0 0, 2 0 0, 2 2 0, 0 2 0, 0 0 0))'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('az',           ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(1 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 1)'), 4326), NULL),
                ('angle',        ST_SetSRID(ST_GeomFromText('LINESTRING(0 0, 1 0)'), 4326), ST_SetSRID(ST_GeomFromText('LINESTRING(0 0, 0 1)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('angle3',       ST_SetSRID(ST_GeomFromText('POINT(1 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 1)'), 4326), NULL),
                ('angle4',       ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(1 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 1)'), 4326), NULL),
                ('sph',          ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 1)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('sph_line',     ST_SetSRID(ST_GeomFromText('LINESTRING(0 0, 0 1)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('haus_par',     ST_SetSRID(ST_GeomFromText('LINESTRING(0 0, 0 10)'), 4326), ST_SetSRID(ST_GeomFromText('LINESTRING(1 0, 1 10)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('haus_l',       ST_SetSRID(ST_GeomFromText('LINESTRING(0 0, 1 10, 2 0)'), 4326), ST_SetSRID(ST_GeomFromText('LINESTRING(0 0, 2 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('minclr',       ST_SetSRID(ST_GeomFromText('POLYGON((0 0, 0 1, 1 1, 0.5 0.25, 1 0, 0 0))'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('mdist',        ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(3 4)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL),
                ('mdist3d',      ST_SetSRID(ST_GeomFromText('POINT Z (0 0 0)'), 4326), ST_SetSRID(ST_GeomFromText('POINT Z (1 2 2)'), 4326), ST_SetSRID(ST_GeomFromText('POINT(0 0)'), 4326), NULL);",
        )
        .execute(&mut setup);
    });
    connection
}

/// Read a single scalar measure over the NOT NULL columns for the row named
/// `$row`, deserialized as `$ty`.
macro_rules! pick {
    ($conn:ident, $sel:expr, $row:expr, $ty:ty) => {{
        let __v: $ty = scalar_measure_functions::table
            .select($sel)
            .filter(scalar_measure_functions::name.eq($row))
            .get_result(&mut $conn)
            .expect("scalar measure query failed");
        __v
    }};
}

fn assert_close(actual: f64, expected: f64, eps: f64) {
    assert!(
        (actual - expected).abs() < eps,
        "actual {} differs from expected {} by more than {}",
        actual,
        expected,
        eps
    );
}

// The spheroid WKT is passed as a SQL *literal* fragment, not a bind: PostGIS
// 3.3 has no implicit `text -> spheroid` cast entry (pg_cast), so a prepared
// statement with a bind typed `text` fails with
// `function st_distancespheroid(geometry, geometry, text) does not exist`,
// while a literal (unknown-type) argument resolves via the input function.
// This is the documented fallback from design.md Risks.
const SPHEROID_WKT: &str = "SPHEROID[\"WGS 84\",6378137,298.257223563]";

fn spheroid_sql() -> String {
    format!("'{}'", SPHEROID_WKT)
}

#[test]
fn area_and_perimeter_square() {
    let mut conn = initialize();
    use scalar_measure_functions::geom;

    // Spec scenario "Area and perimeter of a square": 4.0 / 8.0.
    assert_close(pick!(conn, st_area(geom), "square", f64), 4.0, 1e-9);
    assert_close(pick!(conn, st_perimeter(geom), "square", f64), 8.0, 1e-9);
    assert_close(pick!(conn, st_perimeter_2d(geom), "square", f64), 8.0, 1e-9);
}

#[test]
fn length_2d_vs_3d() {
    let mut conn = initialize();
    use scalar_measure_functions::geom;

    // Spec scenario "3D length of a Z line". Note: the spec quotes st_length == 4.0
    // for `LINESTRING Z (0 0 0, 0 0 4)`, but ST_Length is the 2D measure and
    // PostGIS 3.3 returns 0.0 there (the XY projection is the degenerate point
    // (0,0) -> (0,0)). Corrected to the actual DB behaviour, as with the
    // SmallInt return types in §2 — "2D ignores Z" means exactly this.
    assert_close(pick!(conn, st_length(geom), "line_z_rise", f64), 0.0, 1e-9);
    assert_close(
        pick!(conn, st_3d_length(geom), "line_z_rise", f64),
        4.0,
        1e-9,
    );

    // `LINESTRING Z (3 4 0, 3 4 12)`: 0.0 (2D projection) and 12.0 (3D).
    assert_close(pick!(conn, st_length(geom), "line_z_flat", f64), 0.0, 1e-9);
    assert_close(
        pick!(conn, st_3d_length(geom), "line_z_flat", f64),
        12.0,
        1e-9,
    );

    // ST_Length2D on a slanted 3D segment is the XY length; ST_3DLength adds Z.
    assert_close(
        pick!(conn, st_length_2d(geom), "line_z_diag", f64),
        5.0,
        1e-9,
    );
    assert_close(
        pick!(conn, st_3d_length(geom), "line_z_diag", f64),
        50.0_f64.sqrt(),
        1e-9,
    );

    // Z-flat polygon: the true 3D perimeter equals the 2D one.
    assert_close(
        pick!(conn, st_3d_perimeter(geom), "poly_z_flat", f64),
        8.0,
        1e-9,
    );
}

#[test]
fn distance_sphere_and_spheroid() {
    let mut conn = initialize();
    use scalar_measure_functions::{geom, geom_b};

    // Spec scenario "Spherical distance": (0 0) -> (0 1) on SRID 4326 is
    // ~111195 m within 1 % (actual PostGIS 3.3: 111195.07973463).
    let sphere = pick!(conn, st_distance_sphere(geom, geom_b), "sph", f64);
    assert_close((sphere - 111195.0) / 111195.0, 0.0, 0.01);

    // Spheroidal distance on WGS 84 for the same meridian degree is
    // 110574.38855779878 m (actual PostGIS 3.3 value), tolerance 1 %.
    let dsph = pick!(
        conn,
        st_distance_spheroid(
            geom,
            geom_b,
            diesel::dsl::sql::<diesel::sql_types::Text>(&spheroid_sql())
        ),
        "sph",
        f64
    );
    assert_close((dsph - 110574.38855779878) / 110574.38855779878, 0.0, 0.01);

    // Spheroidal length of the meridian segment matches the spheroidal distance.
    let lsph = pick!(
        conn,
        st_length_spheroid(
            geom,
            diesel::dsl::sql::<diesel::sql_types::Text>(&spheroid_sql())
        ),
        "sph_line",
        f64
    );
    assert_close((lsph - 110574.38855779878) / 110574.38855779878, 0.0, 0.01);
}

#[test]
fn azimuth_and_angles() {
    let mut conn = initialize();
    use scalar_measure_functions::{geom, geom_b, geom_c};
    use std::f64::consts::PI;

    // ST_Azimuth is clockwise from north: (0 0) -> (1 0) is east = PI/2,
    // (0 0) -> (0 1) is north = 0.
    assert_close(
        pick!(conn, st_azimuth(geom, geom_b), "az", f64),
        PI / 2.0,
        1e-9,
    );
    assert_close(pick!(conn, st_azimuth(geom, geom_c), "az", f64), 0.0, 1e-9);

    // ST_Angle returns the oriented angle; east -> north is 3*PI/2 and the
    // swapped order gives PI/2 (actual PostGIS 3.3 values).
    assert_close(
        pick!(conn, st_angle(geom, geom_b), "angle", f64),
        3.0 * PI / 2.0,
        1e-9,
    );
    assert_close(
        pick!(conn, st_angle(geom_b, geom), "angle", f64),
        PI / 2.0,
        1e-9,
    );

    // Three-point form: angle at the middle point; and the four-point form
    // over two vectors sharing the origin.
    assert_close(
        pick!(conn, st_angle_3pts(geom, geom_b, geom_c), "angle3", f64),
        3.0 * PI / 2.0,
        1e-9,
    );
    assert_close(
        pick!(conn, st_angle_3pts(geom_c, geom_b, geom), "angle3", f64),
        PI / 2.0,
        1e-9,
    );
    assert_close(
        pick!(
            conn,
            st_angle_4pts(geom, geom_b, geom, geom_c),
            "angle4",
            f64
        ),
        3.0 * PI / 2.0,
        1e-9,
    );
}

#[test]
fn hausdorff_and_frechet_on_fixed_lines() {
    let mut conn = initialize();
    use scalar_measure_functions::{geom, geom_b};

    // Parallel unit-spaced lines: both distances are exactly 1.0, densified too.
    assert_close(
        pick!(conn, st_hausdorff_distance(geom, geom_b), "haus_par", f64),
        1.0,
        1e-9,
    );
    assert_close(
        pick!(
            conn,
            st_hausdorff_distance_densify(geom, geom_b, 0.5),
            "haus_par",
            f64
        ),
        1.0,
        1e-9,
    );
    assert_close(
        pick!(conn, st_frechet_distance(geom, geom_b), "haus_par", f64),
        1.0,
        1e-9,
    );
    assert_close(
        pick!(
            conn,
            st_frechet_distance_densify(geom, geom_b, 0.5),
            "haus_par",
            f64
        ),
        1.0,
        1e-9,
    );

    // Vee over a base segment: Hausdorff is 10 (vertex to opposite segment),
    // the plain discrete Frechet is sqrt(101) and densifying it tightens the
    // value down to 10 (actual PostGIS 3.3 values) — proving densify_frac
    // reaches the SQL call.
    assert_close(
        pick!(conn, st_hausdorff_distance(geom, geom_b), "haus_l", f64),
        10.0,
        1e-9,
    );
    assert_close(
        pick!(
            conn,
            st_hausdorff_distance_densify(geom, geom_b, 0.5),
            "haus_l",
            f64
        ),
        10.0,
        1e-9,
    );
    let frechet_plain = pick!(conn, st_frechet_distance(geom, geom_b), "haus_l", f64);
    assert_close(frechet_plain, 101.0_f64.sqrt(), 1e-6);
    let frechet_densified = pick!(
        conn,
        st_frechet_distance_densify(geom, geom_b, 0.5),
        "haus_l",
        f64
    );
    assert_close(frechet_densified, 10.0, 1e-9);
    assert!(
        frechet_densified < frechet_plain,
        "densify must tighten the discrete Frechet distance: {} < {}",
        frechet_densified,
        frechet_plain
    );
}

#[test]
fn minimum_clearance_and_max_distances() {
    let mut conn = initialize();
    use scalar_measure_functions::{geom, geom_b};

    // Classic self-approaching polygon: clearance of the 0.25-deep notch.
    assert_close(
        pick!(conn, st_minimum_clearance(geom), "minclr", f64),
        0.25,
        1e-12,
    );

    // 3-4-5 pair; the Z pair (0 0 0)-(1 2 2) is 2D sqrt(5), 3D 3.
    assert_close(
        pick!(conn, st_max_distance(geom, geom_b), "mdist", f64),
        5.0,
        1e-9,
    );
    assert_close(
        pick!(conn, st_distance(geom, geom_b), "mdist3d", f64),
        5.0_f64.sqrt(),
        1e-9,
    );
    assert_close(
        pick!(conn, st_3d_distance(geom, geom_b), "mdist3d", f64),
        3.0,
        1e-9,
    );
    assert_close(
        pick!(conn, st_3d_max_distance(geom, geom_b), "mdist3d", f64),
        3.0,
        1e-9,
    );
}

#[test]
fn nullable_area_on_null_input_is_none() {
    let mut conn = initialize();
    use scalar_measure_functions::nullable_geom;

    // functions_nullable::st_area over a NULL geometry column must yield None.
    let none_row: Option<f64> = scalar_measure_functions::table
        .select(functions_nullable::st_area(nullable_geom))
        .filter(scalar_measure_functions::name.eq("az"))
        .get_result(&mut conn)
        .expect("nullable st_area query failed");
    assert_eq!(none_row, None);

    // …and Some(4.0) on the non-NULL row of the same column.
    let some_row: Option<f64> = scalar_measure_functions::table
        .select(functions_nullable::st_area(nullable_geom))
        .filter(scalar_measure_functions::name.eq("square"))
        .get_result(&mut conn)
        .expect("nullable st_area query failed");
    assert_eq!(some_row, Some(4.0));
}
