//! Per-site allocation attribution over a fixed EWKB workload (design D4).
//!
//! Plain main (no criterion): a profiling allocator skews timings, so
//! attribution runs here alone under `dhat::Profiler`. Fixed workload:
//! LineString / Polygon / MultiPolygon EWKB read + write into a fresh
//! `Vec<u8>` at n = 1 000, repeated 1 000 times, then process exit.
//!
//! Build with `cargo bench --features __bench_internals --bench alloc_dhat
//! --no-run` (cargo's `run` cannot select bench targets), then execute the
//! printed `target/release/deps/alloc_dhat-*` binary from a scratch
//! directory — the `dhat-heap.json` report lands in that process's cwd.
//! View it in the DHAT viewer (`dh_view.html`, no install):
//! <https://nnethercote.github.io/dh_view/dh_view.html>.
use std::hint::black_box;

use postgis_diesel::types::{LineString, MultiPolygon, Point, Polygon};
use postgis_diesel::write_to_read_from_sql::{ReadFromSql, WriteToSql};

mod common;

// dhat records heap usage only through its own global allocator.
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

/// Coordinate count of every workload geometry (normative attribution size).
const N: usize = 1_000;

/// Repetitions of the full read + write_fresh triple.
const ITERATIONS: usize = 1_000;

fn main() {
    // Profiler installed first so every workload allocation is attributed.
    let _profiler = dhat::Profiler::new_heap();

    let line = common::line_string(N);
    let polygon = common::polygon(N);
    let multi_polygon = common::multi_polygon(N);
    let line_bytes = common::ewkb_bytes(&line);
    let polygon_bytes = common::ewkb_bytes(&polygon);
    let multi_polygon_bytes = common::ewkb_bytes(&multi_polygon);

    for _ in 0..ITERATIONS {
        let read_line =
            LineString::<Point>::read_from_sql(&line_bytes).expect("read LineString EWKB");
        let mut line_out = Vec::new();
        read_line
            .write_to_sql(true, &mut line_out)
            .expect("write LineString EWKB");

        let read_polygon =
            Polygon::<Point>::read_from_sql(&polygon_bytes).expect("read Polygon EWKB");
        let mut polygon_out = Vec::new();
        read_polygon
            .write_to_sql(true, &mut polygon_out)
            .expect("write Polygon EWKB");

        let read_multi_polygon = MultiPolygon::<Point>::read_from_sql(&multi_polygon_bytes)
            .expect("read MultiPolygon EWKB");
        let mut multi_polygon_out = Vec::new();
        read_multi_polygon
            .write_to_sql(true, &mut multi_polygon_out)
            .expect("write MultiPolygon EWKB");

        black_box((
            read_line,
            line_out,
            read_polygon,
            polygon_out,
            read_multi_polygon,
            multi_polygon_out,
        ));
    }
}
