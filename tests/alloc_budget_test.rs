#![cfg(feature = "__bench_internals")]
//! Allocation-budget tests pinning the budget table: a counting
//! `#[global_allocator]` wrapping `System` asserts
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
//! `--test-threads=1`. No database engine access; inputs come from the
//! shared fixture module (`tests/fixtures/mod.rs`), the same physical file
//! the benches include.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::sync::{Mutex, MutexGuard, PoisonError};

use postgis_diesel::types::{LineString, Point, PointM, PointZ, PointZM, Polygon};
use postgis_diesel::write_to_read_from_sql::{ReadFromSql, WriteToSql};

#[path = "fixtures/mod.rs"]
mod fixtures;

use fixtures::{
    ewkb_bytes, geometry_collection, line_string, multi_point, multi_polygon, point, polygon,
    MULTI_POLYGON_COUNT, POLYGON_RINGS, SRID,
};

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
    let bytes = ewkb_bytes(value);
    measured(|| {
        black_box(T::read_from_sql(&bytes).unwrap());
    })
}

/// One data-driven row of the EWKB read budget table: a label, the
/// allocation budget and the measured decode. The rows mirror the
/// normative scenarios of the transform-performance contract ("EWKB
/// read performs no per-coordinate allocation"): decoding a composite
/// geometry allocates only the pre-reserved rings/points containers,
/// never one allocation per coordinate — the point count from the wire
/// header reserves each vector once.
struct ReadBudgetRow {
    /// Label used in the assertion message.
    label: &'static str,
    /// Upper bound on the allocations of the scenario.
    budget: usize,
    /// Builds the scenario fixture, decodes it once under the counting
    /// allocator and returns the allocation count.
    measure: fn() -> usize,
}

/// The budget table: one row per geometry type plus the scenario-sized
/// rows (LineString n = 1 000, Polygon with 4 rings) that pin the
/// no-per-coordinate-allocation budget at the normative scenario sizes,
/// not just at fixture sizes.
const READ_BUDGET_ROWS: &[ReadBudgetRow] = &[
    ReadBudgetRow {
        label: "Point",
        budget: 0,
        measure: || read_allocations(&Point::new(1.0, 2.0, SRID)),
    },
    ReadBudgetRow {
        label: "PointZ",
        budget: 0,
        measure: || read_allocations(&PointZ::new(1.0, 2.0, 3.0, SRID)),
    },
    ReadBudgetRow {
        label: "PointM",
        budget: 0,
        measure: || read_allocations(&PointM::new(1.0, 2.0, 3.0, SRID)),
    },
    ReadBudgetRow {
        label: "PointZM",
        budget: 0,
        measure: || read_allocations(&PointZM::new(1.0, 2.0, 3.0, 4.0, SRID)),
    },
    ReadBudgetRow {
        label: "LineString(5)",
        budget: 1,
        measure: || read_allocations(&line_string(5)),
    },
    ReadBudgetRow {
        label: "MultiPoint(5)",
        budget: 1,
        measure: || read_allocations(&multi_point(5)),
    },
    ReadBudgetRow {
        label: "Polygon(6 points, 2 rings)",
        budget: 1 + POLYGON_RINGS,
        measure: || read_allocations(&polygon(6)),
    },
    ReadBudgetRow {
        label: "MultiPolygon(20 points, 10 single-ring polygons)",
        budget: 11 + MULTI_POLYGON_COUNT,
        measure: || read_allocations(&multi_polygon(20)),
    },
    ReadBudgetRow {
        label: "LineString(1000)",
        budget: 1,
        measure: || read_allocations(&line_string(1_000)),
    },
    ReadBudgetRow {
        label: "Polygon(4 rings)",
        budget: 5,
        // 4 rings of 3 points each — beyond the 2-ring fixture above;
        // rings container + one points vector per ring, pre-reserved.
        measure: || {
            let mut poly = Polygon::with_capacity(SRID, 4);
            for _ in 0..4 {
                poly.add_ring_with_capacity(3);
                poly.add_points((1..=3).map(point)).unwrap();
            }
            read_allocations(&poly)
        },
    },
];

#[test]
fn read_allocations_fit_budget_table() {
    let _serial = lock_measurements();
    for row in READ_BUDGET_ROWS {
        let used = (row.measure)();
        assert!(
            used <= row.budget,
            "{} read allocated {}, budget {}",
            row.label,
            used,
            row.budget
        );
    }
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
// Streaming budgets pinned for improvement C (tasks 4.1-4.3): serialize
// <= 8 and deserialize <= 16 allocations for a single geometry at n = 1 000.
// The current implementation materializes a per-coordinate heap vector
// (measured 1009 / 1022 per `evidence/exp3-geojson.md`), so these tests are
// intentionally expected-RED until the streaming impl lands.
#[cfg(feature = "serde_geojson")]
mod geojson_budget {
    use super::*;

    const N: usize = 1_000;
    /// Streaming serialize budget for n = 1 000 (spec: no per-coordinate heap vectors).
    const SERIALIZE_BUDGET: usize = 8;
    /// Streaming deserialize budget for n = 1 000 (spec: no per-coordinate heap vectors).
    const DESERIALIZE_BUDGET: usize = 16;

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
            used <= SERIALIZE_BUDGET,
            "to_string allocated {}, budget {} (streaming target; current impl ~= 1009)",
            used,
            SERIALIZE_BUDGET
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
            used <= DESERIALIZE_BUDGET,
            "from_str allocated {}, budget {} (streaming target; current impl ~= 1022)",
            used,
            DESERIALIZE_BUDGET
        );
    }
}

// ------------------------------------------------------------- SQLite writes
/// Budgets for the SQLite bind path (`ToSql<Geometry, Sqlite>`): the emitted
/// EWKB blob must be produced with exactly one allocation whose capacity
/// equals the exact blob length, byte-identical to `write_to_sql(true, ..)`.
#[cfg(feature = "sqlite")]
mod sqlite_budget {
    use super::*;
    use diesel::connection::Connection;
    use diesel::query_dsl::RunQueryDsl;
    use diesel::serialize::ToSql as DieselToSql;
    use diesel::sqlite::Sqlite;
    use postgis_diesel::sql_types::Geometry;
    use postgis_diesel::types::{AnyPoint, GeometryContainer, MultiLineString};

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
        let mut conn =
            diesel::sqlite::SqliteConnection::establish(":memory:").expect("in-memory sqlite");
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

    #[test]
    fn sqlite_to_sql_single_alloc() {
        let _serial = lock_measurements();
        let value = GeometryContainer::LineString(line_string(N));
        // Warm the exact call under measurement (lazy allocator paths).
        for _ in 0..3 {
            sqlite_to_sql_once(&value);
        }
        let expected_len = ewkb_bytes(&value).len();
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
                let expected_len = ewkb_bytes(&value).len();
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
        one!("Polygon", polygon(200));
        one!("MultiLineString", multi_line_string(10, 100));
        one!("MultiPolygon", multi_polygon(1000));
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
                let expected = ewkb_bytes(&value);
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
        case!("Polygon", polygon(200));
        case!("MultiLineString", multi_line_string(10, 100));
        case!("MultiPolygon", multi_polygon(1000));
        case!("GeometryCollection", geometry_collection());
        case!(
            "GeometryContainer",
            GeometryContainer::LineString(line_string(N))
        );
    }
}
