//! Compile-time backward-compatibility gate for the legacy (pre-change) API.
//! Pins, for every legacy declaration: the public path in both modules, the
//! accepted argument SQL types, the `GeoType` generic where present, and the
//! exact return SQL type (`T` / `Nullable<T>`). No database required.
#![cfg(feature = "postgres")]

use diesel::dsl::sql;
use diesel::expression::Expression;
use diesel::sql_types::{Bool, Double, Integer, Nullable, Text};
use postgis_diesel::sql_types::{Geography, Geometry};

fn ret_sql_type<E: Expression<SqlType = T>, T>(_e: E) {}

#[allow(dead_code)]
fn g() -> impl Expression<SqlType = Geometry> {
    sql::<Geometry>("geom")
}
#[allow(dead_code)]
fn geog() -> impl Expression<SqlType = Geography> {
    sql::<Geography>("geog")
}
#[allow(dead_code)]
fn ng() -> impl Expression<SqlType = Nullable<Geometry>> {
    sql::<Nullable<Geometry>>("geom")
}
#[allow(dead_code)]
fn ngeog() -> impl Expression<SqlType = Nullable<Geography>> {
    sql::<Nullable<Geography>>("geog")
}
#[allow(dead_code)]
fn nt() -> impl Expression<SqlType = Nullable<Text>> {
    sql::<Nullable<Text>>("txt")
}

#[test]
fn legacy_functions_strict_signatures() {
    use postgis_diesel::functions as f;
    ret_sql_type::<_, Bool>(f::st_3d_intersects(g(), g()));
    ret_sql_type::<_, Geometry>(f::st_buffer(g(), 1.0, ""));
    ret_sql_type::<_, Geography>(f::st_buffer(geog(), 1.0, ""));
    ret_sql_type::<_, Bool>(f::st_contains(g(), g()));
    ret_sql_type::<_, Bool>(f::st_contains_properly(g(), g()));
    ret_sql_type::<_, Bool>(f::st_covered_by(g(), g()));
    ret_sql_type::<_, Bool>(f::st_covered_by(geog(), geog()));
    ret_sql_type::<_, Bool>(f::st_covers(g(), g()));
    ret_sql_type::<_, Bool>(f::st_covers(geog(), geog()));
    ret_sql_type::<_, Bool>(f::st_crosses(g(), g()));
    ret_sql_type::<_, Bool>(f::st_d_within(g(), g(), 1.0));
    ret_sql_type::<_, Bool>(f::st_d_within(geog(), geog(), 1.0));
    ret_sql_type::<_, Bool>(f::st_disjoint(g(), g()));
    ret_sql_type::<_, Bool>(f::st_equals(g(), g()));
    ret_sql_type::<_, Bool>(f::st_intersects(g(), g()));
    ret_sql_type::<_, Bool>(f::st_intersects(geog(), geog()));
    ret_sql_type::<_, Integer>(f::st_line_crossing_direction(g(), g()));
    ret_sql_type::<_, Bool>(f::st_ordering_equals(g(), g()));
    ret_sql_type::<_, Bool>(f::st_overlaps(g(), g()));
    ret_sql_type::<_, Text>(f::st_relate(g(), g()));
    ret_sql_type::<_, Text>(f::st_relate_bnr(g(), g(), 0));
    ret_sql_type::<_, Bool>(f::st_relate_check(g(), g(), "T*F**F***"));
    ret_sql_type::<_, Bool>(f::st_relate_match("TT", "T*"));
    ret_sql_type::<_, Geometry>(f::st_segmentize(g(), 1.0));
    ret_sql_type::<_, Geography>(f::st_segmentize(geog(), 1.0));
    ret_sql_type::<_, Geometry>(f::st_subdivide(g(), 100, 1.0));
    ret_sql_type::<_, Bool>(f::st_touches(g(), g()));
    ret_sql_type::<_, Bool>(f::st_within(g(), g()));
    ret_sql_type::<_, Double>(f::st_x(g()));
    ret_sql_type::<_, Double>(f::st_y(g()));
}

#[test]
fn legacy_functions_nullable_signatures() {
    use postgis_diesel::functions_nullable as n;
    ret_sql_type::<_, Nullable<Bool>>(n::st_3d_intersects(ng(), ng()));
    ret_sql_type::<_, Nullable<Geometry>>(n::st_buffer(ng(), 1.0, ""));
    ret_sql_type::<_, Nullable<Geography>>(n::st_buffer(ngeog(), 1.0, ""));
    ret_sql_type::<_, Nullable<Bool>>(n::st_contains(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_contains_properly(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_covered_by::<Geometry, _, _>(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_covered_by::<Geography, _, _>(ngeog(), ngeog()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_covers::<Geometry, _, _>(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_covers::<Geography, _, _>(ngeog(), ngeog()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_crosses(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_d_within::<Geometry, _, _, _>(ng(), ng(), 1.0));
    ret_sql_type::<_, Nullable<Bool>>(n::st_d_within::<Geography, _, _, _>(ngeog(), ngeog(), 1.0));
    ret_sql_type::<_, Nullable<Bool>>(n::st_disjoint(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_equals(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_intersects::<Geometry, _, _>(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_intersects::<Geography, _, _>(ngeog(), ngeog()));
    ret_sql_type::<_, Nullable<Integer>>(n::st_line_crossing_direction(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_ordering_equals(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_overlaps(ng(), ng()));
    ret_sql_type::<_, Nullable<Text>>(n::st_relate(ng(), ng()));
    ret_sql_type::<_, Nullable<Text>>(n::st_relate_bnr(ng(), ng(), 0));
    ret_sql_type::<_, Nullable<Bool>>(n::st_relate_check(ng(), ng(), "T*F**F***"));
    ret_sql_type::<_, Nullable<Bool>>(n::st_relate_match(nt(), nt()));
    ret_sql_type::<_, Nullable<Geometry>>(n::st_segmentize::<Geometry, _, _>(ng(), 1.0));
    ret_sql_type::<_, Nullable<Geometry>>(n::st_subdivide::<Geometry, _, _, _>(ng(), 100, 1.0));
    ret_sql_type::<_, Nullable<Bool>>(n::st_touches(ng(), ng()));
    ret_sql_type::<_, Nullable<Bool>>(n::st_within(ng(), ng()));
    ret_sql_type::<_, Nullable<Double>>(n::st_x(ng()));
    ret_sql_type::<_, Nullable<Double>>(n::st_y(ng()));

    // The crate's own Rust geometry types and Option bindings are accepted
    // (master tests passed them directly and via into_sql()).
    use postgis_diesel::types::Point;
    let p: Option<Point> = None;
    let _ = n::st_contains(Point::new(1.0, 2.0, None), p);
    let _ = n::st_covers::<Geometry, _, _>(p, Point::new(1.0, 2.0, None));
    let _ = n::st_relate_match(Some("TT"), Some("T*"));
}
