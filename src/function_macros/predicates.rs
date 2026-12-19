/// Distance-based predicate functions — `ST_DWithin` family and orientation
/// (5 declarations / 5 SQL names,
/// specs/postgis-sql-functions/spec.md:296-316). `sql_name` values are the
/// real PostGIS names.
#[doc(hidden)]
#[macro_export]
macro_rules! predicates_fns {
    ($flag:tt) => {
        //Distance-based predicates

        diesel::define_sql_function! {
            /// Tests if the 3D distance between two geometries is fully within a given distance.
            ///
            /// SQL: `ST_3DDFullyWithin`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3dd_fully_within;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3dd_fully_within(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_3DDFullyWithin"]
            fn st_3dd_fully_within(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if the 3D distance between two geometries is within a given distance.
            ///
            /// SQL: `ST_3DDWithin`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3dd_within;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3dd_within(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_3DDWithin"]
            fn st_3dd_within(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if the distance between two geometries is fully within a given distance.
            ///
            /// SQL: `ST_DFullyWithin`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_d_fully_within;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_d_fully_within(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_DFullyWithin"]
            fn st_d_fully_within(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if all rings of a polygon are counter-clockwise oriented.
            ///
            /// SQL: `ST_IsPolygonCCW`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_polygon_ccw;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_polygon_ccw(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_IsPolygonCCW"]
            fn st_is_polygon_ccw(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if all rings of a polygon are clockwise oriented.
            ///
            /// SQL: `ST_IsPolygonCW`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_polygon_cw;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_polygon_cw(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_IsPolygonCW"]
            fn st_is_polygon_cw(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }
    };
}
