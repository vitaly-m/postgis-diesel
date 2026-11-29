//! GeoJSON serialize/deserialize criterion bench over the shared fixtures
//! (openspec/changes/add-transform-bench-harness/specs/transform-benchmarking/spec.md).
//!
//! Groups: `serialize/<geom>[/<n>]` (`serde_json::to_string`) and
//! `deserialize/<geom>[/<n>]` (`serde_json::from_str` over the pre-parsed
//! fixture string) — no database engine access.
use criterion::{black_box, criterion_group, criterion_main, Criterion};

mod common;

/// Normative coordinate sizes of the GeoJSON matrix (spec: 10 and 1 000).
const GEOJSON_SIZES: [usize; 2] = [10, 1_000];

/// Registers `serialize/<id>` (`to_string`) and `deserialize/<id>` (`from_str`
/// over the pre-parsed fixture) for one value.
fn bench_json_cell<T: serde::Serialize + serde::de::DeserializeOwned>(
    c: &mut Criterion,
    id: &str,
    value: &T,
) {
    let json = serde_json::to_string(value).expect("fixture GeoJSON serialization");

    let mut serialize = c.benchmark_group("serialize");
    serialize.bench_function(id, |b| {
        b.iter(|| black_box(serde_json::to_string(black_box(value)).unwrap()));
    });
    serialize.finish();

    let mut deserialize = c.benchmark_group("deserialize");
    deserialize.bench_function(id, |b| {
        b.iter(|| black_box(serde_json::from_str::<T>(black_box(&json)).unwrap()));
    });
    deserialize.finish();
}

fn geojson_matrix(c: &mut Criterion) {
    // Point row: fixed geometry, no coordinate sizes.
    bench_json_cell(c, "point", &common::point(1));

    // Composite rows at every GeoJSON coordinate size n.
    for &n in &GEOJSON_SIZES {
        bench_json_cell(c, &format!("linestring/{n}"), &common::line_string(n));
        bench_json_cell(c, &format!("multipoint/{n}"), &common::multi_point(n));
        bench_json_cell(c, &format!("polygon/{n}"), &common::polygon(n));
        bench_json_cell(c, &format!("multipolygon/{n}"), &common::multi_polygon(n));
    }
}

criterion_group!(benches, geojson_matrix);
criterion_main!(benches);
