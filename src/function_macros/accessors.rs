/// Scalar accessor functions ("Accessors + SRID" section, 20 declarations).
///
/// All geometry arguments are `Geometry`; coordinate `ST_M`/`ST_Z`
/// are `Float8`. `ST_CoordDim`, `ST_NDims`, `ST_Zmflag` return `SmallInt`:
/// PostGIS 3.3 returns `smallint` for them (2 bytes) and `diesel` refuses to
/// decode them as `Integer` ("Was a SmallInt expression accidentally
/// marked as Integer?"), so the normative spec table (Integer for
/// CoordDim/NDims) was corrected to the actual database type. `sql_name`
/// values are the real PostGIS names.
#[doc(hidden)]
#[macro_export]
macro_rules! accessors_fns {
    ($flag:tt) => {
        //Accessors + SRID**************************************************************************

        diesel::define_sql_function! {
            /// Return the coordinate dimension of a geometry (2, 3 or 4).
            ///
            /// SQL: `ST_CoordDim`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_coord_dim;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_coord_dim(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_CoordDim"]
            fn st_coord_dim(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::SmallInt);
        }

        diesel::define_sql_function! {
            /// Return the topological dimension of a geometry (point=0, line=1, polygon=2).
            ///
            /// SQL: `ST_Dimension`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_dimension;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_dimension(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Dimension"]
            fn st_dimension(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the geometry's type, such as ST_Point or ST_Polygon.
            ///
            /// SQL: `ST_GeometryType`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geometry_type;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geometry_type(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_GeometryType"]
            fn st_geometry_type(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Return true if a LineString's start and end points are coincident (a Point returns true).
            ///
            /// SQL: `ST_IsClosed`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_closed;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_closed(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_IsClosed"]
            fn st_is_closed(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if the geometry is a collection of some kind.
            ///
            /// SQL: `ST_IsCollection`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_collection;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_collection(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_IsCollection"]
            fn st_is_collection(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if this geometry contains no elements.
            ///
            /// SQL: `ST_IsEmpty`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_empty;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_empty(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_IsEmpty"]
            fn st_is_empty(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if a LineString is closed and simple (linear features only).
            ///
            /// SQL: `ST_IsRing`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_ring;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_ring(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_IsRing"]
            fn st_is_ring(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if the geometry has no anomalous geometric points, such as self-intersection.
            ///
            /// SQL: `ST_IsSimple`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_simple;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_simple(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_IsSimple"]
            fn st_is_simple(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return the M coordinate of a point, or NULL if not available.
            ///
            /// SQL: `ST_M`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_M"]
            fn st_m(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Return the number of bytes used by a geometry (its memory footprint).
            ///
            /// SQL: `ST_MemSize`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_mem_size;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_mem_size(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_MemSize"]
            fn st_mem_size(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the coordinate dimension of the geometry taking into account M (2, 3 or 4).
            ///
            /// SQL: `ST_NDims`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_ndims;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_ndims(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_NDims"]
            fn st_ndims(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::SmallInt);
        }

        diesel::define_sql_function! {
            /// Return the number of points (vertices) in a geometry.
            ///
            /// SQL: `ST_NPoints`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_npoints;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_npoints(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_NPoints"]
            fn st_npoints(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of rings in a polygonal geometry.
            ///
            /// SQL: `ST_NRings`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_nrings;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_nrings(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_NRings"]
            fn st_nrings(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of geometries in a collection (1 for a non-collection).
            ///
            /// SQL: `ST_NumGeometries`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_num_geometries;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_num_geometries(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_NumGeometries"]
            fn st_num_geometries(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of interior rings in a polygonal geometry.
            ///
            /// SQL: `ST_NumInteriorRing`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_num_interior_ring;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_num_interior_ring(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_NumInteriorRing"]
            fn st_num_interior_ring(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of interior rings in a polygonal geometry (alias of ST_NumInteriorRing).
            ///
            /// SQL: `ST_NumInteriorRings`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_num_interior_rings;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_num_interior_rings(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_NumInteriorRings"]
            fn st_num_interior_rings(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of points in a LINESTRING (NULL for non-linear inputs).
            ///
            /// SQL: `ST_NumPoints`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_num_points;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_num_points(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_NumPoints"]
            fn st_num_points(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the value of the spatial reference identifier (SRID) for a geometry.
            ///
            /// SQL: `ST_SRID`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_srid(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_SRID"]
            fn st_srid(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the Z coordinate of a point, or NULL if not available.
            ///
            /// SQL: `ST_Z`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_z;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_z(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Z"]
            fn st_z(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Return the ZM coordinate flag (0=XY, 1=XYM, 2=XYZ, 3=XYZM).
            ///
            /// SQL: `ST_Zmflag`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_zmflag;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_zmflag(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Zmflag"]
            fn st_zmflag(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::SmallInt);
        }
    };
}
