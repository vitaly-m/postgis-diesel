/// Scalar measurement completion — `ST_NumPatches`,
/// `ST_Length2DSpheroid` (2 declarations / 2 SQL names).
/// `sql_name` values are the
/// real PostGIS names. `st_length_2d_spheroid` binds the spheroid WKT as
/// `Text` (mirroring the scalar-module `st_length_spheroid`) —
/// pass it as a SQL literal on PostGIS 3.3.
#[doc(hidden)]
#[macro_export]
macro_rules! measures2_fns {
    ($flag:tt) => {
        //Measurement completion

        diesel::define_sql_function! {
            /// Spheroidal 2D length of a lon/lat LINESTRING (meters).
            ///
            /// Note: PostGIS 3.3 has no implicit `text -> spheroid` cast, so a
            /// bind parameter of type `Text` does not resolve; pass the spheroid
            /// as a SQL literal.
            ///
            /// SQL: `ST_Length2DSpheroid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_length_2d_spheroid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_length_2d_spheroid(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<diesel::sql_types::Text>("'WGS 84'"));
            /// ```
            #[sql_name="ST_Length2DSpheroid"]
            fn st_length_2d_spheroid(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                spheroid: ::diesel::sql_types::Text
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Returns the number of patches (facets) of a curve polygon (CURVEPOLYGON).
            ///
            /// SQL: `ST_NumPatches`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_num_patches;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_num_patches(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_NumPatches"]
            fn st_num_patches(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }
    };
}
