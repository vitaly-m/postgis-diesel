use serde::de::*;
use serde::ser::*;
use serde::*;
use std::fmt;
use std::marker::PhantomData;

use crate::types::*;

const WGS84_SRID: Option<u32> = Some(4326);

macro_rules! check_srid_wgs84 {
    ($x:ident) => {
        if let Some(srid) = $x.srid {
            if srid != 4326 {
                return Err(ser::Error::custom(format!("Invalid SRID {}", srid)));
            }
        }
    };
}

pub trait GeoJsonGeometry<V> {
    fn to_geo_coordinates(&self) -> Vec<V>;
    fn from_geo_coordinates(coordinates: Vec<V>) -> Result<Self, PointConstructorError>
    where
        Self: Sized;
}

// ---------------------------------------------------------------------------
// Crate-internal fixed-arity coordinate-sequence emitters.
// Each emits a nested coordinate sequence through `serialize_seq` with no
// intermediate heap Vec, so serde_json (zmij float formatting) still owns the
// float formatting and output stays byte-identical to the pre-streaming impl.
// ---------------------------------------------------------------------------

/// Fixed-arity single coordinate emitter for `T: PointT`: emits x, y, and the
/// optional z/m components present on the point as a seq of 2/3/4 numbers.
struct PointCoordinate<'a, T: PointT> {
    point: &'a T,
}

impl<T: PointT> Serialize for PointCoordinate<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let point = self.point;
        let z = point.get_z();
        let m = point.get_m();
        let arity = 2 + z.is_some() as usize + m.is_some() as usize;
        let mut state = serializer.serialize_seq(Some(arity))?;
        state.serialize_element(&point.get_x())?;
        state.serialize_element(&point.get_y())?;
        if let Some(z) = z {
            state.serialize_element(&z)?;
        }
        if let Some(m) = m {
            state.serialize_element(&m)?;
        }
        state.end()
    }
}

/// Lazily-mapped sequence of coordinates over a slice of points.
struct PointCoordinates<'a, T: PointT> {
    points: &'a [T],
}

impl<T: PointT> Serialize for PointCoordinates<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_seq(Some(self.points.len()))?;
        for point in self.points {
            state.serialize_element(&PointCoordinate { point })?;
        }
        state.end()
    }
}

/// Lazily-mapped sequence of rings (each ring is a slice of points).
struct RingCoordinates<'a, T: PointT> {
    rings: &'a [Vec<T>],
}

impl<T: PointT> Serialize for RingCoordinates<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_seq(Some(self.rings.len()))?;
        for ring in self.rings {
            state.serialize_element(&PointCoordinates { points: ring })?;
        }
        state.end()
    }
}

/// Lazily-mapped sequence of lines (each line is a slice of points).
struct LineCoordinates<'a, T: PointT> {
    lines: &'a [LineString<T>],
}

impl<T: PointT> Serialize for LineCoordinates<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_seq(Some(self.lines.len()))?;
        for line in self.lines {
            state.serialize_element(&PointCoordinates {
                points: &line.points,
            })?;
        }
        state.end()
    }
}

/// Lazily-mapped sequence of polygons (each polygon is a slice of rings).
struct MultiPolygonCoordinates<'a, T: PointT> {
    polygons: &'a [Polygon<T>],
}

impl<T: PointT> Serialize for MultiPolygonCoordinates<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_seq(Some(self.polygons.len()))?;
        for polygon in self.polygons {
            state.serialize_element(&RingCoordinates {
                rings: &polygon.rings,
            })?;
        }
        state.end()
    }
}

// -----------------------------------------------------------------------------
// Streaming coordinate reader + shared visitors for streaming Deserialize.
// Each coordinate is parsed into a stack `[f64; 4]` (`RawCoordinate`), never
// into a per-coordinate heap Vec; a sequence of coordinates is pushed into one
// pre-reserved `Vec<T>` (`PointsSeqVisitor`). The map-level walker
// (`GeometryOuterVisitor`) supplies the `type`/`coordinates` keys, type-check
// and unknown-field semantics identical to the pre-streaming parser. See
// `openspec/changes/optimize-transform-hot-paths/design.md` D4.
// -----------------------------------------------------------------------------

/// Stack-resident coordinate: `x`, `y`, and optionally `z`, `m` (arity 2-4).
/// Heap-free: at most 4 f64s, no per-coordinate allocation.
struct RawCoordinate {
    buf: [f64; 4],
    len: usize,
}

impl<'de> Deserialize<'de> for RawCoordinate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_seq(RawCoordinateVisitor)
    }
}

struct RawCoordinateVisitor;

impl<'de> Visitor<'de> for RawCoordinateVisitor {
    type Value = RawCoordinate;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a GeoJSON coordinate array")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut buf = [0.0f64; 4];
        let mut len = 0usize;
        while let Some(value) = seq.next_element::<f64>()? {
            if len < 4 {
                buf[len] = value;
            }
            len += 1;
        }
        Ok(RawCoordinate { buf, len })
    }
}

/// Builds a point from a raw stack-resident coordinate. Errors are
/// `PointConstructorError`s with the same shape as the pre-streaming parser —
/// except the short/over-length size message, which may differ from serde's
/// `Vec<f64>`-based text (documented at the test pin).
fn point_from_raw<T: PointT>(raw: RawCoordinate) -> Result<T, PointConstructorError> {
    if raw.len < 2 || raw.len > 4 {
        return Err(PointConstructorError {
            reason: format!("invalid size {}", raw.len),
        });
    }
    let z = (raw.len >= 3).then(|| raw.buf[2]);
    let m = (raw.len >= 4).then(|| raw.buf[3]);
    T::new_point(raw.buf[0], raw.buf[1], WGS84_SRID, z, m)
}

/// Point-from-raw with an exact arity check — used by the concrete Point /
/// PointZ impls so the size-error message stays byte-identical to the
/// pre-streaming parser ("invalid size N for Point" / PointZ).
fn point_from_raw_sized<T: PointT>(
    raw: RawCoordinate,
    expected_arity: usize,
    point_name: &str,
) -> Result<T, PointConstructorError> {
    if raw.len != expected_arity {
        return Err(PointConstructorError {
            reason: format!("invalid size {} for {}", raw.len, point_name),
        });
    }
    let z = (raw.len >= 3).then(|| raw.buf[2]);
    let m = (raw.len >= 4).then(|| raw.buf[3]);
    T::new_point(raw.buf[0], raw.buf[1], WGS84_SRID, z, m)
}

/// `DeserializeSeed` producing the deserialized coordinate-level value of one
/// geometry per shape:
/// - `Single` (Point / PointZ): one point, exact arity check;
/// - `Points` (MultiPoint / LineString): one pre-reserved `Vec<T>`;
/// - `Rings` (MultiLineString / Polygon): one `Vec<T>` per line/ring;
/// - `Polygons` (MultiPolygon): one polygons-level `Vec<Vec<T>>` per polygon.
enum CoordinatesSeedKind<'a> {
    Single {
        expected_arity: usize,
        point_name: &'a str,
    },
    Points,
    Rings,
    Polygons,
}

struct CoordinatesSeed<'a, T: PointT> {
    kind: CoordinatesSeedKind<'a>,
    marker: PhantomData<fn() -> T>,
}

impl<'a, T: PointT> CoordinatesSeed<'a, T> {
    fn single(expected_arity: usize, point_name: &'a str) -> Self {
        Self {
            kind: CoordinatesSeedKind::Single {
                expected_arity,
                point_name,
            },
            marker: PhantomData,
        }
    }

    fn points() -> Self {
        Self {
            kind: CoordinatesSeedKind::Points,
            marker: PhantomData,
        }
    }

    fn rings() -> Self {
        Self {
            kind: CoordinatesSeedKind::Rings,
            marker: PhantomData,
        }
    }

    fn polygons() -> Self {
        Self {
            kind: CoordinatesSeedKind::Polygons,
            marker: PhantomData,
        }
    }
}

impl<'a, T: PointT> Clone for CoordinatesSeed<'a, T> {
    fn clone(&self) -> Self {
        Self {
            kind: match &self.kind {
                CoordinatesSeedKind::Single {
                    expected_arity,
                    point_name,
                } => CoordinatesSeedKind::Single {
                    expected_arity: *expected_arity,
                    point_name,
                },
                CoordinatesSeedKind::Points => CoordinatesSeedKind::Points,
                CoordinatesSeedKind::Rings => CoordinatesSeedKind::Rings,
                CoordinatesSeedKind::Polygons => CoordinatesSeedKind::Polygons,
            },
            marker: PhantomData,
        }
    }
}

impl<'de, T: PointT> DeserializeSeed<'de> for CoordinatesSeed<'_, T> {
    type Value = CoordinatesShape<T>;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        match self.kind {
            CoordinatesSeedKind::Single {
                expected_arity,
                point_name,
            } => {
                let raw = deserializer.deserialize_seq(RawCoordinateVisitor)?;
                let point = point_from_raw_sized::<T>(raw, expected_arity, point_name)
                    .map_err(|e| de::Error::custom(format!("invalid coordinates: {}", e)))?;
                Ok(CoordinatesShape::Single(point))
            }
            CoordinatesSeedKind::Points => {
                let points = deserializer.deserialize_seq(PointsSeqVisitor::<T> {
                    marker: PhantomData,
                })?;
                Ok(CoordinatesShape::Points(points))
            }
            CoordinatesSeedKind::Rings => {
                let rings = deserializer.deserialize_seq(RingsSeqVisitor::<T> {
                    marker: PhantomData,
                })?;
                Ok(CoordinatesShape::Rings(rings))
            }
            CoordinatesSeedKind::Polygons => {
                let polygons = deserializer.deserialize_seq(PolygonsSeqVisitor::<T> {
                    marker: PhantomData,
                })?;
                Ok(CoordinatesShape::Polygons(polygons))
            }
        }
    }
}

/// Coordinate-level value shared between the seed and the map visitor.
enum CoordinatesShape<T> {
    Single(T),
    Points(Vec<T>),
    Rings(Vec<Vec<T>>),
    Polygons(Vec<Vec<Vec<T>>>),
}

/// One pre-reserved `Vec<T>` of points: the coordinate sequence of a
/// MultiPoint / LineString.
struct PointsSeqVisitor<T> {
    marker: PhantomData<fn() -> T>,
}

impl<'de, T: PointT> Visitor<'de> for PointsSeqVisitor<T> {
    type Value = Vec<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a GeoJson coordinates sequence")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut points = Vec::with_capacity(seq.size_hint().unwrap_or(0));
        while let Some(raw) = seq.next_element::<RawCoordinate>()? {
            let point = point_from_raw::<T>(raw)
                .map_err(|e| de::Error::custom(format!("invalid coordinates: {}", e)))?;
            points.push(point);
        }
        Ok(points)
    }
}

/// One pre-reserved `Vec<T>` per line/ring: the MultiLineString / Polygon
/// coordinate level.
struct RingsSeqVisitor<T: PointT> {
    marker: PhantomData<fn() -> T>,
}

impl<'de, T: PointT> Visitor<'de> for RingsSeqVisitor<T> {
    type Value = Vec<Vec<T>>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a GeoJson coordinates sequence")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut rings = Vec::with_capacity(seq.size_hint().unwrap_or(0));
        while let Some(shape) = seq.next_element_seed(CoordinatesSeed::<T>::points())? {
            let ring = shape.into_points().ok_or_else(|| {
                de::Error::custom("invalid coordinates: expected a sequence of points")
            })?;
            rings.push(ring);
        }
        Ok(rings)
    }
}

/// One `Vec<Vec<T>>` per polygon: the MultiPolygon coordinate level.
struct PolygonsSeqVisitor<T: PointT> {
    marker: PhantomData<fn() -> T>,
}

impl<'de, T: PointT> Visitor<'de> for PolygonsSeqVisitor<T> {
    type Value = Vec<Vec<Vec<T>>>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a GeoJson coordinates sequence")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut polygons = Vec::with_capacity(seq.size_hint().unwrap_or(0));
        while let Some(shape) = seq.next_element_seed(CoordinatesSeed::<T>::rings())? {
            let rings = shape.into_rings().ok_or_else(|| {
                de::Error::custom("invalid coordinates: expected a sequence of rings")
            })?;
            polygons.push(rings);
        }
        Ok(polygons)
    }
}

impl<T> CoordinatesShape<T> {
    fn into_points(self) -> Option<Vec<T>> {
        match self {
            CoordinatesShape::Points(points) => Some(points),
            _ => None,
        }
    }

    fn into_rings(self) -> Option<Vec<Vec<T>>> {
        match self {
            CoordinatesShape::Rings(rings) => Some(rings),
            _ => None,
        }
    }

    fn into_single(self) -> Option<T> {
        match self {
            CoordinatesShape::Single(point) => Some(point),
            _ => None,
        }
    }

    fn into_polygons(self) -> Option<Vec<Vec<Vec<T>>>> {
        match self {
            CoordinatesShape::Polygons(polygons) => Some(polygons),
            _ => None,
        }
    }
}

/// Map-level walker shared by all seven composite/point impls. Handles the
/// `type` check, the `coordinates` key (via `next_value_seed`), unknown-field
/// and missing-coordinate error semantics identical to the pre-streaming
/// parser.
struct GeometryOuterVisitor<'de, Inner: DeserializeSeed<'de>> {
    expected_type: &'static str,
    inner: Inner,
    marker: PhantomData<fn() -> Inner::Value>,
}

impl<'de, Inner: DeserializeSeed<'de> + Clone> GeometryOuterVisitor<'de, Inner> {
    fn new(expected_type: &'static str, inner: Inner) -> Self {
        GeometryOuterVisitor {
            expected_type,
            inner,
            marker: PhantomData,
        }
    }
}

impl<'de, Inner: DeserializeSeed<'de> + Clone> Visitor<'de> for GeometryOuterVisitor<'de, Inner> {
    type Value = Inner::Value;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_fmt(format_args!("a GeoJson {}", self.expected_type))
    }

    fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
    where
        M: MapAccess<'de>,
        Inner: DeserializeSeed<'de> + Clone,
    {
        let mut value: Option<Inner::Value> = None;
        while let Some(key) = access.next_key::<String>()? {
            match key.as_str() {
                "type" => {
                    let t = access.next_value::<String>()?;
                    if t != self.expected_type {
                        return Err(de::Error::custom(format_args!(
                            "unknown type `{}`, expected {}",
                            t, self.expected_type
                        )));
                    }
                }
                "coordinates" => {
                    let v = access.next_value_seed(self.inner.clone())?;
                    value = Some(v);
                }
                _ => {
                    return Err(de::Error::unknown_field(&key, &["type", "coordinates"]));
                }
            }
        }

        if value.is_none() {
            return Err(de::Error::missing_field("coordinates"));
        }

        Ok(value.unwrap())
    }
}

impl GeoJsonGeometry<f64> for Point {
    fn to_geo_coordinates(&self) -> Vec<f64> {
        vec![self.x, self.y]
    }

    fn from_geo_coordinates(coordinates: Vec<f64>) -> Result<Self, PointConstructorError> {
        if coordinates.len() != 2 {
            return Err(PointConstructorError {
                reason: format!("invalid size {:?} for Point", coordinates.len()).to_string(),
            });
        }
        Ok(Point::new(coordinates[0], coordinates[1], WGS84_SRID))
    }
}

impl Serialize for Point {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_srid_wgs84!(self);
        let mut state = serializer.serialize_struct("Point", 2)?;
        state.serialize_field("type", "Point")?;
        state.serialize_field("coordinates", &PointCoordinate { point: self })?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for Point {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let shape =
            deserializer.deserialize_map(GeometryOuterVisitor::<CoordinatesSeed<Point>>::new(
                "Point",
                CoordinatesSeed::<Point>::single(2, "Point"),
            ))?;
        shape
            .into_single()
            .ok_or_else(|| de::Error::custom("invalid coordinates: expected a Point"))
    }
}

impl GeoJsonGeometry<f64> for PointZ {
    fn to_geo_coordinates(&self) -> Vec<f64> {
        vec![self.x, self.y, self.z]
    }

    fn from_geo_coordinates(coordinates: Vec<f64>) -> Result<Self, PointConstructorError> {
        if coordinates.len() != 3 {
            return Err(PointConstructorError {
                reason: format!("invalid size {:?} for PointZ", coordinates.len()).to_string(),
            });
        }
        Ok(PointZ::new(
            coordinates[0],
            coordinates[1],
            coordinates[2],
            WGS84_SRID,
        ))
    }
}

impl Serialize for PointZ {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_srid_wgs84!(self);
        let mut state = serializer.serialize_struct("Point", 2)?;
        state.serialize_field("type", "Point")?;
        state.serialize_field("coordinates", &PointCoordinate { point: self })?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for PointZ {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let shape =
            deserializer.deserialize_map(GeometryOuterVisitor::<CoordinatesSeed<PointZ>>::new(
                "Point",
                CoordinatesSeed::<PointZ>::single(3, "PointZ"),
            ))?;
        shape
            .into_single()
            .ok_or_else(|| de::Error::custom("invalid coordinates: expected a PointZ"))
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> GeoJsonGeometry<Vec<f64>> for MultiPoint<T> {
    fn to_geo_coordinates(&self) -> Vec<Vec<f64>> {
        self.points
            .iter()
            .map(|p| p.to_geo_coordinates())
            .collect::<Vec<Vec<f64>>>()
    }

    fn from_geo_coordinates(coordinates: Vec<Vec<f64>>) -> Result<Self, PointConstructorError> {
        let mut multi_point = MultiPoint::<T> {
            points: vec![],
            srid: WGS84_SRID,
        };
        for p in coordinates {
            multi_point.points.push(T::from_geo_coordinates(p)?);
        }
        Ok(multi_point)
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> Serialize for MultiPoint<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_srid_wgs84!(self);

        let mut state = serializer.serialize_struct("MultiPoint", 2)?;
        state.serialize_field("type", "MultiPoint")?;
        state.serialize_field(
            "coordinates",
            &PointCoordinates {
                points: &self.points,
            },
        )?;
        state.end()
    }
}

impl<'de, T: GeoJsonGeometry<f64> + PointT> Deserialize<'de> for MultiPoint<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let shape =
            deserializer.deserialize_map(GeometryOuterVisitor::<CoordinatesSeed<T>>::new(
                "MultiPoint",
                CoordinatesSeed::<T>::points(),
            ))?;
        let points = shape
            .into_points()
            .ok_or_else(|| de::Error::custom("invalid coordinates: expected a MultiPoint"))?;
        Ok(MultiPoint {
            points,
            srid: WGS84_SRID,
        })
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> GeoJsonGeometry<Vec<f64>> for LineString<T> {
    fn to_geo_coordinates(&self) -> Vec<Vec<f64>> {
        self.points
            .iter()
            .map(|p| p.to_geo_coordinates())
            .collect::<Vec<Vec<f64>>>()
    }

    fn from_geo_coordinates(coordinates: Vec<Vec<f64>>) -> Result<Self, PointConstructorError> {
        let mut multi_point = LineString::<T> {
            points: vec![],
            srid: WGS84_SRID,
        };
        for p in coordinates {
            multi_point.points.push(T::from_geo_coordinates(p)?);
        }
        Ok(multi_point)
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> Serialize for LineString<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_srid_wgs84!(self);

        let mut state = serializer.serialize_struct("LineString", 2)?;
        state.serialize_field("type", "LineString")?;
        state.serialize_field(
            "coordinates",
            &PointCoordinates {
                points: &self.points,
            },
        )?;
        state.end()
    }
}

impl<'de, T: GeoJsonGeometry<f64> + PointT> Deserialize<'de> for LineString<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let shape =
            deserializer.deserialize_map(GeometryOuterVisitor::<CoordinatesSeed<T>>::new(
                "LineString",
                CoordinatesSeed::<T>::points(),
            ))?;
        let points = shape
            .into_points()
            .ok_or_else(|| de::Error::custom("invalid coordinates: expected a LineString"))?;
        Ok(LineString {
            points,
            srid: WGS84_SRID,
        })
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> GeoJsonGeometry<Vec<Vec<f64>>> for MultiLineString<T> {
    fn to_geo_coordinates(&self) -> Vec<Vec<Vec<f64>>> {
        self.lines
            .iter()
            .map(|line| line.to_geo_coordinates())
            .collect::<Vec<Vec<Vec<f64>>>>()
    }

    fn from_geo_coordinates(
        coordinates: Vec<Vec<Vec<f64>>>,
    ) -> Result<Self, PointConstructorError> {
        let mut multi_line_string = MultiLineString::<T> {
            lines: vec![],
            srid: WGS84_SRID,
        };
        for line in coordinates {
            multi_line_string
                .lines
                .push(LineString::from_geo_coordinates(line)?);
        }
        Ok(multi_line_string)
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> Serialize for MultiLineString<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_srid_wgs84!(self);

        let mut state = serializer.serialize_struct("MultiLineString", 2)?;
        state.serialize_field("type", "MultiLineString")?;
        state.serialize_field("coordinates", &LineCoordinates { lines: &self.lines })?;
        state.end()
    }
}

impl<'de, T: GeoJsonGeometry<f64> + PointT> Deserialize<'de> for MultiLineString<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let shape =
            deserializer.deserialize_map(GeometryOuterVisitor::<CoordinatesSeed<T>>::new(
                "MultiLineString",
                CoordinatesSeed::<T>::rings(),
            ))?;
        let lines = shape
            .into_rings()
            .ok_or_else(|| de::Error::custom("invalid coordinates: expected a MultiLineString"))?
            .into_iter()
            .map(|points| LineString {
                points,
                srid: WGS84_SRID,
            })
            .collect();
        Ok(MultiLineString {
            lines,
            srid: WGS84_SRID,
        })
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> GeoJsonGeometry<Vec<Vec<f64>>> for Polygon<T> {
    fn to_geo_coordinates(&self) -> Vec<Vec<Vec<f64>>> {
        self.rings
            .iter()
            .map(|ring| ring.iter().map(|p| p.to_geo_coordinates()).collect())
            .collect::<Vec<Vec<Vec<f64>>>>()
    }

    fn from_geo_coordinates(
        coordinates: Vec<Vec<Vec<f64>>>,
    ) -> Result<Self, PointConstructorError> {
        let mut polygon = Polygon::<T> {
            rings: vec![],
            srid: WGS84_SRID,
        };
        for ring in coordinates {
            polygon.add_ring();
            for p in ring {
                polygon.add_point(T::from_geo_coordinates(p)?).unwrap();
            }
        }
        Ok(polygon)
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> Serialize for Polygon<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_srid_wgs84!(self);

        let mut state = serializer.serialize_struct("Polygon", 2)?;
        state.serialize_field("type", "Polygon")?;
        state.serialize_field("coordinates", &RingCoordinates { rings: &self.rings })?;
        state.end()
    }
}

impl<'de, T: GeoJsonGeometry<f64> + PointT> Deserialize<'de> for Polygon<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let shape =
            deserializer.deserialize_map(GeometryOuterVisitor::<CoordinatesSeed<T>>::new(
                "Polygon",
                CoordinatesSeed::<T>::rings(),
            ))?;
        let rings = shape
            .into_rings()
            .ok_or_else(|| de::Error::custom("invalid coordinates: expected a Polygon"))?;
        Ok(Polygon {
            rings,
            srid: WGS84_SRID,
        })
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> GeoJsonGeometry<Vec<Vec<Vec<f64>>>> for MultiPolygon<T> {
    fn to_geo_coordinates(&self) -> Vec<Vec<Vec<Vec<f64>>>> {
        self.polygons
            .iter()
            .map(|polygon| polygon.to_geo_coordinates())
            .collect::<Vec<Vec<Vec<Vec<f64>>>>>()
    }

    fn from_geo_coordinates(
        coordinates: Vec<Vec<Vec<Vec<f64>>>>,
    ) -> Result<Self, PointConstructorError> {
        let mut multi_polygon = MultiPolygon::<T> {
            polygons: vec![],
            srid: WGS84_SRID,
        };
        for coordinate in coordinates {
            let polygon = Polygon::<T>::from_geo_coordinates(coordinate)?;
            multi_polygon.polygons.push(polygon);
        }
        Ok(multi_polygon)
    }
}

impl<T: GeoJsonGeometry<f64> + PointT> Serialize for MultiPolygon<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_srid_wgs84!(self);

        let mut state = serializer.serialize_struct("MultiPolygon", 2)?;
        state.serialize_field("type", "MultiPolygon")?;
        state.serialize_field(
            "coordinates",
            &MultiPolygonCoordinates {
                polygons: &self.polygons,
            },
        )?;
        state.end()
    }
}

impl<'de, T: GeoJsonGeometry<f64> + PointT> Deserialize<'de> for MultiPolygon<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let shape =
            deserializer.deserialize_map(GeometryOuterVisitor::<CoordinatesSeed<T>>::new(
                "MultiPolygon",
                CoordinatesSeed::<T>::polygons(),
            ))?;
        let polygons = shape
            .into_polygons()
            .ok_or_else(|| de::Error::custom("invalid coordinates: expected a MultiPolygon"))?
            .into_iter()
            .map(|rings| Polygon {
                rings,
                srid: WGS84_SRID,
            })
            .collect();
        Ok(MultiPolygon {
            polygons,
            srid: WGS84_SRID,
        })
    }
}

impl<T: GeoJsonGeometry<f64> + PointT + Serialize> Serialize for GeometryContainer<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            GeometryContainer::Point(g) => g.serialize(serializer),
            GeometryContainer::MultiPoint(g) => g.serialize(serializer),
            GeometryContainer::LineString(g) => g.serialize(serializer),
            GeometryContainer::MultiLineString(g) => g.serialize(serializer),
            GeometryContainer::Polygon(g) => g.serialize(serializer),
            GeometryContainer::MultiPolygon(g) => g.serialize(serializer),
            GeometryContainer::GeometryCollection(g) => g.serialize(serializer),
        }
    }
}

impl<T: GeoJsonGeometry<f64> + PointT + Serialize> Serialize for GeometryCollection<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("GeometryCollection", 2)?;
        state.serialize_field("type", "GeometryCollection")?;
        state.serialize_field("geometries", &self.geometries)?;
        state.end()
    }
}

struct GeometryCollectionVisitor<T> {
    marker: PhantomData<fn() -> T>,
}

impl<T> GeometryCollectionVisitor<T> {
    fn new() -> Self {
        GeometryCollectionVisitor {
            marker: PhantomData,
        }
    }
}

impl<'de, T: GeoJsonGeometry<f64> + PointT + Deserialize<'de>> Visitor<'de>
    for GeometryCollectionVisitor<T>
{
    // The type that our Visitor is going to produce.
    type Value = GeometryCollection<T>;

    // Format a message stating what data this Visitor expects to receive.
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_fmt(format_args!("a GeoJson GeometryCollection"))
    }

    // Deserialize GeometryCollection from an abstract "map" provided by the
    // Deserializer. The MapAccess input is a callback provided by
    // the Deserializer to let us see each entry in the map.
    fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
    where
        M: MapAccess<'de>,
    {
        let mut geometries: Option<Vec<GeometryContainer<T>>> = None;
        while let Some(key) = access.next_key::<String>()? {
            match key.as_str() {
                "type" => {
                    let t = access.next_value::<String>()?;
                    if t != "GeometryCollection" {
                        return Err(de::Error::custom(format_args!(
                            "unknown type `{}`, expected GeometryCollection",
                            t
                        )));
                    }
                }
                "geometries" => {
                    let v = access.next_value::<Vec<GeometryContainer<T>>>()?;
                    geometries = Some(v);
                }
                _ => {
                    return Err(de::Error::unknown_field(&key, &["type", "coordinates"]));
                }
            }
        }

        if geometries.is_none() {
            return Err(de::Error::missing_field("geometries"));
        }

        Ok(GeometryCollection::<T> {
            geometries: geometries.unwrap(),
            srid: WGS84_SRID,
        })
    }
}

impl<'de, T: GeoJsonGeometry<f64> + PointT + Deserialize<'de>> Deserialize<'de>
    for GeometryCollection<T>
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(GeometryCollectionVisitor::<T>::new())
    }
}

impl<T: GeoJsonGeometry<f64> + PointT + Serialize, P: Serialize> Serialize for Feature<T, P> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("Feature", 2)?;
        state.serialize_field("type", "Feature")?;
        if let Some(id) = &self.id {
            state.serialize_field("id", &id)?;
        }
        state.serialize_field("geometry", &self.geometry)?;
        state.serialize_field("properties", &self.properties)?;
        state.end()
    }
}

impl<T: GeoJsonGeometry<f64> + PointT + Serialize, P: Serialize> Serialize
    for FeatureCollection<T, P>
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("FeatureCollection", 2)?;
        state.serialize_field("type", "FeatureCollection")?;
        state.serialize_field("features", &self.features)?;
        state.end()
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct TestFeatureProperties {
        pub name: String,
        pub size: i32,
    }

    #[test]
    fn test_point_serde() {
        let point = Point::new(72.0, 64.0, WGS84_SRID);
        let expected_json = "{\"type\":\"Point\",\"coordinates\":[72.0,64.0]}";
        let point_from_json = serde_json::from_str(expected_json).unwrap();
        assert_eq!(point, point_from_json);
        let point_json = serde_json::to_string(&point).unwrap();
        assert_eq!(expected_json, point_json);
    }

    #[test]
    fn test_pointz_serde() {
        let point = PointZ::new(72.0, 64.0, 52.0, WGS84_SRID);
        let expected_json = "{\"type\":\"Point\",\"coordinates\":[72.0,64.0,52.0]}";
        let point_from_json = serde_json::from_str(expected_json).unwrap();
        assert_eq!(point, point_from_json);
        let point_json = serde_json::to_string(&point).unwrap();
        assert_eq!(expected_json, point_json);
    }

    #[test]
    fn test_multi_point_serde() {
        let mut multi_point = MultiPoint::<Point> {
            points: vec![],
            srid: WGS84_SRID,
        };
        multi_point.add_point(Point::new(1.0, 2.0, WGS84_SRID));
        multi_point.add_point(Point::new(3.0, 4.0, WGS84_SRID));
        multi_point.add_point(Point::new(5.0, 6.0, WGS84_SRID));

        let expected_json =
            "{\"type\":\"MultiPoint\",\"coordinates\":[[1.0,2.0],[3.0,4.0],[5.0,6.0]]}";
        let multi_point_from_json = serde_json::from_str(expected_json).unwrap();
        assert_eq!(multi_point, multi_point_from_json);
        let multi_point_json = serde_json::to_string(&multi_point).unwrap();
        assert_eq!(expected_json, multi_point_json);
    }

    #[test]
    fn test_line_string_serde() {
        let mut line_string = LineString::<Point> {
            points: vec![],
            srid: WGS84_SRID,
        };
        line_string
            .add_point(Point::new(1.0, 2.0, WGS84_SRID))
            .unwrap();
        line_string
            .add_point(Point::new(3.0, 4.0, WGS84_SRID))
            .unwrap();
        line_string
            .add_point(Point::new(5.0, 6.0, WGS84_SRID))
            .unwrap();

        let expected_json =
            "{\"type\":\"LineString\",\"coordinates\":[[1.0,2.0],[3.0,4.0],[5.0,6.0]]}";
        let line_string_from_json = serde_json::from_str(expected_json).unwrap();
        assert_eq!(line_string, line_string_from_json);
        let line_string_json = serde_json::to_string(&line_string).unwrap();
        assert_eq!(expected_json, line_string_json);
    }

    #[test]
    fn test_multi_line_string_serde() {
        let mut multi_line_string = MultiLineString::<Point> {
            lines: vec![],
            srid: WGS84_SRID,
        };
        multi_line_string
            .add_point(Point::new(1.0, 2.0, WGS84_SRID))
            .unwrap();
        multi_line_string
            .add_point(Point::new(3.0, 4.0, WGS84_SRID))
            .unwrap();
        multi_line_string
            .add_point(Point::new(5.0, 6.0, WGS84_SRID))
            .unwrap();

        let expected_json =
            "{\"type\":\"MultiLineString\",\"coordinates\":[[[1.0,2.0],[3.0,4.0],[5.0,6.0]]]}";
        let multi_line_string_from_json = serde_json::from_str(expected_json).unwrap();
        assert_eq!(multi_line_string, multi_line_string_from_json);
        let multi_line_string_json = serde_json::to_string(&multi_line_string).unwrap();
        assert_eq!(expected_json, multi_line_string_json);
    }

    #[test]
    fn test_polygon_serde() {
        let mut polygon = Polygon::<Point> {
            rings: vec![],
            srid: WGS84_SRID,
        };
        polygon.add_point(Point::new(1.0, 2.0, WGS84_SRID)).unwrap();
        polygon.add_point(Point::new(3.0, 4.0, WGS84_SRID)).unwrap();
        polygon.add_point(Point::new(5.0, 6.0, WGS84_SRID)).unwrap();
        polygon.add_point(Point::new(1.0, 2.0, WGS84_SRID)).unwrap();

        let expected_json =
            "{\"type\":\"Polygon\",\"coordinates\":[[[1.0,2.0],[3.0,4.0],[5.0,6.0],[1.0,2.0]]]}";
        let polygon_from_json = serde_json::from_str(expected_json).unwrap();
        assert_eq!(polygon, polygon_from_json);
        let polygon_json = serde_json::to_string(&polygon).unwrap();
        assert_eq!(expected_json, polygon_json);
    }

    #[test]
    fn test_multi_polygon_serde() {
        let mut polygon = Polygon::<PointZ> {
            rings: vec![],
            srid: WGS84_SRID,
        };
        polygon
            .add_point(PointZ::new(1.0, 2.0, 3.0, WGS84_SRID))
            .unwrap();
        polygon
            .add_point(PointZ::new(4.0, 5.0, 6.0, WGS84_SRID))
            .unwrap();
        polygon
            .add_point(PointZ::new(7.0, 8.0, 9.0, WGS84_SRID))
            .unwrap();
        polygon
            .add_point(PointZ::new(1.0, 2.0, 3.0, WGS84_SRID))
            .unwrap();

        let multi_polygon = MultiPolygon::<PointZ> {
            polygons: vec![polygon],
            srid: WGS84_SRID,
        };

        let expected_json =
            "{\"type\":\"MultiPolygon\",\"coordinates\":[[[[1.0,2.0,3.0],[4.0,5.0,6.0],[7.0,8.0,9.0],[1.0,2.0,3.0]]]]}";
        let multi_polygon_from_json = serde_json::from_str(expected_json).unwrap();
        assert_eq!(multi_polygon, multi_polygon_from_json);
        let multi_polygon_json = serde_json::to_string(&multi_polygon).unwrap();
        assert_eq!(expected_json, multi_polygon_json);
    }

    #[test]
    fn test_geometry_collection_serde() {
        let point = Point::new(1.0, 2.0, WGS84_SRID);
        let mut line_string = LineString::<Point> {
            points: vec![],
            srid: WGS84_SRID,
        };
        line_string
            .add_point(Point::new(3.0, 4.0, WGS84_SRID))
            .unwrap();
        line_string
            .add_point(Point::new(5.0, 6.0, WGS84_SRID))
            .unwrap();

        let geometry_collection = GeometryCollection::<Point> {
            geometries: vec![
                GeometryContainer::Point(point),
                GeometryContainer::LineString(line_string),
            ],
            srid: WGS84_SRID,
        };

        let expected_json =
            "{\"type\":\"GeometryCollection\",\"geometries\":[{\"type\":\"Point\",\"coordinates\":[1.0,2.0]},{\"type\":\"LineString\",\"coordinates\":[[3.0,4.0],[5.0,6.0]]}]}";
        let geometry_collection_from_json = serde_json::from_str(expected_json).unwrap();
        assert_eq!(geometry_collection, geometry_collection_from_json);
        let geometry_collection_json = serde_json::to_string(&geometry_collection).unwrap();
        assert_eq!(expected_json, geometry_collection_json);
    }

    #[test]
    fn test_feature_collection_serde() {
        let point = Point::new(1.0, 2.0, WGS84_SRID);

        let feature1 = Feature::<Point, TestFeatureProperties> {
            id: None,
            geometry: Some(GeometryContainer::Point(point)),
            properties: Some(TestFeatureProperties {
                name: "Test".to_string(),
                size: 123,
            }),
        };

        let feature2 = Feature::<Point, _> {
            id: Some("Test".to_string()),
            geometry: None,
            properties: None,
        };

        let feature_collection = FeatureCollection::<Point, _> {
            features: vec![feature1, feature2],
        };

        let expected_json =
            "{\"type\":\"FeatureCollection\",\"features\":[{\"type\":\"Feature\",\"geometry\":{\"type\":\"Point\",\"coordinates\":[1.0,2.0]},\"properties\":{\"name\":\"Test\",\"size\":123}},{\"type\":\"Feature\",\"id\":\"Test\",\"geometry\":null,\"properties\":null}]}";
        let feature_collection_from_json = serde_json::from_str(expected_json).unwrap();
        assert_eq!(feature_collection, feature_collection_from_json);
        let feature_collection_json = serde_json::to_string(&feature_collection).unwrap();
        assert_eq!(expected_json, feature_collection_json);
    }

    #[test]
    fn test_non_wgs84_serde() {
        let point = Point::new(72.0, 64.0, Some(4324));
        let point_json = serde_json::to_string(&point);
        assert!(point_json.is_err());
    }

    #[test]
    fn test_no_srid_serde() {
        let point = Point::new(72.0, 64.0, None);
        let point_json = serde_json::to_string(&point);
        assert!(point_json.is_ok());
    }
}
