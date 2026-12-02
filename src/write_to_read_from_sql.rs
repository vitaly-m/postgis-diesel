//! Submodule defining the WriteToSql ReadFromSql private traits.

use byteorder::{BigEndian, LittleEndian};

use crate::ewkb::{EwkbHeader, EwkbSerializable, BIG_ENDIAN};

pub trait WriteToSql: EwkbSerializable {
    fn write_to_sql<Writer>(
        &self,
        include_srid: bool,
        out: &mut Writer,
    ) -> Result<(), std::io::Error>
    where
        Writer: std::io::Write,
    {
        self.write_header(include_srid, out)?;
        self.write_body(out)
    }

    fn write_body<Writer>(&self, out: &mut Writer) -> Result<(), std::io::Error>
    where
        Writer: std::io::Write;

    /// Exact byte length of the EWKB `write_to_sql(true, ..)` produces for
    /// this value (header plus body). Used by the SQLite `ToSql`
    /// implementations to pre-size the blob buffer with a single allocation.
    fn ewkb_len(&self) -> usize;

    /// Byte length of the header `write_header(true, ..)` emits: endianness
    /// byte, geometry type, and the SRID when this value carries one. The
    /// header length does not depend on the concrete geometry dimensions —
    /// `dimension()` only ORs bits into the fixed-width type word.
    fn ewkb_header_len(&self) -> usize {
        1 + 4 + usize::from(self.srid().is_some()) * 4
    }

    /// Byte length of `write_body` alone: `ewkb_len` minus this value's own
    /// header. Composite writers use it for children serialized with
    /// `write_to_sql(false, ..)`, whose header is always the 5-byte SRID-less
    /// one: `5 + child.ewkb_body_len()`.
    fn ewkb_body_len(&self) -> usize {
        self.ewkb_len() - self.ewkb_header_len()
    }
}

/// Exact byte length of a point body (`points::write_body`): the X/Y pair
/// plus 8 bytes for each of Z/M that the point carries.
pub(crate) fn ewkb_point_body_len<P: crate::types::PointT>(point: &P) -> usize {
    16 + usize::from(point.get_z().is_some()) * 8 + usize::from(point.get_m().is_some()) * 8
}

/// Bounds-checked slice cursor for the EWKB read path (replaces
/// `std::io::Cursor`). `take(n)` performs a single bounds check for `n`
/// bytes; a shortage is reported as `ErrorKind::UnexpectedEof`, the same
/// kind `read_exact` on a cursor produced. Scalar reads keep working via
/// the `io::Read` impl, so bodies migrate mechanically; fast paths decode
/// from `take` subslices.
pub struct EwkbReader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> EwkbReader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    /// Returns the next `n` bytes and advances the position, with one
    /// bounds check. Errors with `ErrorKind::UnexpectedEof` when fewer
    /// than `n` bytes remain.
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], std::io::Error> {
        let eof = || {
            std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "failed to fill whole buffer",
            )
        };
        let end = self.pos.checked_add(n).ok_or_else(eof)?;
        if end > self.bytes.len() {
            return Err(eof());
        }
        let slice = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(slice)
    }
}

impl std::io::Read for EwkbReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, std::io::Error> {
        let n = buf.len().min(self.bytes.len() - self.pos);
        buf[..n].copy_from_slice(&self.bytes[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}

pub trait ReadFromSql: Sized + EwkbSerializable {
    fn read_from_sql(bytes: &[u8]) -> Result<Self, std::io::Error> {
        let mut reader = EwkbReader::new(bytes);
        // `take` stays live on every build: fast paths use it from 3.3 on.
        let endianness = reader.take(1)?[0];
        if endianness == BIG_ENDIAN {
            let header = Self::read_header::<BigEndian, _>(&mut reader)?;
            Self::read_body::<BigEndian>(
                header.expect(Self::expected_geometry_variant(header.g_type))?,
                &mut reader,
            )
        } else {
            let header = Self::read_header::<LittleEndian, _>(&mut reader)?;
            Self::read_body::<LittleEndian>(
                header.expect(Self::expected_geometry_variant(header.g_type))?,
                &mut reader,
            )
        }
    }

    fn read_body<Endianness>(
        header: EwkbHeader,
        reader: &mut EwkbReader,
    ) -> Result<Self, std::io::Error>
    where
        Endianness: byteorder::ByteOrder;
}

#[cfg(test)]
mod test {
    use super::ReadFromSql;
    use super::WriteToSql;
    use crate::types::MultiLineString;
    use crate::types::{Point, PointM, PointZ, PointZM};

    #[test]
    fn test_encode_decode_point() {
        let point = Point::new(1.0, 2.0, None);
        let mut buffer = Vec::new();
        point.write_to_sql(true, &mut buffer).unwrap();
        let decoded_point = Point::read_from_sql(&buffer).unwrap();
        assert_eq!(point, decoded_point);
    }

    #[test]
    fn test_encode_decode_pointz() {
        let point = PointZ::new(1.0, 2.0, 3.0, None);
        let mut buffer = Vec::new();
        point.write_to_sql(true, &mut buffer).unwrap();
        let decoded_point = PointZ::read_from_sql(&buffer).unwrap();
        assert_eq!(point, decoded_point);
    }

    #[test]
    fn test_encode_decode_pointm() {
        let point = PointM::new(1.0, 2.0, 3.0, None);
        let mut buffer = Vec::new();
        point.write_to_sql(true, &mut buffer).unwrap();
        let decoded_point = PointM::read_from_sql(&buffer).unwrap();
        assert_eq!(point, decoded_point);
    }

    #[test]
    fn test_encode_decode_pointzm() {
        let point = PointZM::new(1.0, 2.0, 3.0, 4.0, None);
        let mut buffer = Vec::new();
        point.write_to_sql(true, &mut buffer).unwrap();
        let decoded_point = PointZM::read_from_sql(&buffer).unwrap();
        assert_eq!(point, decoded_point);
    }

    #[test]
    fn test_encode_decode_anypoint() {
        // Test 2D point
        let anypoint_2d = crate::types::AnyPoint::Point(Point::new(1.0, 2.0, Some(4326)));
        let mut buffer = Vec::new();
        anypoint_2d.write_to_sql(true, &mut buffer).unwrap();
        let decoded_anypoint = crate::types::AnyPoint::read_from_sql(&buffer).unwrap();
        assert_eq!(anypoint_2d, decoded_anypoint);

        // Test 3D point
        let anypoint_3d = crate::types::AnyPoint::PointZ(PointZ::new(1.0, 2.0, 3.0, Some(4326)));
        let mut buffer = Vec::new();
        anypoint_3d.write_to_sql(true, &mut buffer).unwrap();
        let decoded_anypoint = crate::types::AnyPoint::read_from_sql(&buffer).unwrap();
        assert_eq!(anypoint_3d, decoded_anypoint);

        // Test M point
        let anypoint_m = crate::types::AnyPoint::PointM(PointM::new(1.0, 2.0, 3.0, Some(4326)));
        let mut buffer = Vec::new();
        anypoint_m.write_to_sql(true, &mut buffer).unwrap();
        let decoded_anypoint = crate::types::AnyPoint::read_from_sql(&buffer).unwrap();
        assert_eq!(anypoint_m, decoded_anypoint);

        // Test 4D point
        let anypoint_4d =
            crate::types::AnyPoint::PointZM(PointZM::new(1.0, 2.0, 3.0, 4.0, Some(4326)));
        let mut buffer = Vec::new();
        anypoint_4d.write_to_sql(true, &mut buffer).unwrap();
        let decoded_anypoint = crate::types::AnyPoint::read_from_sql(&buffer).unwrap();
        assert_eq!(anypoint_4d, decoded_anypoint);
    }

    #[test]
    fn test_encode_decode_linestring() {
        let point1 = Point::new(1.0, 2.0, None);
        let point2 = Point::new(3.0, 4.0, None);
        let mut linestring = crate::types::LineString::new(None);
        linestring.add_point(point1).unwrap();
        linestring.add_point(point2).unwrap();
        let mut buffer = Vec::new();
        linestring.write_to_sql(true, &mut buffer).unwrap();
        let decoded_linestring = crate::types::LineString::read_from_sql(&buffer).unwrap();
        assert_eq!(linestring, decoded_linestring);
    }

    #[test]
    fn test_encode_decode_empty_multi_line_string() {
        let multiline: MultiLineString<Point> = MultiLineString::new(Some(4326));
        let mut buffer = Vec::new();
        multiline.write_to_sql(true, &mut buffer).unwrap();
        let decoded_multiline = crate::types::MultiLineString::read_from_sql(&buffer).unwrap();
        assert_eq!(multiline, decoded_multiline);
    }

    #[test]
    fn test_encode_decode_multi_line_string() {
        let point1 = Point::new(1.0, 2.0, Some(4326));
        let point2 = Point::new(3.0, 4.0, Some(4326));

        let mut multiline: MultiLineString<Point> = MultiLineString::new(Some(4326));
        multiline.add_points([point1, point2]).unwrap();
        multiline.add_points([point1, point2]).unwrap();

        let mut buffer = Vec::new();
        multiline.write_to_sql(true, &mut buffer).unwrap();
        let decoded_multiline = crate::types::MultiLineString::read_from_sql(&buffer).unwrap();
        assert_eq!(multiline, decoded_multiline);
    }
}
