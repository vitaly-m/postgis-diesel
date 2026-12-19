use crate::{
    ewkb::{EwkbSerializable, GeometryType},
    points::WirePoint,
    types::*,
};

use crate::write_to_read_from_sql::{EwkbReader, ReadFromSql, WriteToSql};

/// Single variant table for `GeometryContainer`: the seven geometry shapes,
/// in declaration order. Every per-variant dispatch on the container is
/// generated from this one table: `geometry_container_dispatch!` expands to
/// the 7-arm match for a delegating method, handing each variant's call to
/// the identically-named method of its inner geometry. It backs the
/// `dimension`, `geometry_type`, `srid` and `ewkb_len` dispatches, so the
/// variant list is spelled exactly once.
macro_rules! geometry_container_dispatch {
    ($self:expr, $method:ident) => {
        match $self {
            GeometryContainer::Point(g) => g.$method(),
            GeometryContainer::LineString(g) => g.$method(),
            GeometryContainer::Polygon(g) => g.$method(),
            GeometryContainer::MultiPoint(g) => g.$method(),
            GeometryContainer::MultiLineString(g) => g.$method(),
            GeometryContainer::MultiPolygon(g) => g.$method(),
            GeometryContainer::GeometryCollection(g) => g.$method(),
        }
    };
}

impl<P> GeometryContainer<P>
where
    P: PointT,
{
    pub fn dimension(&self) -> u32 {
        geometry_container_dispatch!(self, dimension)
    }
}

impl<P> EwkbSerializable for GeometryContainer<P>
where
    P: PointT,
{
    fn expected_geometry_variant(geometry_type_hint: u32) -> GeometryType {
        geometry_type_hint.into()
    }

    fn geometry_type(&self) -> u32 {
        geometry_container_dispatch!(self, geometry_type)
    }

    fn srid(&self) -> Option<u32> {
        geometry_container_dispatch!(self, srid)
    }
}

impl<P> WriteToSql for GeometryContainer<P>
where
    P: PointT,
{
    fn write_to_sql<W>(&self, _include_srid: bool, out: &mut W) -> Result<(), std::io::Error>
    where
        W: std::io::Write,
    {
        // In this case, we are NOT writing the header, hence we are
        // overwriting the default method of the `WriteToSql` trait
        self.write_body(out)
    }

    fn write_body<Writer>(&self, out: &mut Writer) -> Result<(), std::io::Error>
    where
        Writer: std::io::Write,
    {
        match self {
            GeometryContainer::Point(g) => g.write_to_sql(true, out),
            GeometryContainer::MultiPoint(g) => g.write_to_sql(true, out),
            GeometryContainer::LineString(g) => g.write_to_sql(true, out),
            GeometryContainer::MultiLineString(g) => g.write_to_sql(true, out),
            GeometryContainer::Polygon(g) => g.write_to_sql(true, out),
            GeometryContainer::MultiPolygon(g) => g.write_to_sql(true, out),
            GeometryContainer::GeometryCollection(g) => g.write_to_sql(true, out),
        }
    }

    fn ewkb_len(&self) -> usize {
        geometry_container_dispatch!(self, ewkb_len)
    }
}

impl<P> ReadFromSql for GeometryContainer<P>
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
        Ok(match GeometryType::from(header.g_type) {
            GeometryType::Point => {
                GeometryContainer::Point(P::read_body::<Endianness>(header, reader)?)
            }
            GeometryType::MultiPoint => GeometryContainer::MultiPoint(
                MultiPoint::<P>::read_body::<Endianness>(header, reader)?,
            ),
            GeometryType::LineString => GeometryContainer::LineString(
                LineString::<P>::read_body::<Endianness>(header, reader)?,
            ),
            GeometryType::MultiLineString => {
                GeometryContainer::MultiLineString(MultiLineString::<P>::read_body::<Endianness>(
                    header, reader,
                )?)
            }
            GeometryType::Polygon => {
                GeometryContainer::Polygon(Polygon::<P>::read_body::<Endianness>(header, reader)?)
            }
            GeometryType::MultiPolygon => GeometryContainer::MultiPolygon(
                MultiPolygon::<P>::read_body::<Endianness>(header, reader)?,
            ),
            GeometryType::GeometryCollection => {
                GeometryContainer::GeometryCollection(GeometryCollection::<P>::read_body::<
                    Endianness,
                >(header, reader)?)
            }
        })
    }
}
