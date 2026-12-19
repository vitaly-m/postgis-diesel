/// Scalar measurement functions ("Measurement" section, 23 declarations / 19 SQL names).
///
/// Generic over `G: GeoType` — `ST_Area`, `ST_Length`, `ST_Perimeter`,
/// `ST_Distance`, `ST_Azimuth` (design D3); the remaining arguments are
/// `Geometry` (PostGIS 3.3 accepts geometry only for them), return `Float8`.
/// Non-geometry arguments (`spheroid: Text`, `densify_frac: Float8`) keep
/// their own nullability. `sql_name` — real PostGIS names (`ST_*`); at step
/// 3.1 they were `__stub_<SQL>` placeholders so the integration test failed
/// on behavior before implementation.
#[doc(hidden)]
#[macro_export]
macro_rules! measures_fns {
    ($flag:tt) => {
        //Measurement*******************************************************************************

        diesel::define_sql_function! {
            /// Angle between two lines (radians, oriented clockwise from line1 to line2).
            #[sql_name="ST_Angle"]
            fn st_angle(
                line1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                line2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Angle at the second of three points (radians).
            #[sql_name="ST_Angle"]
            fn st_angle_3pts(
                pt1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                pt2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                pt3: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Angle between two lines defined by four points (radians).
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
            #[sql_name="ST_Area"]
            fn st_area<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Azimuth from origin to target (radians, clockwise from north).
            #[sql_name="ST_Azimuth"]
            fn st_azimuth<G: $crate::sql_types::GeoType>(
                origin: $crate::geo_nul!($flag, G),
                target: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// 2D distance between two geometries/geographies.
            #[sql_name="ST_Distance"]
            fn st_distance<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Spherical distance treating coordinates as lon/lat on a sphere (meters).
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
            /// as a SQL literal (see Risks in design.md).
            #[sql_name="ST_DistanceSpheroid"]
            fn st_distance_spheroid(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                spheroid: ::diesel::sql_types::Text
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Discrete Fréchet distance between two geometries.
            #[sql_name="ST_FrechetDistance"]
            fn st_frechet_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Discrete Fréchet distance with densification fraction.
            #[sql_name="ST_FrechetDistance"]
            fn st_frechet_distance_densify(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                densify_frac: ::diesel::sql_types::Float8
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Hausdorff distance between two geometries.
            #[sql_name="ST_HausdorffDistance"]
            fn st_hausdorff_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Hausdorff distance with densification fraction.
            #[sql_name="ST_HausdorffDistance"]
            fn st_hausdorff_distance_densify(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                densify_frac: ::diesel::sql_types::Float8
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// 2D length of a linear geometry/geography.
            #[sql_name="ST_Length"]
            fn st_length<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// 2D length of a linear geometry (explicit 2D form).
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
            /// as a SQL literal (see Risks in design.md).
            #[sql_name="ST_LengthSpheroid"]
            fn st_length_spheroid(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                spheroid: ::diesel::sql_types::Text
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Maximum 2D distance between two geometries.
            #[sql_name="ST_MaxDistance"]
            fn st_max_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Minimum clearance of a geometry.
            #[sql_name="ST_MinimumClearance"]
            fn st_minimum_clearance(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Perimeter of a polygonal geometry/geography.
            #[sql_name="ST_Perimeter"]
            fn st_perimeter<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// 2D perimeter of a polygonal geometry.
            #[sql_name="ST_Perimeter2D"]
            fn st_perimeter_2d(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// True 3D distance between two geometries.
            #[sql_name="ST_3DDistance"]
            fn st_3d_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// True 3D length of a linear geometry.
            #[sql_name="ST_3DLength"]
            fn st_3d_length(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// True 3D perimeter of a polygonal geometry.
            #[sql_name="ST_3DPerimeter"]
            fn st_3d_perimeter(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Maximum 3D distance between two geometries.
            #[sql_name="ST_3DMaxDistance"]
            fn st_3d_max_distance(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }
    };
}
