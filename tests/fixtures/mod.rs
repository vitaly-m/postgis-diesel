//! Deterministic geometry fixtures shared by the allocation-budget tests
//! and the benches: a single module included into `tests/alloc_budget_test.rs`
//! and `benches/common/mod.rs` via `#[path]`, so fixture construction
//! exists exactly once.
//!
//! Coordinates are arithmetic `(x_i, y_i) = (i, 2i)` with 1-based `i`; EWKB
//! fixtures are produced with `write_to_sql` itself (its round-trip pair is
//! pinned by `src/write_to_read_from_sql.rs` unit tests). No new runtime
//! dependencies and no database access.
#![allow(dead_code)]

use postgis_diesel::types::{
    GeometryCollection, GeometryContainer, LineString, MultiPoint, MultiPolygon, Point, PointM,
    PointZ, PointZM, Polygon,
};

#[cfg(feature = "__bench_internals")]
use postgis_diesel::write_to_read_from_sql::WriteToSql;

/// SRID of every fixture (EWKB wire always carries it via `write_to_sql(true, ..)`).
pub const SRID: Option<u32> = Some(4326);

/// Normative coordinate sizes of the EWKB matrix.
pub const SIZES: [usize; 4] = [10, 1_000, 10_000, 100_000];

/// Number of rings of the Polygon fixture (1 exterior + 1 interior).
pub const POLYGON_RINGS: usize = 2;

/// Number of polygons of the MultiPolygon fixture (1 ring each).
pub const MULTI_POLYGON_COUNT: usize = 10;

pub fn point(i: usize) -> Point {
    Point::new(i as f64, (2 * i) as f64, SRID)
}

pub fn point_z(i: usize) -> PointZ {
    PointZ::new(i as f64, (2 * i) as f64, (3 * i) as f64, SRID)
}

pub fn point_m(i: usize) -> PointM {
    PointM::new(i as f64, (2 * i) as f64, (3 * i) as f64, SRID)
}

pub fn point_zm(i: usize) -> PointZM {
    PointZM::new(
        i as f64,
        (2 * i) as f64,
        (3 * i) as f64,
        (4 * i) as f64,
        SRID,
    )
}

pub fn line_string(n: usize) -> LineString<Point> {
    let mut line = LineString::with_capacity(SRID, n);
    line.add_points((1..=n).map(point)).unwrap();
    line
}

pub fn multi_point(n: usize) -> MultiPoint<Point> {
    let mut mp = MultiPoint::with_capacity(SRID, n);
    mp.add_points((1..=n).map(point));
    mp
}

/// Polygon with 2 rings; the `n` points are split across the rings
/// (exterior gets the extra point on odd `n`).
pub fn polygon(n: usize) -> Polygon<Point> {
    let mut poly = Polygon::with_capacity(SRID, POLYGON_RINGS);
    let first_ring = (n + 1) / POLYGON_RINGS;
    let mut points = (1..=n).map(point);
    poly.add_points(points.by_ref().take(first_ring)).unwrap();
    poly.add_ring_with_capacity(n - first_ring);
    poly.add_points(points).unwrap();
    poly
}

/// MultiPolygon with 10 single-ring polygons; the `n` points are distributed
/// evenly across the polygons (the first `n % 10` get the extra point).
pub fn multi_polygon(n: usize) -> MultiPolygon<Point> {
    let mut mp = MultiPolygon::with_capacity(SRID, MULTI_POLYGON_COUNT);
    let base = n / MULTI_POLYGON_COUNT;
    let remainder = n % MULTI_POLYGON_COUNT;
    let mut points = (1..=n).map(point);
    for index in 0..MULTI_POLYGON_COUNT {
        let ring_size = base + usize::from(index < remainder);
        mp.add_empty_polygon_with_capacity(ring_size);
        mp.add_points(points.by_ref().take(ring_size)).unwrap();
    }
    mp
}

/// Fixed GeometryCollection: Point + LineString + Polygon.
pub fn geometry_collection() -> GeometryCollection<Point> {
    let mut collection = GeometryCollection::new(SRID);
    collection
        .add_geometry(GeometryContainer::Point(point(1)))
        .add_geometry(GeometryContainer::LineString(line_string(3)))
        .add_geometry(GeometryContainer::Polygon(polygon(4)));
    collection
}

/// EWKB bytes of a fixture, produced via `write_to_sql` itself.
#[cfg(feature = "__bench_internals")]
pub fn ewkb_bytes<T: WriteToSql>(value: &T) -> Vec<u8> {
    let mut buffer = Vec::new();
    value
        .write_to_sql(true, &mut buffer)
        .expect("fixture EWKB serialization");
    buffer
}
