/// Linear referencing functions — interpolated points, measures, project
/// (14 declarations / 13 SQL names, specs/postgis-sql-functions/spec.md:129-158).
/// `sql_name` values are the real PostGIS names. `ST_GeneratePoints` carries
/// two Rust names for its two arities: `st_generate_points` (area, npoints)
/// and `st_generate_points_seed` (area, npoints, seed) — design D2 suffix
/// naming. `ST_FilterByM` takes a `Bool` flag; every other declaration
/// returns `Geometry`, except `ST_InterpolatePoint`/`ST_LineLocatePoint`
/// returning `Float8` and `ST_Project` operating on and returning `Geography`.
#[doc(hidden)]
#[macro_export]
macro_rules! linear_ref_fns {
    ($flag:tt) => {
        //Linear referencing

        diesel::define_sql_function! {
            /// Returns a 3D point interpolated along a 3D line at a given fraction.
            ///
            /// SQL: `ST_3DLineInterpolatePoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3d_line_interpolate_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3d_line_interpolate_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_3DLineInterpolatePoint"]
            fn st_3d_line_interpolate_point(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometric object with start and end measures inserted.
            ///
            /// SQL: `ST_AddMeasure`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_add_measure;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_add_measure(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_AddMeasure"]
            fn st_add_measure(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Removes elements whose M value is outside the given range; the flag
            /// selects whether the endpoints are dropped too.
            ///
            /// SQL: `ST_FilterByM`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_filter_by_m;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_filter_by_m(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, true);
            /// ```
            #[sql_name="ST_FilterByM"]
            fn st_filter_by_m(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Generates a collection of random points within the given area.
            ///
            /// SQL: `ST_GeneratePoints`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_generate_points;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_generate_points(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_GeneratePoints"]
            fn st_generate_points(
                area: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                npoints: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Generates a collection of random points within the given area
            /// using an explicit random seed (reproducible).
            ///
            /// SQL: `ST_GeneratePoints`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_generate_points_seed;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_generate_points_seed(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1, 1);
            /// ```
            #[sql_name="ST_GeneratePoints"]
            fn st_generate_points_seed(
                area: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                npoints: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                seed: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the distance from the start of the line to the point
            /// projected onto the line.
            ///
            /// SQL: `ST_InterpolatePoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_interpolate_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_interpolate_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_InterpolatePoint"]
            fn st_interpolate_point(
                line: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                point: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Returns a point interpolated along a line at a given fraction
            /// of its length.
            ///
            /// SQL: `ST_LineInterpolatePoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_interpolate_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_interpolate_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_LineInterpolatePoint"]
            fn st_line_interpolate_point(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns points interpolated along a line at evenly spaced
            /// fractions; the flag selects whether endpoints are included.
            ///
            /// SQL: `ST_LineInterpolatePoints`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_interpolate_points;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_interpolate_points(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, true);
            /// ```
            #[sql_name="ST_LineInterpolatePoints"]
            fn st_line_interpolate_points(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the 2D distance from the start of the line to the point
            /// closest to it on the line.
            ///
            /// SQL: `ST_LineLocatePoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_locate_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_locate_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_LineLocatePoint"]
            fn st_line_locate_point(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Returns a substring of a line between the given fractional
            /// start and end positions.
            ///
            /// SQL: `ST_LineSubstring`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_substring;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_substring(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_LineSubstring"]
            fn st_line_substring(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the geometry at a given measure along the line, offset
            /// laterally by the given amount.
            ///
            /// SQL: `ST_LocateAlong`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_locate_along;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_locate_along(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_LocateAlong"]
            fn st_locate_along(
                geometry: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                measure: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                leftrightoffset: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the portions of a geometry whose measures fall between
            /// the given range, offset laterally by the given amount.
            ///
            /// SQL: `ST_LocateBetween`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_locate_between;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_locate_between(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_LocateBetween"]
            fn st_locate_between(
                geometry: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                frommeasure: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                tomeasure: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                leftrightoffset: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the portions of a geometry whose Z values fall between
            /// the given elevations.
            ///
            /// SQL: `ST_LocateBetweenElevations`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_locate_between_elevations;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_locate_between_elevations(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_LocateBetweenElevations"]
            fn st_locate_between_elevations(
                geometry: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                fromelevation: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                toelevation: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Projects a point on a geography by distance along an azimuth.
            ///
            /// SQL: `ST_Project`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_project;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_project(sql::<postgis_diesel::sql_types::Geography>("ST_GeogFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_Project"]
            fn st_project(
                geog: $crate::geo_nul!($flag, $crate::sql_types::Geography),
                distance: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                azimuth: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geography);
        }
    };
}
