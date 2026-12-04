#![cfg(feature = "__bench_internals")]
//! Characterization tests pinning
//! `openspec/changes/optimize-transform-hot-paths/specs/transform-performance/spec.md:23-35`
//! ("EWKB read preserves values and error kinds after acceleration").
//!
//! Decode matrix: 2D/Z/M/ZM points inside `LineString`, `MultiPoint`,
//! `Polygon`, `MultiLineString`, `MultiPolygon` and `GeometryCollection`,
//! decoded little-endian and big-endian, asserted equal to the fixture
//! values (SRID and dimension flags included). Truncation strictly inside
//! any coordinate field must keep returning
//! `std::io::ErrorKind::UnexpectedEof` for every composite type.
//!
//! The EWKB bytes are produced by an independent, test-local encoder
//! (fixture bytes), cross-checked against the crate writer on the LE side
//! (`encoder == write_to_sql(true, ..)`), so the decoder is tested against
//! wire bytes derived from the pinned format knowledge rather than from
//! itself. The matrix must be GREEN before improvement A (tasks 3.3–3.8)
//! and stay GREEN after it.

use std::io::ErrorKind;

use postgis_diesel::types::{
    GeometryCollection, GeometryContainer, LineString, MultiLineString, MultiPoint, MultiPolygon,
    Point, PointM, PointT, PointZ, PointZM, Polygon,
};
use postgis_diesel::write_to_read_from_sql::{ReadFromSql, WriteToSql};

/// SRID carried by every fixture (written via `write_to_sql(true, ..)`).
const SRID: Option<u32> = Some(4326);

// EWKB wire constants, re-declared here on purpose: `crate::ewkb` and
// `points::Dimension` are private, and the fixture encoder must be pinned
// to the format, not to internal names.
const LE_BYTE: u8 = 1;
const BE_BYTE: u8 = 0;
const SRID_FLAG: u32 = 0x2000_0000;
const Z_FLAG: u32 = 0x8000_0000;
const M_FLAG: u32 = 0x4000_0000;
const TYPE_POINT: u32 = 1;
const TYPE_LINE_STRING: u32 = 2;
const TYPE_POLYGON: u32 = 3;
const TYPE_MULTI_POINT: u32 = 4;
const TYPE_MULTI_LINE_STRING: u32 = 5;
const TYPE_MULTI_POLYGON: u32 = 6;
const TYPE_GEOMETRY_COLLECTION: u32 = 7;

// Fixture shapes shared by the value builders and the byte encoder.
const LS_POINTS: usize = 3;
const MP_POINTS: usize = 4;
const POLY_RINGS: usize = 2;
const POLY_RING_POINTS: usize = 3;
const MLS_LINES: usize = 2;
const MLS_LINE_POINTS: usize = 3;
const MPOLY_POLYGONS: usize = 2;
const MPOLY_POLY_POINTS: usize = 3; // each polygon: a single ring
const GC_LINE_POINTS: usize = 2;
const GC_POLY_RINGS: usize = 2;
const GC_POLY_RING_POINTS: usize = 2;

/// One concrete point dimension of the matrix: knows which wire flags/fields
/// that dimension has. The fixture value itself is built uniformly through
/// `PointT::new_point`, which enforces each type's z/m acceptance rules.
trait FixturePoint: PointT {
    const LABEL: &'static str;
    const HAS_Z: bool;
    const HAS_M: bool;

    fn fixture(i: usize) -> Self {
        Self::new_point(
            i as f64,
            (2 * i) as f64,
            SRID,
            if Self::HAS_Z {
                Some((3 * i) as f64)
            } else {
                None
            },
            if Self::HAS_M {
                Some((4 * i) as f64)
            } else {
                None
            },
        )
        .expect("fixture coordinates must match the point dimension")
    }

    fn dim_flags() -> u32 {
        (if Self::HAS_Z { Z_FLAG } else { 0 }) | (if Self::HAS_M { M_FLAG } else { 0 })
    }
}

impl FixturePoint for Point {
    const LABEL: &'static str = "Point";
    const HAS_Z: bool = false;
    const HAS_M: bool = false;
}

impl FixturePoint for PointZ {
    const LABEL: &'static str = "PointZ";
    const HAS_Z: bool = true;
    const HAS_M: bool = false;
}

impl FixturePoint for PointM {
    const LABEL: &'static str = "PointM";
    const HAS_Z: bool = false;
    const HAS_M: bool = true;
}

impl FixturePoint for PointZM {
    const LABEL: &'static str = "PointZM";
    const HAS_Z: bool = true;
    const HAS_M: bool = true;
}

/// Independently hand-written EWKB encoder (the fixture side).
struct Fixture {
    bytes: Vec<u8>,
    /// Byte spans `[start, end)` of every 8-byte coordinate in `bytes`.
    coord_spans: Vec<(usize, usize)>,
}

struct Enc {
    be: bool,
    out: Vec<u8>,
    coord_spans: Vec<(usize, usize)>,
}

impl Enc {
    fn new(be: bool) -> Self {
        Self {
            be,
            out: Vec::new(),
            coord_spans: Vec::new(),
        }
    }

    fn u32(&mut self, value: u32) {
        let bytes = if self.be {
            value.to_be_bytes()
        } else {
            value.to_le_bytes()
        };
        self.out.extend_from_slice(&bytes);
    }

    fn f64(&mut self, value: f64) {
        let start = self.out.len();
        let bytes = if self.be {
            value.to_be_bytes()
        } else {
            value.to_le_bytes()
        };
        self.out.extend_from_slice(&bytes);
        self.coord_spans.push((start, self.out.len()));
    }

    /// Endianness byte, type word and the SRID word when present. Child
    /// geometries are serialized without SRID (`write_to_sql(false, ..)`).
    fn header(&mut self, geometry_type: u32, srid: Option<u32>) {
        self.out.push(if self.be { BE_BYTE } else { LE_BYTE });
        match srid {
            Some(srid) => {
                self.u32(geometry_type | SRID_FLAG);
                self.u32(srid);
            }
            None => self.u32(geometry_type),
        }
    }

    /// Coordinate payload of the given fixture point.
    fn point<P: PointT>(&mut self, point: &P) {
        self.f64(point.get_x());
        self.f64(point.get_y());
        if let Some(z) = point.get_z() {
            self.f64(z);
        }
        if let Some(m) = point.get_m() {
            self.f64(m);
        }
    }

    fn ring<P: FixturePoint>(&mut self, points: usize) {
        self.u32(points as u32);
        for i in 1..=points {
            let point = P::fixture(i);
            self.point(&point);
        }
    }

    fn finish(self) -> Fixture {
        Fixture {
            bytes: self.out,
            coord_spans: self.coord_spans,
        }
    }
}

fn encode_line_string<P: FixturePoint>(be: bool) -> Fixture {
    let mut enc = Enc::new(be);
    enc.header(TYPE_LINE_STRING | P::dim_flags(), SRID);
    enc.ring::<P>(LS_POINTS);
    enc.finish()
}

fn encode_multi_point<P: FixturePoint>(be: bool) -> Fixture {
    let mut enc = Enc::new(be);
    enc.header(TYPE_MULTI_POINT | P::dim_flags(), SRID);
    enc.u32(MP_POINTS as u32);
    for i in 1..=MP_POINTS {
        enc.header(TYPE_POINT | P::dim_flags(), None);
        let point = P::fixture(i);
        enc.point(&point);
    }
    enc.finish()
}

fn encode_polygon<P: FixturePoint>(be: bool) -> Fixture {
    let mut enc = Enc::new(be);
    enc.header(TYPE_POLYGON | P::dim_flags(), SRID);
    enc.u32(POLY_RINGS as u32);
    for _ in 0..POLY_RINGS {
        enc.ring::<P>(POLY_RING_POINTS);
    }
    enc.finish()
}

fn encode_multi_line_string<P: FixturePoint>(be: bool) -> Fixture {
    let mut enc = Enc::new(be);
    enc.header(TYPE_MULTI_LINE_STRING | P::dim_flags(), SRID);
    enc.u32(MLS_LINES as u32);
    for _ in 0..MLS_LINES {
        enc.header(TYPE_LINE_STRING | P::dim_flags(), None);
        enc.ring::<P>(MLS_LINE_POINTS);
    }
    enc.finish()
}

fn encode_multi_polygon<P: FixturePoint>(be: bool) -> Fixture {
    let mut enc = Enc::new(be);
    enc.header(TYPE_MULTI_POLYGON | P::dim_flags(), SRID);
    enc.u32(MPOLY_POLYGONS as u32);
    for _ in 0..MPOLY_POLYGONS {
        enc.header(TYPE_POLYGON | P::dim_flags(), None);
        enc.u32(1); // single ring per polygon
        enc.ring::<P>(MPOLY_POLY_POINTS);
    }
    enc.finish()
}

fn encode_geometry_collection<P: FixturePoint>(be: bool) -> Fixture {
    let mut enc = Enc::new(be);
    enc.header(TYPE_GEOMETRY_COLLECTION | P::dim_flags(), SRID);
    enc.u32(3);
    // Member 1: a Point.
    enc.header(TYPE_POINT | P::dim_flags(), None);
    let point = P::fixture(1);
    enc.point(&point);
    // Member 2: a LineString.
    enc.header(TYPE_LINE_STRING | P::dim_flags(), None);
    enc.ring::<P>(GC_LINE_POINTS);
    // Member 3: a Polygon.
    enc.header(TYPE_POLYGON | P::dim_flags(), None);
    enc.u32(GC_POLY_RINGS as u32);
    for _ in 0..GC_POLY_RINGS {
        enc.ring::<P>(GC_POLY_RING_POINTS);
    }
    enc.finish()
}

// ---------------------------------------------------------------- value side

fn ls_fixture<P: FixturePoint>() -> LineString<P> {
    let mut line = LineString::with_capacity(SRID, LS_POINTS);
    for i in 1..=LS_POINTS {
        line.add_point(P::fixture(i)).unwrap();
    }
    line
}

fn mp_fixture<P: FixturePoint>() -> MultiPoint<P> {
    let mut multi = MultiPoint::with_capacity(SRID, MP_POINTS);
    for i in 1..=MP_POINTS {
        multi.add_point(P::fixture(i));
    }
    multi
}

fn poly_fixture<P: FixturePoint>() -> Polygon<P> {
    let mut poly = Polygon::with_capacity(SRID, POLY_RINGS);
    for _ in 0..POLY_RINGS {
        poly.add_ring_with_capacity(POLY_RING_POINTS);
        for i in 1..=POLY_RING_POINTS {
            poly.add_point(P::fixture(i)).unwrap();
        }
    }
    poly
}

fn mls_fixture<P: FixturePoint>() -> MultiLineString<P> {
    let mut multi = MultiLineString::with_capacity(SRID, MLS_LINES);
    for _ in 0..MLS_LINES {
        multi.add_line_with_cap(MLS_LINE_POINTS);
        for i in 1..=MLS_LINE_POINTS {
            multi.add_point(P::fixture(i)).unwrap();
        }
    }
    multi
}

fn mpoly_fixture<P: FixturePoint>() -> MultiPolygon<P> {
    let mut multi = MultiPolygon::with_capacity(SRID, MPOLY_POLYGONS);
    for _ in 0..MPOLY_POLYGONS {
        multi.add_empty_polygon_with_capacity(MPOLY_POLY_POINTS);
        for i in 1..=MPOLY_POLY_POINTS {
            multi.add_point(P::fixture(i)).unwrap();
        }
    }
    multi
}

fn gc_fixture<P: FixturePoint>() -> GeometryCollection<P> {
    let mut collection = GeometryCollection::new(SRID);
    collection.add_geometry(GeometryContainer::Point(P::fixture(1)));
    let mut line = LineString::with_capacity(SRID, GC_LINE_POINTS);
    for i in 1..=GC_LINE_POINTS {
        line.add_point(P::fixture(i)).unwrap();
    }
    collection.add_geometry(GeometryContainer::LineString(line));
    let mut poly = Polygon::with_capacity(SRID, GC_POLY_RINGS);
    for _ in 0..GC_POLY_RINGS {
        poly.add_ring_with_capacity(GC_POLY_RING_POINTS);
        for i in 1..=GC_POLY_RING_POINTS {
            poly.add_point(P::fixture(i)).unwrap();
        }
    }
    collection.add_geometry(GeometryContainer::Polygon(poly));
    collection
}

// ------------------------------------------------------------------ matrix

/// One matrix cell: LE fixture must equal the crate writer byte-for-byte,
/// LE and BE fixtures must decode back to the fixture value, and every
/// truncation strictly inside a coordinate must yield `UnexpectedEof`.
fn matrix<T>(label: &str, expected: T, encode: fn(bool) -> Fixture)
where
    T: ReadFromSql + WriteToSql + PartialEq + core::fmt::Debug,
{
    let le = encode(false);
    let mut written = Vec::new();
    expected
        .write_to_sql(true, &mut written)
        .expect("fixture EWKB serialization");
    assert_eq!(
        le.bytes, written,
        "[{}] hand-encoded LE bytes differ from write_to_sql(true, ..)",
        label
    );
    let decoded_le = match T::read_from_sql(&le.bytes) {
        Ok(value) => value,
        Err(error) => panic!("[{}/LE] decode failed: {}", label, error),
    };
    assert_eq!(
        decoded_le, expected,
        "[{}/LE] decoded value differs from the fixture",
        label
    );

    let be = encode(true);
    let decoded_be = match T::read_from_sql(&be.bytes) {
        Ok(value) => value,
        Err(error) => panic!("[{}/BE] decode failed: {}", label, error),
    };
    assert_eq!(
        decoded_be, expected,
        "[{}/BE] decoded value differs from the fixture",
        label
    );

    truncations::<T>(label, "LE", &le);
    truncations::<T>(label, "BE", &be);
}

/// Truncating the buffer strictly inside any coordinate field keeps
/// surfacing `ErrorKind::UnexpectedEof` (spec `:32-35`).
fn truncations<T: ReadFromSql>(label: &str, endian: &str, fixture: &Fixture) {
    for &(start, end) in &fixture.coord_spans {
        for cut in (start + 1)..end {
            let error = T::read_from_sql(&fixture.bytes[..cut]).err_or_panic(
                label,
                endian,
                cut,
                format!("{}..{}", start, end),
            );
            assert_eq!(
                error.kind(),
                ErrorKind::UnexpectedEof,
                "[{}/{}] truncation at offset {} inside coordinate span {}..{}",
                label,
                endian,
                cut,
                start,
                end
            );
        }
    }
}

/// Helper so the failure message names the geometry, endianness and offset.
trait ErrOrPanic {
    fn err_or_panic(self, label: &str, endian: &str, cut: usize, span: String) -> std::io::Error;
}
impl<T> ErrOrPanic for Result<T, std::io::Error> {
    fn err_or_panic(self, label: &str, endian: &str, cut: usize, span: String) -> std::io::Error {
        match self {
            Err(error) => error,
            Ok(_) => panic!(
                "[{}/{}] truncated buffer (cut at {}, coordinate span {}) decoded Ok",
                label, endian, cut, span
            ),
        }
    }
}

macro_rules! dim_matrix {
    ($label_fmt:expr, $build:ident, $encode:ident) => {
        matrix(
            &format!($label_fmt, Point::LABEL),
            $build::<Point>(),
            $encode::<Point>,
        );
        matrix(
            &format!($label_fmt, PointZ::LABEL),
            $build::<PointZ>(),
            $encode::<PointZ>,
        );
        matrix(
            &format!($label_fmt, PointM::LABEL),
            $build::<PointM>(),
            $encode::<PointM>,
        );
        matrix(
            &format!($label_fmt, PointZM::LABEL),
            $build::<PointZM>(),
            $encode::<PointZM>,
        );
    };
}

#[test]
fn decode_matrix_linestring() {
    dim_matrix!("LineString<{}>", ls_fixture, encode_line_string);
}

#[test]
fn decode_matrix_multipoint() {
    dim_matrix!("MultiPoint<{}>", mp_fixture, encode_multi_point);
}

#[test]
fn decode_matrix_polygon() {
    dim_matrix!("Polygon<{}>", poly_fixture, encode_polygon);
}

#[test]
fn decode_matrix_multilinestring() {
    dim_matrix!("MultiLineString<{}>", mls_fixture, encode_multi_line_string);
}

#[test]
fn decode_matrix_multipolygon() {
    dim_matrix!("MultiPolygon<{}>", mpoly_fixture, encode_multi_polygon);
}

#[test]
fn decode_matrix_geometrycollection() {
    dim_matrix!(
        "GeometryCollection<{}>",
        gc_fixture,
        encode_geometry_collection
    );
}

// --------------------------------------------------- scalar point parity

/// Scalar point parity: Point/PointZ/PointM/PointZM, LE and BE, with and
/// without SRID. LE fixtures come from `write_to_sql(true, ..)`; BE fixtures
/// are hand-encoded (independent of the crate writer).
#[test]
fn decode_scalar_point_parity() {
    const SCRID: u32 = 4326;

    fn scalar_fixture<P: FixturePoint>(srid: Option<u32>) -> P {
        P::new_point(
            1.5,
            2.5,
            srid,
            if P::HAS_Z { Some(3.5) } else { None },
            if P::HAS_M { Some(4.5) } else { None },
        )
        .expect("scalar fixture coordinates must match the point dimension")
    }

    fn check<P: FixturePoint + ReadFromSql + WriteToSql + PartialEq + core::fmt::Debug>(
        label: &str,
    ) {
        for srid in [Some(SCRID), None] {
            let expected = scalar_fixture::<P>(srid);

            // LE: fixture is exactly what the crate writer emits.
            let mut le = Vec::new();
            expected
                .write_to_sql(true, &mut le)
                .expect("scalar LE serialization");
            assert_eq!(le[0], LE_BYTE, "[{}/LE] endianness byte", label);
            let decoded_le = P::read_from_sql(&le)
                .unwrap_or_else(|e| panic!("[{}/LE] decode failed: {}", label, e));
            assert_eq!(
                decoded_le, expected,
                "[{}/LE] LE decode differs (srid={:?})",
                label, srid
            );
            assert_eq!(decoded_le.get_srid(), srid, "[{}/LE] SRID", label);

            // BE: independently hand-encoded.
            let mut enc = Enc::new(true);
            enc.header(TYPE_POINT | P::dim_flags(), srid);
            enc.point(&expected);
            let be = enc.finish();
            assert_eq!(be.bytes[0], BE_BYTE, "[{}/BE] endianness byte", label);
            let decoded_be = P::read_from_sql(&be.bytes)
                .unwrap_or_else(|e| panic!("[{}/BE] decode failed: {}", label, e));
            assert_eq!(
                decoded_be, expected,
                "[{}/BE] BE decode differs (srid={:?})",
                label, srid
            );
            assert_eq!(decoded_be.get_srid(), srid, "[{}/BE] SRID", label);
        }
    }

    check::<Point>("Point");
    check::<PointZ>("PointZ");
    check::<PointM>("PointM");
    check::<PointZM>("PointZM");
}
