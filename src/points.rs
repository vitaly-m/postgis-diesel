use crate::ewkb::EwkbHeader;
use crate::{
    ewkb::{EwkbSerializable, GeometryType},
    types::*,
    write_to_read_from_sql::{EwkbReader, ReadFromSql, WriteToSql},
};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};

#[derive(Debug, Clone, PartialEq)]
pub struct Dimension;

impl Dimension {
    pub const NONE: u32 = 0;
    pub const Z: u32 = 0x80000000;
    pub const M: u32 = 0x40000000;
    pub const ZM: u32 = Self::Z | Self::M;
}

impl EwkbSerializable for Point {
    fn expected_geometry_variant(_: u32) -> GeometryType {
        GeometryType::Point
    }

    fn geometry_type(&self) -> u32 {
        GeometryType::Point as u32
    }

    fn srid(&self) -> Option<u32> {
        self.srid
    }
}

impl EwkbSerializable for PointZ {
    fn expected_geometry_variant(_: u32) -> GeometryType {
        GeometryType::Point
    }

    fn geometry_type(&self) -> u32 {
        GeometryType::Point as u32 | Dimension::Z
    }

    fn srid(&self) -> Option<u32> {
        self.srid
    }
}

impl EwkbSerializable for PointM {
    fn expected_geometry_variant(_: u32) -> GeometryType {
        GeometryType::Point
    }

    fn geometry_type(&self) -> u32 {
        GeometryType::Point as u32 | Dimension::M
    }

    fn srid(&self) -> Option<u32> {
        self.srid
    }
}

impl EwkbSerializable for PointZM {
    fn expected_geometry_variant(_: u32) -> GeometryType {
        GeometryType::Point
    }

    fn geometry_type(&self) -> u32 {
        GeometryType::Point as u32 | Dimension::ZM
    }
    fn srid(&self) -> Option<u32> {
        self.srid
    }
}

impl EwkbSerializable for AnyPoint {
    fn expected_geometry_variant(_: u32) -> GeometryType {
        GeometryType::Point
    }

    fn geometry_type(&self) -> u32 {
        match self {
            AnyPoint::Point(point) => point.geometry_type(),
            AnyPoint::PointZ(point_z) => point_z.geometry_type(),
            AnyPoint::PointM(point_m) => point_m.geometry_type(),
            AnyPoint::PointZM(point_zm) => point_zm.geometry_type(),
        }
    }
    fn srid(&self) -> Option<u32> {
        match self {
            AnyPoint::Point(point) => point.srid(),
            AnyPoint::PointZ(point_z) => point_z.srid(),
            AnyPoint::PointM(point_m) => point_m.srid(),
            AnyPoint::PointZM(point_zm) => point_zm.srid(),
        }
    }
}

impl Point {
    pub fn new(x: f64, y: f64, srid: Option<u32>) -> Self {
        Point::new_point(x, y, srid, None, None).unwrap()
    }
}

impl PointZ {
    pub fn new(x: f64, y: f64, z: f64, srid: Option<u32>) -> Self {
        PointZ::new_point(x, y, srid, Some(z), None).unwrap()
    }
}

impl PointM {
    pub fn new(x: f64, y: f64, m: f64, srid: Option<u32>) -> Self {
        PointM::new_point(x, y, srid, None, Some(m)).unwrap()
    }
}

impl PointZM {
    pub fn new(x: f64, y: f64, z: f64, m: f64, srid: Option<u32>) -> Self {
        PointZM::new_point(x, y, srid, Some(z), Some(m)).unwrap()
    }
}

impl PointT for Point {
    fn get_x(&self) -> f64 {
        self.x
    }

    fn get_y(&self) -> f64 {
        self.y
    }

    fn get_srid(&self) -> Option<u32> {
        self.srid
    }

    fn get_z(&self) -> Option<f64> {
        None
    }

    fn get_m(&self) -> Option<f64> {
        None
    }

    fn dimension(&self) -> u32 {
        Dimension::NONE
    }

    fn new_point(
        x: f64,
        y: f64,
        srid: Option<u32>,
        z: Option<f64>,
        m: Option<f64>,
    ) -> Result<Self, PointConstructorError> {
        if z.is_some() || m.is_some() {
            return Err(PointConstructorError {
                reason: format!("unexpectedly defined Z {:?} or M {:?} for Point", z, m)
                    .to_string(),
            });
        }
        Ok(Point { x, y, srid })
    }
}

impl PointT for PointZ {
    fn get_x(&self) -> f64 {
        self.x
    }

    fn get_y(&self) -> f64 {
        self.y
    }

    fn get_srid(&self) -> Option<u32> {
        self.srid
    }

    fn get_z(&self) -> Option<f64> {
        Some(self.z)
    }

    fn get_m(&self) -> Option<f64> {
        None
    }

    fn dimension(&self) -> u32 {
        Dimension::Z
    }

    fn new_point(
        x: f64,
        y: f64,
        srid: Option<u32>,
        z: Option<f64>,
        m: Option<f64>,
    ) -> Result<Self, PointConstructorError> {
        if z.is_none() {
            return Err(PointConstructorError {
                reason: "Z is not defined, but mandatory for PointZ".to_string(),
            });
        }
        if m.is_some() {
            return Err(PointConstructorError {
                reason: format!("unexpectedly defined M {:?} for PointZ", m).to_string(),
            });
        }
        Ok(PointZ {
            x,
            y,
            z: z.unwrap(),
            srid,
        })
    }
}

impl PointT for PointM {
    fn get_x(&self) -> f64 {
        self.x
    }

    fn get_y(&self) -> f64 {
        self.y
    }

    fn get_srid(&self) -> Option<u32> {
        self.srid
    }

    fn get_z(&self) -> Option<f64> {
        None
    }

    fn get_m(&self) -> Option<f64> {
        Some(self.m)
    }

    fn dimension(&self) -> u32 {
        Dimension::M
    }

    fn new_point(
        x: f64,
        y: f64,
        srid: Option<u32>,
        z: Option<f64>,
        m: Option<f64>,
    ) -> Result<Self, PointConstructorError> {
        if m.is_none() {
            return Err(PointConstructorError {
                reason: "M is not defined, but mandatory for PointM".to_string(),
            });
        }
        if z.is_some() {
            return Err(PointConstructorError {
                reason: format!("unexpectedly defined Z {:?} for PointM", z).to_string(),
            });
        }
        Ok(PointM {
            x,
            y,
            m: m.unwrap(),
            srid,
        })
    }
}

impl PointT for PointZM {
    fn get_x(&self) -> f64 {
        self.x
    }

    fn get_y(&self) -> f64 {
        self.y
    }

    fn get_srid(&self) -> Option<u32> {
        self.srid
    }

    fn get_z(&self) -> Option<f64> {
        Some(self.z)
    }

    fn get_m(&self) -> Option<f64> {
        Some(self.m)
    }

    fn dimension(&self) -> u32 {
        Dimension::ZM
    }

    fn new_point(
        x: f64,
        y: f64,
        srid: Option<u32>,
        z: Option<f64>,
        m: Option<f64>,
    ) -> Result<Self, PointConstructorError> {
        if z.is_none() {
            return Err(PointConstructorError {
                reason: "Z is not defined, but mandatory for PointZM".to_string(),
            });
        }
        if m.is_none() {
            return Err(PointConstructorError {
                reason: "M is not defined, but mandatory for PointZM".to_string(),
            });
        }
        Ok(PointZM {
            x,
            y,
            z: z.unwrap(),
            m: m.unwrap(),
            srid,
        })
    }
}

impl PointT for AnyPoint {
    fn new_point(
        x: f64,
        y: f64,
        srid: Option<u32>,
        z: Option<f64>,
        m: Option<f64>,
    ) -> Result<Self, PointConstructorError> {
        match (z, m) {
            (None, None) => Ok(AnyPoint::Point(Point::new_point(x, y, srid, z, m)?)),
            (Some(_), None) => Ok(AnyPoint::PointZ(PointZ::new_point(x, y, srid, z, m)?)),
            (None, Some(_)) => Ok(AnyPoint::PointM(PointM::new_point(x, y, srid, z, m)?)),
            (Some(_), Some(_)) => Ok(AnyPoint::PointZM(PointZM::new_point(x, y, srid, z, m)?)),
        }
    }

    fn get_x(&self) -> f64 {
        match self {
            AnyPoint::Point(p) => p.get_x(),
            AnyPoint::PointZ(p) => p.get_x(),
            AnyPoint::PointM(p) => p.get_x(),
            AnyPoint::PointZM(p) => p.get_x(),
        }
    }

    fn get_y(&self) -> f64 {
        match self {
            AnyPoint::Point(p) => p.get_y(),
            AnyPoint::PointZ(p) => p.get_y(),
            AnyPoint::PointM(p) => p.get_y(),
            AnyPoint::PointZM(p) => p.get_y(),
        }
    }

    fn get_srid(&self) -> Option<u32> {
        match self {
            AnyPoint::Point(p) => p.get_srid(),
            AnyPoint::PointZ(p) => p.get_srid(),
            AnyPoint::PointM(p) => p.get_srid(),
            AnyPoint::PointZM(p) => p.get_srid(),
        }
    }

    fn get_z(&self) -> Option<f64> {
        match self {
            AnyPoint::Point(p) => p.get_z(),
            AnyPoint::PointZ(p) => p.get_z(),
            AnyPoint::PointM(p) => p.get_z(),
            AnyPoint::PointZM(p) => p.get_z(),
        }
    }

    fn get_m(&self) -> Option<f64> {
        match self {
            AnyPoint::Point(p) => p.get_m(),
            AnyPoint::PointZ(p) => p.get_m(),
            AnyPoint::PointM(p) => p.get_m(),
            AnyPoint::PointZM(p) => p.get_m(),
        }
    }

    fn dimension(&self) -> u32 {
        match self {
            AnyPoint::Point(p) => p.dimension(),
            AnyPoint::PointZ(p) => p.dimension(),
            AnyPoint::PointM(p) => p.dimension(),
            AnyPoint::PointZM(p) => p.dimension(),
        }
    }
}

/// Direct-construction helpers for the geometry-level read fast path in
/// composite `read_body` implementations (see `LineString::read_body`).
///
/// On the wire, coordinates arrive as fixed-stride subslices and the header
/// already carries the Z/M dimension flags, so no per-point validation is
/// required — construction is a struct literal. The geometry-level flag check in
/// the caller guarantees the header's Z/M flags equal `expected_dimension_flags()`,
/// so the `z`/`m` arguments arrive as `Some` exactly where the type expects them.
///
/// `#[doc(hidden)]`: plumbing for the read fast path, not public API.
#[doc(hidden)]
pub trait WirePoint: PointT {
    /// Expected Z/M dimension bits for this point type (`Z`, `M`, `ZM` or `NONE`),
    /// or `None` for types that keep the legacy runtime-dimension path
    /// (e.g. `AnyPoint`).
    fn expected_dimension_flags() -> Option<u32>;

    /// Construct from decoded wire parts. Caller guarantees the header's Z/M
    /// flags equal `expected_dimension_flags()`.
    fn from_wire(x: f64, y: f64, z: Option<f64>, m: Option<f64>, srid: Option<u32>) -> Self;

    /// Decode one fixed-stride coordinate chunk in the shared read fast path.
    ///
    /// The caller passes the chunk sliced past any per-point prefix (e.g. the
    /// 5-byte endianness+type prefix of a MultiPoint element) and guarantees
    /// the payload slice was bounds-checked up front, so every coordinate the
    /// stride implies is in range. `has_z`/`has_m` mirror the header's
    /// dimension flags that fixed the stride.
    #[inline]
    fn from_wire_chunk<E>(chunk: &[u8], has_z: bool, has_m: bool, srid: Option<u32>) -> Self
    where
        E: byteorder::ByteOrder,
    {
        let x = E::read_f64(&chunk[0..8]);
        let y = E::read_f64(&chunk[8..16]);
        let mut z = None;
        let mut m = None;
        let mut offset = 16;
        if has_z {
            z = Some(E::read_f64(&chunk[offset..offset + 8]));
            offset += 8;
        }
        if has_m {
            m = Some(E::read_f64(&chunk[offset..offset + 8]));
        }
        Self::from_wire(x, y, z, m, srid)
    }
}

impl WirePoint for Point {
    fn expected_dimension_flags() -> Option<u32> {
        Some(Dimension::NONE)
    }
    fn from_wire(x: f64, y: f64, _z: Option<f64>, _m: Option<f64>, srid: Option<u32>) -> Self {
        Point { x, y, srid }
    }
}

impl WirePoint for PointZ {
    fn expected_dimension_flags() -> Option<u32> {
        Some(Dimension::Z)
    }
    fn from_wire(x: f64, y: f64, z: Option<f64>, _m: Option<f64>, srid: Option<u32>) -> Self {
        PointZ {
            x,
            y,
            z: z.expect("Z flag implied by stride"),
            srid,
        }
    }
}

impl WirePoint for PointM {
    fn expected_dimension_flags() -> Option<u32> {
        Some(Dimension::M)
    }
    fn from_wire(x: f64, y: f64, _z: Option<f64>, m: Option<f64>, srid: Option<u32>) -> Self {
        PointM {
            x,
            y,
            m: m.expect("M flag implied by stride"),
            srid,
        }
    }
}

impl WirePoint for PointZM {
    fn expected_dimension_flags() -> Option<u32> {
        Some(Dimension::ZM)
    }
    fn from_wire(x: f64, y: f64, z: Option<f64>, m: Option<f64>, srid: Option<u32>) -> Self {
        PointZM {
            x,
            y,
            z: z.expect("Z flag implied by stride"),
            m: m.expect("M flag implied by stride"),
            srid,
        }
    }
}

impl WirePoint for AnyPoint {
    /// Runtime-dimension dispatch — keeps the legacy per-point path.
    fn expected_dimension_flags() -> Option<u32> {
        None
    }
    fn from_wire(_x: f64, _y: f64, _z: Option<f64>, _m: Option<f64>, _srid: Option<u32>) -> Self {
        unreachable!("AnyPoint has no fast path — legacy path is used")
    }
}

fn write_body<Writer, P>(point: &P, writer: &mut Writer) -> Result<(), std::io::Error>
where
    Writer: std::io::Write,
    P: PointT,
{
    writer.write_f64::<LittleEndian>(point.get_x())?;
    writer.write_f64::<LittleEndian>(point.get_y())?;
    if point.get_z().is_some() {
        writer.write_f64::<LittleEndian>(point.get_z().unwrap())?;
    }
    if point.get_m().is_some() {
        writer.write_f64::<LittleEndian>(point.get_m().unwrap())?;
    }
    Ok(())
}

fn read_body<Endianness, P>(
    header: EwkbHeader,
    reader: &mut EwkbReader,
) -> Result<P, std::io::Error>
where
    Endianness: byteorder::ByteOrder,
    P: WirePoint,
{
    let g_flag = header.g_type & (Dimension::Z | Dimension::M);
    // Fast path for concrete point types whose header flags match the type's
    // expected Z/M flags: single bounds-checked take(body_len) decode.
    if let Some(expected_flags) = P::expected_dimension_flags() {
        if g_flag == expected_flags {
            let has_z = g_flag & Dimension::Z == Dimension::Z;
            let has_m = g_flag & Dimension::M == Dimension::M;
            let body_len = 16 + usize::from(has_z) * 8 + usize::from(has_m) * 8;
            let body = reader.take(body_len)?;
            let x = Endianness::read_f64(&body[0..8]);
            let y = Endianness::read_f64(&body[8..16]);
            let mut offset = 16;
            let mut z = None;
            let mut m = None;
            if has_z {
                z = Some(Endianness::read_f64(&body[offset..offset + 8]));
                offset += 8;
            }
            if has_m {
                m = Some(Endianness::read_f64(&body[offset..offset + 8]));
            }
            return Ok(P::from_wire(x, y, z, m, header.srid));
        }
    }
    // Legacy path (AnyPoint or header/type mismatch): runtime-dimension branches
    // and full `new_point` validation, unchanged.
    let x = reader.read_f64::<Endianness>()?;
    let y = reader.read_f64::<Endianness>()?;
    let mut z = None;
    if g_flag & Dimension::Z == Dimension::Z {
        z = Some(reader.read_f64::<Endianness>()?);
    }
    let mut m = None;
    if g_flag & Dimension::M == Dimension::M {
        m = Some(reader.read_f64::<Endianness>()?);
    }
    Ok(P::new_point(x, y, header.srid, z, m)?)
}

macro_rules! impl_point_read_write {
    ($($point:ty),+) => {
        $(
            impl WriteToSql for $point {
                fn write_body<Writer>(&self, out: &mut Writer) -> Result<(), std::io::Error>
                where
                    Writer: std::io::Write {
                        write_body(self, out)
                    }

                fn ewkb_len(&self) -> usize {
                    self.ewkb_header_len()
                        + crate::write_to_read_from_sql::ewkb_point_body_len(self)
                }
            }

            impl ReadFromSql for $point {
                fn read_body<Endianness>(header: EwkbHeader, reader: &mut EwkbReader) -> Result<Self, std::io::Error>
                where
                    Endianness: byteorder::ByteOrder {
                        read_body::<Endianness, Self>(header, reader)
                    }
            }
        )+
    };
}

impl_point_read_write!(Point, PointZ, PointM, PointZM, AnyPoint);

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_point_dimensions() {
        assert_eq!(Dimension::NONE, Point::new(0.0, 0.0, None).dimension());
        assert_eq!(Dimension::Z, PointZ::new(0.0, 0.0, 0.0, None).dimension());
        assert_eq!(Dimension::M, PointM::new(0.0, 0.0, 0.0, None).dimension());
        assert_eq!(
            Dimension::ZM,
            PointZM::new(0.0, 0.0, 0.0, 0.0, None).dimension()
        );
    }

    #[test]
    #[should_panic(expected = "unexpectedly defined Z Some(1.0) or M Some(1.0) for Point")]
    fn test_new_point_err() {
        Point::new_point(72.0, 64.0, None, Some(1.0), Some(1.0)).unwrap();
    }

    #[test]
    #[should_panic(expected = "Z is not defined, but mandatory for PointZ")]
    fn test_new_point_z_not_def_err() {
        PointZ::new_point(72.0, 64.0, None, None, None).unwrap();
    }

    #[test]
    #[should_panic(expected = "unexpectedly defined M Some(1.0) for PointZ")]
    fn test_new_point_z_m_def_err() {
        PointZ::new_point(72.0, 64.0, None, Some(1.0), Some(1.0)).unwrap();
    }

    #[test]
    #[should_panic(expected = "M is not defined, but mandatory for PointM")]
    fn test_new_point_m_not_def_err() {
        PointM::new_point(72.0, 64.0, None, None, None).unwrap();
    }

    #[test]
    #[should_panic(expected = "unexpectedly defined Z Some(1.0) for PointM")]
    fn test_new_point_m_z_def_err() {
        PointM::new_point(72.0, 64.0, None, Some(1.0), Some(1.0)).unwrap();
    }

    #[test]
    #[should_panic(expected = "Z is not defined, but mandatory for PointZM")]
    fn test_new_point_zm_z_not_def_err() {
        PointZM::new_point(72.0, 64.0, None, None, Some(1.0)).unwrap();
    }

    #[test]
    #[should_panic(expected = "M is not defined, but mandatory for PointZM")]
    fn test_new_point_zm_m_not_def_err() {
        PointZM::new_point(72.0, 64.0, None, Some(1.0), None).unwrap();
    }

    // AnyPoint tests
    #[test]
    fn test_anypoint_new_point_variants() {
        // Test Point variant (no z, no m)
        let point = AnyPoint::new_point(72.0, 64.0, Some(4326), None, None).unwrap();
        match point {
            AnyPoint::Point(p) => {
                assert_eq!(p.x, 72.0);
                assert_eq!(p.y, 64.0);
                assert_eq!(p.srid, Some(4326));
            }
            _ => panic!("Expected Point variant"),
        }

        // Test PointZ variant (with z, no m)
        let point_z = AnyPoint::new_point(72.0, 64.0, Some(4326), Some(10.0), None).unwrap();
        match point_z {
            AnyPoint::PointZ(p) => {
                assert_eq!(p.x, 72.0);
                assert_eq!(p.y, 64.0);
                assert_eq!(p.z, 10.0);
                assert_eq!(p.srid, Some(4326));
            }
            _ => panic!("Expected PointZ variant"),
        }

        // Test PointM variant (no z, with m)
        let point_m = AnyPoint::new_point(72.0, 64.0, Some(4326), None, Some(11.0)).unwrap();
        match point_m {
            AnyPoint::PointM(p) => {
                assert_eq!(p.x, 72.0);
                assert_eq!(p.y, 64.0);
                assert_eq!(p.m, 11.0);
                assert_eq!(p.srid, Some(4326));
            }
            _ => panic!("Expected PointM variant"),
        }

        // Test PointZM variant (with z and m)
        let point_zm = AnyPoint::new_point(72.0, 64.0, Some(4326), Some(10.0), Some(11.0)).unwrap();
        match point_zm {
            AnyPoint::PointZM(p) => {
                assert_eq!(p.x, 72.0);
                assert_eq!(p.y, 64.0);
                assert_eq!(p.z, 10.0);
                assert_eq!(p.m, 11.0);
                assert_eq!(p.srid, Some(4326));
            }
            _ => panic!("Expected PointZM variant"),
        }
    }

    #[test]
    fn test_anypoint_accessors() {
        let point = AnyPoint::Point(Point::new(72.0, 64.0, Some(4326)));
        assert_eq!(point.get_x(), 72.0);
        assert_eq!(point.get_y(), 64.0);
        assert_eq!(point.get_srid(), Some(4326));
        assert_eq!(point.get_z(), None);
        assert_eq!(point.get_m(), None);
        assert_eq!(point.dimension(), Dimension::NONE);

        let point_z = AnyPoint::PointZ(PointZ::new(72.0, 64.0, 10.0, Some(4326)));
        assert_eq!(point_z.get_x(), 72.0);
        assert_eq!(point_z.get_y(), 64.0);
        assert_eq!(point_z.get_srid(), Some(4326));
        assert_eq!(point_z.get_z(), Some(10.0));
        assert_eq!(point_z.get_m(), None);
        assert_eq!(point_z.dimension(), Dimension::Z);

        let point_m = AnyPoint::PointM(PointM::new(72.0, 64.0, 11.0, Some(4326)));
        assert_eq!(point_m.get_x(), 72.0);
        assert_eq!(point_m.get_y(), 64.0);
        assert_eq!(point_m.get_srid(), Some(4326));
        assert_eq!(point_m.get_z(), None);
        assert_eq!(point_m.get_m(), Some(11.0));
        assert_eq!(point_m.dimension(), Dimension::M);

        let point_zm = AnyPoint::PointZM(PointZM::new(72.0, 64.0, 10.0, 11.0, Some(4326)));
        assert_eq!(point_zm.get_x(), 72.0);
        assert_eq!(point_zm.get_y(), 64.0);
        assert_eq!(point_zm.get_srid(), Some(4326));
        assert_eq!(point_zm.get_z(), Some(10.0));
        assert_eq!(point_zm.get_m(), Some(11.0));
        assert_eq!(point_zm.dimension(), Dimension::ZM);
    }

    #[test]
    fn test_anypoint_ewkb_serializable() {
        let point = AnyPoint::Point(Point::new(72.0, 64.0, Some(4326)));
        assert_eq!(point.geometry_type(), GeometryType::Point as u32);
        assert_eq!(point.srid(), Some(4326));

        let point_z = AnyPoint::PointZ(PointZ::new(72.0, 64.0, 10.0, Some(4326)));
        assert_eq!(
            point_z.geometry_type(),
            GeometryType::Point as u32 | Dimension::Z
        );
        assert_eq!(point_z.srid(), Some(4326));

        let point_m = AnyPoint::PointM(PointM::new(72.0, 64.0, 11.0, Some(4326)));
        assert_eq!(
            point_m.geometry_type(),
            GeometryType::Point as u32 | Dimension::M
        );
        assert_eq!(point_m.srid(), Some(4326));

        let point_zm = AnyPoint::PointZM(PointZM::new(72.0, 64.0, 10.0, 11.0, Some(4326)));
        assert_eq!(
            point_zm.geometry_type(),
            GeometryType::Point as u32 | Dimension::ZM
        );
        assert_eq!(point_zm.srid(), Some(4326));
    }
}
