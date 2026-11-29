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

    scalar_accessor_functions (id) {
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
        let _ = diesel::sql_query("DROP TABLE IF EXISTS scalar_accessor_functions;")
            .execute(&mut setup);
        let _ = diesel::sql_query(
            "CREATE TABLE scalar_accessor_functions(
                id SERIAL PRIMARY KEY,
                name TEXT NOT NULL,
                geom geometry NOT NULL,
                nullable_geom geometry
            )",
        )
        .execute(&mut setup);

        // Fixture rows cover every accessor. `nullable_geom` is NULL everywhere
        // except on `point3d` (a 3D point), so the nullable module can yield both
        // a None (NULL geom) and a Some (non-NULL geom) for st_ndims.
        let _ = diesel::sql_query(
            "INSERT INTO scalar_accessor_functions (name, geom, nullable_geom) VALUES
                ('point2d',      ST_SetSRID(ST_GeomFromText('POINT(1 2)'), 4326), NULL),
                ('point3d',      ST_SetSRID(ST_GeomFromText('POINT Z (1 2 3)'), 4326), ST_SetSRID(ST_GeomFromText('POINT Z (1 2 3)'), 4326)),
                ('pointm',       ST_SetSRID(ST_GeomFromText('POINT M (1 2 5)'), 4326), NULL),
                ('line',         ST_SetSRID(ST_GeomFromText('LINESTRING(0 0, 1 1, 2 2)'), 4326), NULL),
                ('line_closed',  ST_SetSRID(ST_GeomFromText('LINESTRING(0 0, 1 0, 1 1, 0 0)'), 4326), NULL),
                ('poly',         ST_SetSRID(ST_GeomFromText('POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))'), 4326), NULL),
                ('poly_hole',    ST_SetSRID(ST_GeomFromText('POLYGON((0 0,4 0,4 4,0 4,0 0),(1 1,2 1,2 2,1 2,1 1))'), 4326), NULL),
                ('mpoint',       ST_SetSRID(ST_GeomFromText('MULTIPOINT((0 0),(1 1))'), 4326), NULL);",
        )
        .execute(&mut setup);
    });
    connection
}

/// Read a single scalar accessor over the NOT NULL `geom` column for the row
/// named `$row`, deserialized as `$ty`. ST_IsRing is only ever selected on
/// linear rows (it raises a backend error on non-linear input).
macro_rules! pick {
    ($conn:ident, $sel:expr, $row:expr, $ty:ty) => {{
        let __v: $ty = scalar_accessor_functions::table
            .select($sel)
            .filter(scalar_accessor_functions::name.eq($row))
            .get_result(&mut $conn)
            .expect("scalar accessor query failed");
        __v
    }};
}

#[test]
fn accessors_dimensionality() {
    let mut conn = initialize();

    // ST_CoordDim / ST_NDims return smallint (i16) on PostGIS 3.3.
    assert_eq!(
        pick!(
            conn,
            st_coord_dim(scalar_accessor_functions::geom),
            "point2d",
            i16
        ),
        2
    );
    assert_eq!(
        pick!(
            conn,
            st_coord_dim(scalar_accessor_functions::geom),
            "point3d",
            i16
        ),
        3
    );
    assert_eq!(
        pick!(
            conn,
            st_coord_dim(scalar_accessor_functions::geom),
            "pointm",
            i16
        ),
        3
    );
    assert_eq!(
        pick!(
            conn,
            st_ndims(scalar_accessor_functions::geom),
            "point2d",
            i16
        ),
        2
    );
    assert_eq!(
        pick!(
            conn,
            st_ndims(scalar_accessor_functions::geom),
            "point3d",
            i16
        ),
        3
    );
    assert_eq!(
        pick!(
            conn,
            st_ndims(scalar_accessor_functions::geom),
            "pointm",
            i16
        ),
        3
    );

    // ST_Dimension is integer (i32).
    assert_eq!(
        pick!(
            conn,
            st_dimension(scalar_accessor_functions::geom),
            "poly",
            i32
        ),
        2
    );
    assert_eq!(
        pick!(
            conn,
            st_dimension(scalar_accessor_functions::geom),
            "line",
            i32
        ),
        1
    );
    assert_eq!(
        pick!(
            conn,
            st_dimension(scalar_accessor_functions::geom),
            "point2d",
            i32
        ),
        0
    );

    // ST_Zmflag is smallint (i16). POINT Z -> 2 (spec scenario "POINT Z(…) -> st_zmflag() == 2").
    assert_eq!(
        pick!(
            conn,
            st_zmflag(scalar_accessor_functions::geom),
            "point2d",
            i16
        ),
        0
    );
    assert_eq!(
        pick!(
            conn,
            st_zmflag(scalar_accessor_functions::geom),
            "point3d",
            i16
        ),
        2
    );
    assert_eq!(
        pick!(
            conn,
            st_zmflag(scalar_accessor_functions::geom),
            "pointm",
            i16
        ),
        1
    );
}

#[test]
fn accessors_text_and_srid() {
    let mut conn = initialize();

    // ST_GeometryType returns ST_ prefixed canonical text.
    assert_eq!(
        pick!(
            conn,
            st_geometry_type(scalar_accessor_functions::geom),
            "poly",
            String
        ),
        "ST_Polygon"
    );
    assert_eq!(
        pick!(
            conn,
            st_geometry_type(scalar_accessor_functions::geom),
            "point2d",
            String
        ),
        "ST_Point"
    );
    assert_eq!(
        pick!(
            conn,
            st_geometry_type(scalar_accessor_functions::geom),
            "line",
            String
        ),
        "ST_LineString"
    );

    assert_eq!(
        pick!(
            conn,
            st_srid(scalar_accessor_functions::geom),
            "point2d",
            i32
        ),
        4326
    );
}

#[test]
fn accessors_boolean_predicates() {
    let mut conn = initialize();

    // ST_IsClosed: closed linestring -> true, open -> false, point -> true.
    assert!(pick!(
        conn,
        st_is_closed(scalar_accessor_functions::geom),
        "line_closed",
        bool
    ));
    assert!(!pick!(
        conn,
        st_is_closed(scalar_accessor_functions::geom),
        "line",
        bool
    ));
    assert!(pick!(
        conn,
        st_is_closed(scalar_accessor_functions::geom),
        "point2d",
        bool
    ));

    assert!(pick!(
        conn,
        st_is_collection(scalar_accessor_functions::geom),
        "mpoint",
        bool
    ));
    assert!(!pick!(
        conn,
        st_is_collection(scalar_accessor_functions::geom),
        "point2d",
        bool
    ));

    assert!(!pick!(
        conn,
        st_is_empty(scalar_accessor_functions::geom),
        "point2d",
        bool
    ));

    // ST_IsRing is selected only on LINESTRING rows (PostGIS raises otherwise).
    assert!(pick!(
        conn,
        st_is_ring(scalar_accessor_functions::geom),
        "line_closed",
        bool
    ));
    assert!(!pick!(
        conn,
        st_is_ring(scalar_accessor_functions::geom),
        "line",
        bool
    ));

    assert!(pick!(
        conn,
        st_is_simple(scalar_accessor_functions::geom),
        "point2d",
        bool
    ));
    assert!(pick!(
        conn,
        st_is_simple(scalar_accessor_functions::geom),
        "poly",
        bool
    ));
}

#[test]
fn accessors_counts() {
    let mut conn = initialize();

    assert_eq!(
        pick!(
            conn,
            st_npoints(scalar_accessor_functions::geom),
            "poly",
            i32
        ),
        5
    );
    assert_eq!(
        pick!(
            conn,
            st_npoints(scalar_accessor_functions::geom),
            "line",
            i32
        ),
        3
    );
    assert_eq!(
        pick!(
            conn,
            st_npoints(scalar_accessor_functions::geom),
            "point2d",
            i32
        ),
        1
    );

    assert_eq!(
        pick!(
            conn,
            st_nrings(scalar_accessor_functions::geom),
            "poly",
            i32
        ),
        1
    );
    assert_eq!(
        pick!(
            conn,
            st_nrings(scalar_accessor_functions::geom),
            "poly_hole",
            i32
        ),
        2
    );

    assert_eq!(
        pick!(
            conn,
            st_num_geometries(scalar_accessor_functions::geom),
            "mpoint",
            i32
        ),
        2
    );
    assert_eq!(
        pick!(
            conn,
            st_num_geometries(scalar_accessor_functions::geom),
            "point2d",
            i32
        ),
        1
    );

    assert_eq!(
        pick!(
            conn,
            st_num_interior_ring(scalar_accessor_functions::geom),
            "poly",
            i32
        ),
        0
    );
    assert_eq!(
        pick!(
            conn,
            st_num_interior_ring(scalar_accessor_functions::geom),
            "poly_hole",
            i32
        ),
        1
    );

    assert_eq!(
        pick!(
            conn,
            st_num_interior_rings(scalar_accessor_functions::geom),
            "poly",
            i32
        ),
        0
    );
    assert_eq!(
        pick!(
            conn,
            st_num_interior_rings(scalar_accessor_functions::geom),
            "poly_hole",
            i32
        ),
        1
    );

    assert_eq!(
        pick!(
            conn,
            st_num_points(scalar_accessor_functions::geom),
            "line",
            i32
        ),
        3
    );
}

#[test]
fn accessors_coordinates() {
    let mut conn = initialize();

    // ST_M / ST_Z return double precision (f64).
    assert_eq!(
        pick!(conn, st_m(scalar_accessor_functions::geom), "pointm", f64),
        5.0
    );
    // Spec scenario: ST_Z for POINT Z(1 2 3) == 3.0.
    assert_eq!(
        pick!(conn, st_z(scalar_accessor_functions::geom), "point3d", f64),
        3.0
    );
}

#[test]
fn spec_scenario_point_3d_measurements() {
    // Spec scenario "Измерения точечной 3D-геометрии": POINT Z(1 2 3) ->
    // st_z() == 3, st_ndims() == 3, st_zmflag() == 2.
    let mut conn = initialize();
    assert_eq!(
        pick!(conn, st_z(scalar_accessor_functions::geom), "point3d", f64),
        3.0
    );
    assert_eq!(
        pick!(
            conn,
            st_ndims(scalar_accessor_functions::geom),
            "point3d",
            i16
        ),
        3
    );
    assert_eq!(
        pick!(
            conn,
            st_zmflag(scalar_accessor_functions::geom),
            "point3d",
            i16
        ),
        2
    );
}

#[test]
fn spec_scenario_polygon_type_text() {
    // Spec scenario "Тип геометрии как текст": POLYGON -> st_geometry_type() == "ST_Polygon".
    let mut conn = initialize();
    assert_eq!(
        pick!(
            conn,
            st_geometry_type(scalar_accessor_functions::geom),
            "poly",
            String
        ),
        "ST_Polygon"
    );
}

#[test]
fn nullable_module_returns_none_on_null_geom() {
    let mut conn = initialize();

    // NULL column through functions_nullable -> Option::None.
    let none = pick!(
        conn,
        functions_nullable::st_ndims(scalar_accessor_functions::nullable_geom),
        "point2d",
        Option<i16>
    );
    assert_eq!(none, None);

    // Same column where it is NOT NULL (point3d) -> Option::Some(3).
    let some = pick!(
        conn,
        functions_nullable::st_ndims(scalar_accessor_functions::nullable_geom),
        "point3d",
        Option<i16>
    );
    assert_eq!(some, Some(3));
}
