/// Scalar measurement functions ("Measurement" section, 23 declarations / 19 SQL names).
///
/// Generic over `G: GeoType` — `ST_Area`, `ST_Length`, `ST_Perimeter`,
/// `ST_Distance`, `ST_Azimuth`; the remaining arguments are
/// `Geometry` (PostGIS 3.3 accepts geometry only for them), return `Float8`.
/// Non-geometry arguments (`spheroid: Text`, `densify_frac: Float8`) keep
/// their own nullability. `sql_name` — real PostGIS names (`ST_*`).
#[doc(hidden)]
#[macro_export]
macro_rules! measures_fns {
    ($flag:tt) => {
        //Measurement*******************************************************************************

        diesel::define_sql_function! {
            /// Angle between two lines (radians, oriented clockwise from line1 to line2).
            ///
            /// SQL: `ST_Angle`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_angle;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_angle(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Angle"]
            fn st_angle(
                line1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                line2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Angle at the second of three points (radians).
            ///
            /// SQL: `ST_Angle`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_angle_3pts;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_angle_3pts(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Angle"]
            fn st_angle_3pts(
                pt1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                pt2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                pt3: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Angle between two lines defined by four points (radians).
            ///
            /// SQL: `ST_Angle`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_angle_4pts;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_angle_4pts(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Angle"]
            fn st_angle_4pts(
                pt1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                pt2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                pt3: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                pt4: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Area of a polygonal geometry/geography.
            ///
            /// SQL: `ST_Area`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_area;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_area(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Area"]
            fn st_area<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Azimuth from origin to target (radians, clockwise from north).
            ///
            /// SQL: `ST_Azimuth`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_azimuth;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_azimuth(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Azimuth"]
            fn st_azimuth<G: $crate::sql_types::GeoType>(
                origin: $crate::geo_nul!($flag, G),
                target: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// 2D distance between two geometries/geographies.
            ///
            /// SQL: `ST_Distance`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_distance;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_distance(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Distance"]
            fn st_distance<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Spherical distance treating coordinates as lon/lat on a sphere (meters).
            ///
            /// SQL: `ST_DistanceSphere`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_distance_sphere;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_distance_sphere(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_DistanceSphere"]
            fn st_distance_sphere(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Spheroidal distance between two lon/lat geometries (meters).
            ///
            /// Note: PostGIS 3.3 has no implicit `text -> spheroid` cast, so a
            /// bind parameter of type `Text` does not resolve; pass the spheroid
            /// as a SQL literal.
            ///
            /// SQL: `ST_DistanceSpheroid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_distance_spheroid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_distance_spheroid(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "WGS 84");
            /// ```
            #[sql_name="ST_DistanceSpheroid"]
            fn st_distance_spheroid(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                spheroid: ::diesel::sql_types::Text
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Discrete Fréchet distance between two geometries.
            ///
            /// SQL: `ST_FrechetDistance`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_frechet_distance;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_frechet_distance(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_FrechetDistance"]
            fn st_frechet_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Discrete Fréchet distance with densification fraction.
            ///
            /// SQL: `ST_FrechetDistance`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_frechet_distance_densify;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_frechet_distance_densify(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 0.25);
            /// ```
            #[sql_name="ST_FrechetDistance"]
            fn st_frechet_distance_densify(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                densify_frac: ::diesel::sql_types::Float8
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Hausdorff distance between two geometries.
            ///
            /// SQL: `ST_HausdorffDistance`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_hausdorff_distance;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_hausdorff_distance(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_HausdorffDistance"]
            fn st_hausdorff_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Hausdorff distance with densification fraction.
            ///
            /// SQL: `ST_HausdorffDistance`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_hausdorff_distance_densify;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_hausdorff_distance_densify(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 0.25);
            /// ```
            #[sql_name="ST_HausdorffDistance"]
            fn st_hausdorff_distance_densify(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                densify_frac: ::diesel::sql_types::Float8
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// 2D length of a linear geometry/geography.
            ///
            /// SQL: `ST_Length`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_length;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_length(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Length"]
            fn st_length<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// 2D length of a linear geometry (explicit 2D form).
            ///
            /// SQL: `ST_Length2D`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_length_2d;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_length_2d(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Length2D"]
            fn st_length_2d(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Spheroidal length of a lon/lat linear geometry (meters).
            ///
            /// Note: PostGIS 3.3 has no implicit `text -> spheroid` cast, so a
            /// bind parameter of type `Text` does not resolve; pass the spheroid
            /// as a SQL literal.
            ///
            /// SQL: `ST_LengthSpheroid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_length_spheroid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_length_spheroid(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "WGS 84");
            /// ```
            #[sql_name="ST_LengthSpheroid"]
            fn st_length_spheroid(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                spheroid: ::diesel::sql_types::Text
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Maximum 2D distance between two geometries.
            ///
            /// SQL: `ST_MaxDistance`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_max_distance;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_max_distance(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_MaxDistance"]
            fn st_max_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Minimum clearance of a geometry.
            ///
            /// SQL: `ST_MinimumClearance`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_minimum_clearance;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_minimum_clearance(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_MinimumClearance"]
            fn st_minimum_clearance(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Perimeter of a polygonal geometry/geography.
            ///
            /// SQL: `ST_Perimeter`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_perimeter;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_perimeter(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Perimeter"]
            fn st_perimeter<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// 2D perimeter of a polygonal geometry.
            ///
            /// SQL: `ST_Perimeter2D`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_perimeter_2d;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_perimeter_2d(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Perimeter2D"]
            fn st_perimeter_2d(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// True 3D distance between two geometries.
            ///
            /// SQL: `ST_3DDistance`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3d_distance;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3d_distance(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_3DDistance"]
            fn st_3d_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// True 3D length of a linear geometry.
            ///
            /// SQL: `ST_3DLength`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3d_length;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3d_length(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_3DLength"]
            fn st_3d_length(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// True 3D perimeter of a polygonal geometry.
            ///
            /// SQL: `ST_3DPerimeter`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3d_perimeter;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3d_perimeter(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_3DPerimeter"]
            fn st_3d_perimeter(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Maximum 3D distance between two geometries.
            ///
            /// SQL: `ST_3DMaxDistance`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3d_max_distance;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3d_max_distance(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_3DMaxDistance"]
            fn st_3d_max_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }
    };
}
