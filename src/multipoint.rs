use crate::write_to_read_from_sql::{EwkbReader, ReadFromSql, WriteToSql};
use crate::{
    ewkb::{EwkbSerializable, GeometryType},
    points::{Dimension, WirePoint},
    types::*,
};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};

impl<P> MultiPoint<P>
where
    P: PointT,
{
    pub fn new(srid: Option<u32>) -> Self {
        Self::with_capacity(srid, 0)
    }

    pub fn with_capacity(srid: Option<u32>, cap: usize) -> Self {
        MultiPoint {
            points: Vec::with_capacity(cap),
            srid,
        }
    }

    pub fn add_point(&mut self, point: P) -> &mut Self {
        self.points.push(point);
        self
    }

    pub fn add_points(&mut self, points: impl IntoIterator<Item = P>) -> &mut Self {
        for point in points {
            self.points.push(point);
        }
        self
    }

    pub fn dimension(&self) -> u32 {
        let mut dimension = Dimension::NONE;
        if let Some(point) = self.points.first() {
            dimension |= point.dimension();
        }
        dimension
    }
}

impl<P> EwkbSerializable for MultiPoint<P>
where
    P: PointT,
{
    fn expected_geometry_variant(_: u32) -> GeometryType {
        GeometryType::MultiPoint
    }

    fn geometry_type(&self) -> u32 {
        let mut g_type = GeometryType::MultiPoint as u32;
        if let Some(point) = self.points.first() {
            g_type |= point.dimension();
        }
        g_type
    }

    fn srid(&self) -> Option<u32> {
        self.srid
    }
}

impl<P> ReadFromSql for MultiPoint<P>
where
    P: WirePoint,
{
    fn read_body<Endianness>(
        header: crate::ewkb::EwkbHeader,
        reader: &mut EwkbReader,
    ) -> Result<Self, std::io::Error>
    where
        Endianness: byteorder::ByteOrder,
    {
        let len = reader.read_u32::<Endianness>()?;
        let has_z = header.g_type & Dimension::Z == Dimension::Z;
        let has_m = header.g_type & Dimension::M == Dimension::M;

        // Geometry-level fast path: Z/M presence and stride are computed once
        // from the header; points are decoded in a single bounds-checked slice
        // (each point carries a 5-byte endianness+type prefix).
        if let Some(expected_flags) = P::expected_dimension_flags() {
            if header.g_type & (Dimension::Z | Dimension::M) == expected_flags {
                let stride = 5 + 16 + usize::from(has_z) * 8 + usize::from(has_m) * 8;
                let payload_len = (len as usize).checked_mul(stride).ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "failed to fill whole buffer",
                    )
                })?;
                let payload = reader.take(payload_len)?;
                let mut mp = MultiPoint::with_capacity(header.srid, len as usize);
                for chunk in payload.chunks_exact(stride) {
                    let coords = &chunk[5..];
                    let x = Endianness::read_f64(&coords[0..8]);
                    let y = Endianness::read_f64(&coords[8..16]);
                    let mut z = None;
                    let mut m = None;
                    let mut offset = 16;
                    if has_z {
                        z = Some(Endianness::read_f64(&coords[offset..offset + 8]));
                        offset += 8;
                    }
                    if has_m {
                        m = Some(Endianness::read_f64(&coords[offset..offset + 8]));
                    }
                    mp.points.push(P::from_wire(x, y, z, m, header.srid));
                }
                debug_assert_eq!(mp.srid, header.srid);
                return Ok(mp);
            }
        }

        // Legacy per-point path: header/point dimension mismatch or a
        // runtime-dimension type (AnyPoint) — identical to the pre-fast-path
        // behavior.
        let mut mp = MultiPoint::with_capacity(header.srid, len as usize);
        for _i in 0..len {
            // skip 1 byte for byte order and 4 bytes for point type
            reader.read_u8()?;
            reader.read_u32::<Endianness>()?;
            mp.add_point(P::read_body::<Endianness>(header, reader)?);
        }
        Ok(mp)
    }
}

impl<P> WriteToSql for MultiPoint<P>
where
    P: PointT,
{
    fn write_body<Writer>(&self, out: &mut Writer) -> Result<(), std::io::Error>
    where
        Writer: std::io::Write,
    {
        out.write_u32::<LittleEndian>(self.points.len() as u32)?;
        for point in self.points.iter() {
            point.write_to_sql::<Writer>(false, out)?;
        }
        Ok(())
    }

    fn ewkb_len(&self) -> usize {
        self.ewkb_header_len()
            + 4
            + self
                .points
                .iter()
                .map(|point| 5 + point.ewkb_body_len())
                .sum::<usize>()
    }
}
