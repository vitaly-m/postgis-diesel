#![cfg(feature = "__bench_internals")]
//! Allocation-budget tests pinning the normative table of
//! `openspec/changes/add-transform-bench-harness/specs/transform-benchmarking/spec.md`
//! (design D3): a counting `#[global_allocator]` wrapping `System` asserts
//! heap-allocation calls per operation. Budgets are upper bounds pinned from
//! the current implementation — the suite is green on day one; the guard
//! value is future regressions.
//!
//! The counter is process-wide, so this file MUST run serialized:
//! `cargo test --features __bench_internals,serde_geojson --test alloc_budget_test -- --test-threads=1`.
//! No database engine access; inputs are built inline (tests/ never imports
//! `benches/`, design D5).

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

use postgis_diesel::types::{
    LineString, MultiPoint, MultiPolygon, Point, PointM, PointZ, PointZM, Polygon,
};
use postgis_diesel::write_to_read_from_sql::{ReadFromSql, WriteToSql};

/// Heap allocation calls requested from the allocator since the last reset.
static HEAP_ALLOCS: AtomicUsize = AtomicUsize::new(0);

/// Wraps `System` and counts every alloc/realloc/alloc_zeroed request.
struct CountingAlloc;

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        HEAP_ALLOCS.fetch_add(1, Ordering::Relaxed);
        System.alloc(layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        HEAP_ALLOCS.fetch_add(1, Ordering::Relaxed);
        System.realloc(ptr, layout, new_size)
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        HEAP_ALLOCS.fetch_add(1, Ordering::Relaxed);
        System.alloc_zeroed(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

/// Runs `operation` with a freshly reset counter and returns the number of
/// heap allocation calls it made. Callers warm up lazily-initialized code
/// paths before invoking this so the count is the operation alone.
fn measured<F: FnMut()>(mut operation: F) -> usize {
    HEAP_ALLOCS.store(0, Ordering::Relaxed);
    operation();
    HEAP_ALLOCS.load(Ordering::Relaxed)
}

/// SRID of every fixture (EWKB wire always carries it via `write_to_sql(true, ..)`).
const SRID: Option<u32> = Some(4326);

fn point(i: usize) -> Point {
    Point::new(i as f64, (2 * i) as f64, SRID)
}

fn line_string(n: usize) -> LineString<Point> {
    let mut line = LineString::with_capacity(SRID, n);
    line.add_points((1..=n).map(point)).unwrap();
    line
}

fn multi_point(n: usize) -> MultiPoint<Point> {
    let mut mp = MultiPoint::with_capacity(SRID, n);
    mp.add_points((1..=n).map(point));
    mp
}

/// Polygon with `rings = 2` rings, `points_per_ring` points each.
fn polygon(points_per_ring: usize) -> Polygon<Point> {
    let mut poly = Polygon::with_capacity(SRID, 2);
    poly.add_points((1..=points_per_ring).map(point)).unwrap();
    poly.add_ring_with_capacity(points_per_ring);
    poly.add_points((1..=points_per_ring).map(point)).unwrap();
    poly
}

/// MultiPolygon with 10 single-ring polygons, `points_per_polygon` each
/// (normative row shape: 10 polygons, `r = 10` rings total).
fn multi_polygon(points_per_polygon: usize) -> MultiPolygon<Point> {
    let mut mp = MultiPolygon::with_capacity(SRID, 10);
    for _ in 0..10 {
        mp.add_empty_polygon_with_capacity(points_per_polygon);
        mp.add_points((1..=points_per_polygon).map(point)).unwrap();
    }
    mp
}

/// EWKB bytes of a fixture, produced with `write_to_sql` itself (design D5).
fn ewkb<T: WriteToSql>(value: &T) -> Vec<u8> {
    let mut buffer = Vec::new();
    value
        .write_to_sql(true, &mut buffer)
        .expect("fixture EWKB serialization");
    buffer
}

/// `ceil(log2 x)` for `x >= 1` (bit width of `x - 1`).
fn ceil_log2(x: usize) -> usize {
    (usize::BITS - (x - 1).leading_zeros()) as usize
}

// ---------------------------------------------------------------- EWKB reads

#[test]
fn read_point_allocations_fit_budget() {
    // Budget row: read Point / PointZ / PointM / PointZM = 0 allocations.
    let point_bytes = ewkb(&Point::new(1.0, 2.0, SRID));
    let point_z_bytes = ewkb(&PointZ::new(1.0, 2.0, 3.0, SRID));
    let point_m_bytes = ewkb(&PointM::new(1.0, 2.0, 3.0, SRID));
    let point_zm_bytes = ewkb(&PointZM::new(1.0, 2.0, 3.0, 4.0, SRID));

    let used_point = measured(|| {
        black_box(Point::read_from_sql(&point_bytes).unwrap());
    });
    let used_point_z = measured(|| {
        black_box(PointZ::read_from_sql(&point_z_bytes).unwrap());
    });
    let used_point_m = measured(|| {
        black_box(PointM::read_from_sql(&point_m_bytes).unwrap());
    });
    let used_point_zm = measured(|| {
        black_box(PointZM::read_from_sql(&point_zm_bytes).unwrap());
    });

    assert_eq!(
        used_point, 0,
        "Point read allocated {}, budget 0",
        used_point
    );
    assert_eq!(
        used_point_z, 0,
        "PointZ read allocated {}, budget 0",
        used_point_z
    );
    assert_eq!(
        used_point_m, 0,
        "PointM read allocated {}, budget 0",
        used_point_m
    );
    assert_eq!(
        used_point_zm, 0,
        "PointZM read allocated {}, budget 0",
        used_point_zm
    );
}

#[test]
fn read_line_string_allocations_fit_budget() {
    // Budget row: read LineString<P> (n) = 1 (one pre-reserved points Vec).
    let bytes = ewkb(&line_string(5));
    let used = measured(|| {
        black_box(LineString::<Point>::read_from_sql(&bytes).unwrap());
    });
    assert!(used <= 1, "LineString read allocated {}, budget 1", used);
}

#[test]
fn read_multi_point_allocations_fit_budget() {
    // Budget row: read MultiPoint<P> (n) = 1 (one pre-reserved points Vec).
    let bytes = ewkb(&multi_point(5));
    let used = measured(|| {
        black_box(MultiPoint::<Point>::read_from_sql(&bytes).unwrap());
    });
    assert!(used <= 1, "MultiPoint read allocated {}, budget 1", used);
}

#[test]
fn read_polygon_allocations_fit_budget() {
    // Budget row: read Polygon<P> (n, r) = 1 + r (rings Vec + one points
    // Vec per ring, all pre-reserved from the header).
    const RINGS: usize = 2;
    let bytes = ewkb(&polygon(3));
    let used = measured(|| {
        black_box(Polygon::<Point>::read_from_sql(&bytes).unwrap());
    });
    assert!(
        used <= 1 + RINGS,
        "Polygon read allocated {}, budget {}",
        used,
        1 + RINGS
    );
}

#[test]
fn read_multi_polygon_allocations_fit_budget() {
    // Budget row: read MultiPolygon<P> (n, 10 polygons, r rings total) = 11 + r
    // (polygons Vec + per polygon a rings Vec + one points Vec per ring).
    const RINGS_TOTAL: usize = 10;
    let bytes = ewkb(&multi_polygon(2));
    let used = measured(|| {
        black_box(MultiPolygon::<Point>::read_from_sql(&bytes).unwrap());
    });
    assert!(
        used <= 11 + RINGS_TOTAL,
        "MultiPolygon read allocated {}, budget {}",
        used,
        11 + RINGS_TOTAL
    );
}

// ---------------------------------------------------------------- EWKB writes

#[test]
fn write_into_reserved_buffer_allocations_fit_budget() {
    // Budget row: write_to_sql into a buffer reserved to final size = 0.
    let line = line_string(5);
    let mut fresh = Vec::new();
    line.write_to_sql(true, &mut fresh).unwrap();
    let mut reserved = Vec::with_capacity(fresh.len());
    drop(fresh);
    let used = measured(|| {
        line.write_to_sql(true, &mut reserved).unwrap();
        black_box(&reserved);
    });
    assert_eq!(
        used, 0,
        "write into reserved buffer allocated {}, budget 0",
        used
    );
}

#[test]
fn write_into_fresh_vec_allocations_fit_budget() {
    // Budget row: write_to_sql into a fresh Vec<u8> = ceil(log2 L) + 1
    // (doubling growth of the byte buffer up to final length L).
    let line = line_string(5);
    let mut warm = Vec::new();
    line.write_to_sql(true, &mut warm).unwrap();
    let budget = ceil_log2(warm.len()) + 1;
    drop(warm);
    let used = measured(|| {
        let mut buffer = Vec::new();
        line.write_to_sql(true, &mut buffer).unwrap();
        assert!(!buffer.is_empty());
        black_box(&buffer);
    });
    assert!(
        used <= budget,
        "write into fresh Vec allocated {}, budget {} (ceil(log2 L) + 1)",
        used,
        budget
    );
}

// ------------------------------------------------------------------ GeoJSON

// GeoJSON rows for LineString<Point> at n = 1 000 (serde_geojson only).
// Caveat (report finding H2): the current implementation materializes a
// per-coordinate vector, so the exact counts are LINEAR in n — pinned here as
// measured constants; the normative assertion stays the linear bound 4n + 100
// (design D3: the linear shape is a report finding, not a hidden norm).
#[cfg(feature = "serde_geojson")]
mod geojson_budget {
    use super::*;

    const N: usize = 1_000;
    /// Normative linear bound of the spec table.
    const BUDGET: usize = 4 * N + 100;
    /// Exact allocation count of `serde_json::to_string` at n = 1 000,
    /// measured with this counting allocator (pin: regressions above it fail).
    const SERIALIZE_PIN: usize = 1_009;
    /// Exact allocation count of `serde_json::from_str` at n = 1 000,
    /// measured with this counting allocator (pin: regressions above it fail).
    const DESERIALIZE_PIN: usize = 1_022;

    #[test]
    fn geojson_serialize_line_string_allocations_fit_budget() {
        let line = line_string(N);
        // Warm up so lazily-initialized paths do not pollute the count.
        let warm = serde_json::to_string(&line).unwrap();
        assert!(!warm.is_empty());
        let used = measured(|| {
            black_box(serde_json::to_string(&line).unwrap());
        });
        assert!(
            used <= BUDGET,
            "to_string allocated {}, budget {}",
            used,
            BUDGET
        );
        assert!(
            used <= SERIALIZE_PIN,
            "to_string allocated {}, pinned exact count {}",
            used,
            SERIALIZE_PIN
        );
    }

    #[test]
    fn geojson_deserialize_line_string_allocations_fit_budget() {
        let line = line_string(N);
        let json = serde_json::to_string(&line).unwrap();
        let warm: LineString<Point> = serde_json::from_str(&json).unwrap();
        black_box(&warm);
        let used = measured(|| {
            black_box(serde_json::from_str::<LineString<Point>>(&json).unwrap());
        });
        assert!(
            used <= BUDGET,
            "from_str allocated {}, budget {}",
            used,
            BUDGET
        );
        assert!(
            used <= DESERIALIZE_PIN,
            "from_str allocated {}, pinned exact count {}",
            used,
            DESERIALIZE_PIN
        );
    }
}
