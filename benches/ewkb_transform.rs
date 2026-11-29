//! EWKB read/write criterion bench over the normative matrix
//! (openspec/changes/add-transform-bench-harness/specs/transform-benchmarking/spec.md).
//!
//! Groups: `read/<geom>[/<n>]`, `write_fresh/<geom>[/<n>]`,
//! `write_preserved/<geom>[/<n>]` — no database engine access.
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use postgis_diesel::write_to_read_from_sql::{ReadFromSql, WriteToSql};

mod common;
use common::{ewkb_bytes, SIZES};

/// Registers `read/<id>`, `write_fresh/<id>`, `write_preserved/<id>` for one fixture.
fn bench_matrix_cell<T: ReadFromSql + WriteToSql>(c: &mut Criterion, id: &str, value: &T) {
    let bytes = ewkb_bytes(value);

    let mut read = c.benchmark_group("read");
    read.bench_function(id, |b| {
        b.iter(|| black_box(T::read_from_sql(black_box(&bytes)).unwrap()));
    });
    read.finish();

    let mut fresh = c.benchmark_group("write_fresh");
    fresh.bench_function(id, |b| {
        b.iter(|| {
            let mut out: Vec<u8> = Vec::new();
            value.write_to_sql(true, &mut out).unwrap();
            black_box(out);
        });
    });
    fresh.finish();

    let mut preserved = c.benchmark_group("write_preserved");
    preserved.bench_function(id, |b| {
        let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
        b.iter(|| {
            out.clear();
            value.write_to_sql(true, &mut out).unwrap();
            black_box(out.len());
        });
    });
    preserved.finish();
}

fn ewkb_matrix(c: &mut Criterion) {
    // Point rows: read, write (fresh + preserved), no coordinate sizes.
    bench_matrix_cell(c, "point", &common::point(1));
    bench_matrix_cell(c, "pointz", &common::point_z(1));
    bench_matrix_cell(c, "pointm", &common::point_m(1));
    bench_matrix_cell(c, "pointzm", &common::point_zm(1));

    // Composite rows at every normative coordinate size n.
    for &n in &SIZES {
        bench_matrix_cell(c, &format!("linestring/{n}"), &common::line_string(n));
        bench_matrix_cell(c, &format!("multipoint/{n}"), &common::multi_point(n));
        bench_matrix_cell(c, &format!("polygon/{n}"), &common::polygon(n));
        bench_matrix_cell(c, &format!("multipolygon/{n}"), &common::multi_polygon(n));
    }

    // GeometryCollection row: fixed composition, no coordinate sizes.
    bench_matrix_cell(c, "geometry_collection", &common::geometry_collection());
}

criterion_group!(benches, ewkb_matrix);
criterion_main!(benches);
