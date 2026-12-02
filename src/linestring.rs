use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};

use crate::points::{Dimension, WirePoint};
use crate::write_to_read_from_sql::{ewkb_point_body_len, EwkbReader, ReadFromSql, WriteToSql};
use crate::{
    ewkb::{EwkbSerializable, GeometryType},
    types::{LineString, PointT},
};

impl<P> EwkbSerializable for LineString<P>
where
    P: PointT,
{
    fn expected_geometry_variant(_: u32) -> GeometryType {
        GeometryType::LineString
    }

    fn geometry_type(&self) -> u32 {
        GeometryType::LineString as u32 | self.dimension()
    }

    fn srid(&self) -> Option<u32> {
        self.srid
    }
}

impl<P> LineString<P>
where
    P: PointT,
{
    pub fn new(srid: Option<u32>) -> Self {
        Self::with_capacity(srid, 0)
    }

    pub fn with_capacity(srid: Option<u32>, cap: usize) -> Self {
        LineString {
            points: Vec::with_capacity(cap),
            srid,
        }
    }

    /// Adds a point to the linestring.
    ///
    /// # Arguments
    ///
    /// * `point` - The point to add.
    ///
    /// # Errors
    ///
    /// * `IncompatibleSpatialReferenceSystemIdentifier` - If the point's SRID does not match the linestring's SRID.
    ///
    pub fn add_point(&mut self, point: P) -> Result<&mut Self, crate::errors::Error> {
        if point.srid() != self.srid {
            return Err(
                crate::errors::Error::IncompatibleSpatialReferenceSystemIdentifier {
                    expected: self.srid,
                    actual: point.srid(),
                },
            );
        }

        self.points.push(point);
        Ok(self)
    }

    pub fn add_points(
        &mut self,
        points: impl IntoIterator<Item = P>,
    ) -> Result<&mut Self, crate::errors::Error> {
        for point in points {
            self.add_point(point)?;
        }
        Ok(self)
    }

    pub fn dimension(&self) -> u32 {
        let mut dimension = Dimension::NONE;
        if let Some(point) = self.points.first() {
            dimension |= point.dimension();
        }
        dimension
    }
}

impl<P> ReadFromSql for LineString<P>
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
        // from the header; coordinates are decoded in a single bounds-checked
        // slice; points are constructed directly (struct literals).
        if let Some(expected_flags) = P::expected_dimension_flags() {
            if header.g_type & (Dimension::Z | Dimension::M) == expected_flags {
                let stride = 16 + usize::from(has_z) * 8 + usize::from(has_m) * 8;
                // Overflow-guard the product itself: `take` only checks `pos + n`.
                let payload_len = (len as usize).checked_mul(stride).ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "failed to fill whole buffer",
                    )
                })?;
                let payload = reader.take(payload_len)?;
                let mut ls = LineString::with_capacity(header.srid, len as usize);
                for chunk in payload.chunks_exact(stride) {
                    let x = Endianness::read_f64(&chunk[0..8]);
                    let y = Endianness::read_f64(&chunk[8..16]);
                    let mut z = None;
                    let mut m = None;
                    let mut offset = 16;
                    if has_z {
                        z = Some(Endianness::read_f64(&chunk[offset..offset + 8]));
                        offset += 8;
                    }
                    if has_m {
                        m = Some(Endianness::read_f64(&chunk[offset..offset + 8]));
                    }
                    ls.points.push(P::from_wire(x, y, z, m, header.srid));
                }
                debug_assert_eq!(ls.srid, header.srid);
                return Ok(ls);
            }
        }

        // Legacy per-point path: header/point dimension mismatch (e.g. 2D header
        // for PointZ) or a runtime-dimension type (AnyPoint) — identical to the
        // pre-fast-path behavior.
        let mut ls = LineString::with_capacity(header.srid, len as usize);
        for _i in 0..len {
            ls.add_point(P::read_body::<Endianness>(header, reader)?)
                .unwrap();
        }
        Ok(ls)
    }
}

impl<P> WriteToSql for LineString<P>
where
    P: PointT,
{
    fn write_body<Writer>(&self, out: &mut Writer) -> Result<(), std::io::Error>
    where
        Writer: std::io::Write,
    {
        // size and points
        out.write_u32::<LittleEndian>(self.points.len() as u32)?;
        for point in self.points.iter() {
            point.write_body::<Writer>(out)?;
        }
        Ok(())
    }

    fn ewkb_len(&self) -> usize {
        self.ewkb_header_len() + 4 + self.points.iter().map(ewkb_point_body_len).sum::<usize>()
    }
}
