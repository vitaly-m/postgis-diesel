//! In-process Diesel round-trip bench over `:memory:` SQLite
//! (openspec/changes/add-transform-bench-harness/specs/transform-benchmarking/spec.md).
//!
//! Groups: `insert/<n>` (bind + execute of a `LineString<Point>` fixture) and
//! `select/<n>` (load one row back through `FromSql`) for n ∈ {10, 1 000, 10 000}.
//! Setup asserts once per n that a loaded value equals the inserted value.
//! No server and no database file: every connection is `:memory:`.
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use diesel::{table, Insertable, Queryable};
use postgis_diesel::types::{LineString, Point};

mod common;

/// Coordinate sizes of the SQLite round-trip matrix (spec §In-process Diesel
/// round-trip benchmark — a subset of the EWKB `common::SIZES`).
const SQLITE_SIZES: [usize; 3] = [10, 1_000, 10_000];

table! {
    use postgis_diesel::sql_types::*;
    use diesel::sql_types::*;
    geom_bench (id) {
        id -> Int4,
        geom -> Geometry,
    }
}

#[derive(Insertable)]
#[diesel(table_name = geom_bench)]
struct NewGeom {
    geom: LineString<Point>,
}

#[derive(Queryable)]
struct BenchRow {
    _id: i32,
    geom: LineString<Point>,
}

/// Fresh in-memory database with the bench table created (spec: no file, no server).
fn establish_bench_db() -> SqliteConnection {
    let mut conn =
        SqliteConnection::establish(":memory:").expect("Error connecting to in-memory sqlite");
    diesel::sql_query(
        "CREATE TABLE geom_bench
(
    id                INTEGER PRIMARY KEY,
    geom              BLOB NOT NULL
)",
    )
    .execute(&mut conn)
    .expect("Error creating geom_bench table");
    conn
}

/// Registers `insert/<n>` and `select/<n>` for one fixture size, after
/// asserting on a dedicated connection that the round-trip preserves the value.
fn roundtrip_cell(c: &mut Criterion, n: usize) {
    let fixture = common::line_string(n);

    // Setup assertion (once per n): loaded value == inserted value.
    let mut check_conn = establish_bench_db();
    let row = NewGeom {
        geom: fixture.clone(),
    };
    diesel::insert_into(geom_bench::table)
        .values(&row)
        .execute(&mut check_conn)
        .expect("Error inserting setup row");
    let loaded: BenchRow = geom_bench::table
        .find(1)
        .get_result(&mut check_conn)
        .expect("Error loading setup row");
    assert_eq!(loaded.geom, fixture, "round-trip mismatch at n = {n}");

    // insert/<n>: bind + execute. Each iteration deletes the row again so the
    // timed path always inserts into a single-row-sized table.
    let mut insert_conn = establish_bench_db();
    let mut insert = c.benchmark_group("insert");
    insert.bench_function(format!("{n}"), |b| {
        b.iter(|| {
            let inserted = diesel::insert_into(geom_bench::table)
                .values(black_box(&row))
                .execute(&mut insert_conn)
                .expect("Error inserting bench row");
            diesel::sql_query("DELETE FROM geom_bench")
                .execute(&mut insert_conn)
                .expect("Error clearing geom_bench");
            black_box(inserted)
        });
    });
    insert.finish();

    // select/<n>: load the single prepared row back through `FromSql`.
    let mut select_conn = establish_bench_db();
    diesel::insert_into(geom_bench::table)
        .values(&row)
        .execute(&mut select_conn)
        .expect("Error inserting select fixture");
    let mut select = c.benchmark_group("select");
    select.bench_function(format!("{n}"), |b| {
        b.iter(|| {
            let loaded: BenchRow = geom_bench::table
                .find(black_box(1))
                .get_result(&mut select_conn)
                .expect("Error loading bench row");
            black_box(loaded)
        });
    });
    select.finish();
}

fn sqlite_roundtrip_matrix(c: &mut Criterion) {
    for &n in &SQLITE_SIZES {
        roundtrip_cell(c, n);
    }
}

criterion_group!(benches, sqlite_roundtrip_matrix);
criterion_main!(benches);
