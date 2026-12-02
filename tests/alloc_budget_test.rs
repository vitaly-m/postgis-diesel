#![cfg(feature = "__bench_internals")]
//! Allocation-budget tests pinning the normative table of
//! `openspec/changes/add-transform-bench-harness/specs/transform-benchmarking/spec.md`
//! (design D3): a counting `#[global_allocator]` wrapping `System` asserts
//! heap-allocation calls per operation. Budgets are upper bounds pinned from
//! the current implementation — the suite is green on day one; the guard
//! value is future regressions.
//!
//! The counter is thread-local and every test additionally holds `TEST_LOCK`
//! for its whole length: cargo runs the tests of one binary on several
//! threads, and libtest itself (result reporting on worker threads, progress
//! output on the main thread) allocates outside any test body — only a
//! per-thread counter keeps a measurement clean of that, so the default
//! multi-threaded `cargo test` run is deterministic without
//! `--test-threads=1`. No database engine access; inputs are built inline
//! (tests/ never imports `benches/`, design D5).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::sync::{Mutex, MutexGuard, PoisonError};

use postgis_diesel::types::{
    LineString, MultiPoint, MultiPolygon, Point, PointM, PointZ, PointZM, Polygon,
};
use postgis_diesel::write_to_read_from_sql::{ReadFromSql, WriteToSql};

// Heap allocation calls requested from the allocator by the counting thread
// since its last reset. Thread-local so that allocations of other threads
// (libtest result reporting, progress output, other tests) can never pollute
// a measurement. Const-initialized `Cell`: no lazy init, no destructor, so
// it is safe to touch from inside the global allocator itself. (Plain
// comments: doc comments do not attach to a `thread_local!` invocation.)
thread_local! {
    static HEAP_ALLOCS: Cell<usize> = const { Cell::new(0) };
    // Largest allocation (in bytes) requested since the last reset. Tracked
    // so a test can pin `capacity == emitted length` for single-allocation
    // budgets. (Plain comment: doc comments do not attach inside
    // `thread_local!`.)
    static MAX_ALLOC_SIZE: Cell<usize> = const { Cell::new(0) };
}

/// Wraps `System` and counts every alloc/realloc/alloc_zeroed request.
struct CountingAlloc;

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        HEAP_ALLOCS.with(|c| c.set(c.get() + 1));
        MAX_ALLOC_SIZE.with(|m| m.set(m.get().max(layout.size())));
        System.alloc(layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        HEAP_ALLOCS.with(|c| c.set(c.get() + 1));
        MAX_ALLOC_SIZE.with(|m| m.set(m.get().max(new_size)));
        System.realloc(ptr, layout, new_size)
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        HEAP_ALLOCS.with(|c| c.set(c.get() + 1));
        MAX_ALLOC_SIZE.with(|m| m.set(m.get().max(layout.size())));
        System.alloc_zeroed(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

/// Serializes the tests of this file so they do not interleave fixture work:
/// each test holds this guard for its whole length, fixtures and warm-up
/// included. Poisoning is deliberately recovered: a failed assertion only
/// leaves the counters dirty, and every measured region resets them anyway.
static TEST_LOCK: Mutex<()> = Mutex::new(());

fn lock_measurements() -> MutexGuard<'static, ()> {
    TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Allocation statistics of one measured operation.
struct MeasureStats {
    allocations: usize,
    max_size: usize,
}

/// Runs `operation` with a freshly reset counter and returns the number of
/// heap allocation calls it made plus the largest requested size. Callers
/// warm up lazily-initialized code paths before invoking this so the numbers
/// are the operation alone.
fn measured_stats<F: FnMut()>(mut operation: F) -> MeasureStats {
    HEAP_ALLOCS.with(|c| c.set(0));
    MAX_ALLOC_SIZE.with(|m| m.set(0));
    operation();
    MeasureStats {
        allocations: HEAP_ALLOCS.with(|c| c.get()),
        max_size: MAX_ALLOC_SIZE.with(|m| m.get()),
    }
}

/// Runs `operation` with a freshly reset counter and returns the number of
/// heap allocation calls it made. Callers warm up lazily-initialized code
/// paths before invoking this so the count is the operation alone.
fn measured<F: FnMut()>(operation: F) -> usize {
    measured_stats(operation).allocations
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

/// Serialize `value` to EWKB, then decode it once under the counting
/// allocator and return the allocation count of that decode.
fn read_allocations<T>(value: &T) -> usize
where
    T: WriteToSql + ReadFromSql,
{
    let bytes = ewkb(value);
    measured(|| {
        black_box(T::read_from_sql(&bytes).unwrap());
    })
}

#[test]
fn read_point_allocations_fit_budget() {
    let _serial = lock_measurements();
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
    let _serial = lock_measurements();
    // Budget row: read LineString<P> (n) = 1 (one pre-reserved points Vec).
    let used = read_allocations(&line_string(5));
    assert!(used <= 1, "LineString read allocated {}, budget 1", used);
}

#[test]
fn read_multi_point_allocations_fit_budget() {
    let _serial = lock_measurements();
    // Budget row: read MultiPoint<P> (n) = 1 (one pre-reserved points Vec).
    let used = read_allocations(&multi_point(5));
    assert!(used <= 1, "MultiPoint read allocated {}, budget 1", used);
}

#[test]
fn read_polygon_allocations_fit_budget() {
    let _serial = lock_measurements();
    // Budget row: read Polygon<P> (n, r) = 1 + r (rings Vec + one points
    // Vec per ring, all pre-reserved from the header).
    const RINGS: usize = 2;
    let used = read_allocations(&polygon(3));
    assert!(
        used <= 1 + RINGS,
        "Polygon read allocated {}, budget {}",
        used,
        1 + RINGS
    );
}

#[test]
fn read_multi_polygon_allocations_fit_budget() {
    let _serial = lock_measurements();
    // Budget row: read MultiPolygon<P> (n, 10 polygons, r rings total) = 11 + r
    // (polygons Vec + per polygon a rings Vec + one points Vec per ring).
    const RINGS_TOTAL: usize = 10;
    let used = read_allocations(&multi_polygon(2));
    assert!(
        used <= 11 + RINGS_TOTAL,
        "MultiPolygon read allocated {}, budget {}",
        used,
        11 + RINGS_TOTAL
    );
}

#[test]
fn read_line_string_1000_allocations_fit_budget() {
    let _serial = lock_measurements();
    // Spec scenario `transform-performance/spec.md:41-44`: a LineString with
    // n = 1 000 decodes in <= 1 allocation (the points vector) — no
    // per-coordinate allocation even at the scenario size.
    let used = read_allocations(&line_string(1_000));
    assert!(
        used <= 1,
        "LineString(1000) read allocated {}, budget 1",
        used
    );
}

#[test]
fn read_polygon_k_rings_allocations_fit_budget() {
    let _serial = lock_measurements();
    // Spec scenario `transform-performance/spec.md:46-49`: a Polygon with k
    // rings decodes in <= k + 1 allocations (rings container + one points
    // vector per ring). k = 4 is beyond the 2-ring fixture above.
    const RINGS: usize = 4;
    let mut poly = Polygon::with_capacity(SRID, RINGS);
    for _ in 0..RINGS {
        poly.add_ring_with_capacity(3);
        poly.add_points((1..=3).map(point)).unwrap();
    }
    let used = read_allocations(&poly);
    assert!(
        used <= RINGS + 1,
        "Polygon(4 rings) read allocated {}, budget {}",
        used,
        RINGS + 1
    );
}

// ---------------------------------------------------------------- EWKB writes

#[test]
fn write_into_reserved_buffer_allocations_fit_budget() {
    let _serial = lock_measurements();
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
    let _serial = lock_measurements();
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
        let _serial = lock_measurements();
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
        let _serial = lock_measurements();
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

// ------------------------------------------------------------- SQLite writes
/// Budgets for the SQLite bind path (`ToSql<Geometry, Sqlite>`), improvement
/// B of `openspec/changes/optimize-transform-hot-paths`: the emitted EWKB
/// blob must be produced with exactly one allocation whose capacity equals
/// the exact blob length, byte-identical to `write_to_sql(true, ..)`.
#[cfg(feature = "sqlite")]
mod sqlite_budget {
    use super::*;
    use diesel::connection::Connection;
    use diesel::query_dsl::RunQueryDsl;
    use diesel::serialize::ToSql as DieselToSql;
    use diesel::sqlite::Sqlite;
    use postgis_diesel::sql_types::Geometry;
    use postgis_diesel::types::{
        AnyPoint, GeometryCollection, GeometryContainer, MultiLineString,
    };

    /// Coordinate count of the SQLite fixtures (normative scenario size).
    const N: usize = 1_000;

    /// Invokes `ToSql<Geometry, Sqlite>::to_sql` exactly once with a fresh
    /// diesel `Output` — the same call the sqlite bind collector makes
    /// (diesel 2.4 `SqliteBindCollector::push_bound_value`).
    fn sqlite_to_sql_once<T>(value: &T)
    where
        T: DieselToSql<Geometry, Sqlite>,
    {
        let mut metadata = ();
        let mut out = diesel::serialize::Output::new(
            diesel::sqlite::SqliteBindValue::from(Vec::new()),
            &mut metadata,
        );
        DieselToSql::<Geometry, Sqlite>::to_sql(value, &mut out).expect("sqlite to_sql");
    }

    #[derive(diesel::deserialize::QueryableByName)]
    struct BlobRow {
        #[diesel(sql_type = diesel::sql_types::Binary)]
        blob: Vec<u8>,
    }

    /// The bytes sqlite actually received for `value`: bind it as a
    /// `Geometry` parameter on an in-memory connection and echo it back.
    /// This is the blob `ToSql<Geometry, Sqlite>` emitted, via public API.
    fn sqlite_emitted_bytes<T>(value: T) -> Vec<u8>
    where
        T: DieselToSql<Geometry, Sqlite>,
    {
        let mut conn = diesel::sqlite::SqliteConnection::establish(":memory:")
            .expect("in-memory sqlite");
        let row: BlobRow = diesel::sql_query("SELECT ? AS blob")
            .bind::<Geometry, _>(value)
            .get_result(&mut conn)
            .expect("echo bound blob");
        row.blob
    }

    fn multi_line_string(lines: usize, points_per_line: usize) -> MultiLineString<Point> {
        let mut multiline = MultiLineString::new(SRID);
        for _ in 0..lines {
            multiline.add_line_with_cap(points_per_line);
            multiline
                .add_points((1..=points_per_line).map(point))
                .unwrap();
        }
        multiline
    }

    /// Mixed-dimension `AnyPoint` (2D/Z/M/ZM round robin).
    fn any_point(i: usize) -> AnyPoint {
        match i % 4 {
            0 => AnyPoint::Point(point(i)),
            1 => AnyPoint::PointZ(PointZ::new(i as f64, (2 * i) as f64, (3 * i) as f64, SRID)),
            2 => AnyPoint::PointM(PointM::new(i as f64, (2 * i) as f64, (3 * i) as f64, SRID)),
            _ => AnyPoint::PointZM(PointZM::new(
                i as f64,
                (2 * i) as f64,
                (3 * i) as f64,
                (4 * i) as f64,
                SRID,
            )),
        }
    }

    fn geometry_collection() -> GeometryCollection<Point> {
        let mut collection = GeometryCollection::new(SRID);
        collection.add_geometry(GeometryContainer::Point(point(1)));
        collection.add_geometry(GeometryContainer::LineString(line_string(10)));
        collection.add_geometry(GeometryContainer::Polygon(polygon(10)));
        collection
    }

    #[test]
    fn sqlite_to_sql_single_alloc() {
        let _serial = lock_measurements();
        let value = GeometryContainer::LineString(line_string(N));
        // Warm the exact call under measurement (lazy allocator paths).
        for _ in 0..3 {
            sqlite_to_sql_once(&value);
        }
        let expected_len = ewkb(&value).len();
        let stats = measured_stats(|| sqlite_to_sql_once(&value));
        assert_eq!(
            stats.allocations, 1,
            "ToSql<Geometry, Sqlite> must allocate exactly once \
             (pre-resized EWKB buffer), got {}",
            stats.allocations
        );
        assert_eq!(
            stats.max_size, expected_len,
            "the single allocation must be sized to the exact emitted blob length"
        );
    }

    #[test]
    fn sqlite_to_sql_single_alloc_all_types() {
        let _serial = lock_measurements();
        // The 12 types touched by improvement B: after pre-sizing, every
        // `ToSql<Geometry, Sqlite>` call is one allocation sized exactly to
        // the emitted blob.
        macro_rules! one {
            ($label:expr, $value:expr) => {{
                let value = $value;
                let expected_len = ewkb(&value).len();
                for _ in 0..3 {
                    sqlite_to_sql_once(&value);
                }
                let stats = measured_stats(|| sqlite_to_sql_once(&value));
                assert_eq!(
                    stats.allocations, 1,
                    "{}: expected 1 allocation, got {}",
                    $label, stats.allocations
                );
                assert_eq!(
                    stats.max_size, expected_len,
                    "{}: single allocation must equal the emitted length {}",
                    $label, expected_len
                );
            }};
        }
        one!("Point", point(1));
        one!("PointZ", PointZ::new(1.0, 2.0, 3.0, SRID));
        one!("PointM", PointM::new(1.0, 2.0, 3.0, SRID));
        one!("PointZM", PointZM::new(1.0, 2.0, 3.0, 4.0, SRID));
        one!("AnyPoint", any_point(3));
        one!("LineString", line_string(N));
        one!("MultiPoint", multi_point(N));
        one!("Polygon", polygon(100));
        one!("MultiLineString", multi_line_string(10, 100));
        one!("MultiPolygon", multi_polygon(100));
        one!("GeometryCollection", geometry_collection());
        one!(
            "GeometryContainer",
            GeometryContainer::LineString(line_string(N))
        );
    }

    #[test]
    fn sqlite_to_sql_bytes_match() {
        let _serial = lock_measurements();
        // Every type covered by `impl_to_sql_geometry!` and
        // `impl_point_to_sql_geometry!`.
        macro_rules! case {
            ($label:expr, $value:expr) => {{
                let value = $value;
                let expected = ewkb(&value);
                // Per-type pin: the advertised exact length equals the
                // written EWKB length (pre-sized buffer must be exact).
                assert_eq!(
                    value.ewkb_len(),
                    expected.len(),
                    "ewkb_len != written EWKB length for {}",
                    $label
                );
                assert_eq!(
                    sqlite_emitted_bytes(value),
                    expected,
                    "sqlite bind blob differs from write_to_sql(true, ..) for {}",
                    $label
                );
            }};
        }
        case!("Point", point(1));
        case!("PointZ", PointZ::new(1.0, 2.0, 3.0, SRID));
        case!("PointM", PointM::new(1.0, 2.0, 3.0, SRID));
        case!("PointZM", PointZM::new(1.0, 2.0, 3.0, 4.0, SRID));
        case!("AnyPoint", any_point(3));
        case!("LineString", line_string(N));
        case!("MultiPoint", multi_point(N));
        case!("Polygon", polygon(100));
        case!("MultiLineString", multi_line_string(10, 100));
        case!("MultiPolygon", multi_polygon(100));
        case!("GeometryCollection", geometry_collection());
        case!(
            "GeometryContainer",
            GeometryContainer::LineString(line_string(N))
        );
    }
}
