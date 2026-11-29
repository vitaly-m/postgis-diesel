#![cfg(feature = "diesel")]
//! Макро-генератор деклараций SQL-функций с двойной nullability (design D1).
//!
//! Единый источник декларации для обеих версий модулей:
//! `geo_nul!($flag, T)` оборачивает тип в `Nullable<T>` по флагу `yes|no`,
//! групповые макросы (`legacy_fns!` и будущие `scalar_*_fns!`) разворачиваются
//! в блоки `diesel::define_sql_function!` (по одному на декларацию —
//! proc-macro diesel 2.4 парсит одну `fn` за вызов) и вызываются дважды —
//! с `no` для `functions` и с `yes` для `functions_nullable`. Типы в
//! развёртке — полные пути, иначе они не резолвятся в модуле-потребителе.

/// Оборачивает тип в `Nullable<T>` по флагу nullability (`yes|no`).
#[doc(hidden)]
#[macro_export]
macro_rules! geo_nul {
    (yes, $t:ty) => {
        ::diesel::sql_types::Nullable<$t>
    };
    (no, $t:ty) => {
        $t
    };
}

/// Существующие 24 декларации topological/coordinate функций (legacy API).
/// SQL-имена, арности и doc-комментарии — единый источник для обеих
/// nullability-версий. Скалярные параметры у `st_buffer`, `st_segmentize`
/// и `st_subdivide` намеренно НЕ оборачиваются в `Nullable` — как в
/// исходном API до миграции.
#[doc(hidden)]
#[macro_export]
macro_rules! legacy_fns {
    ($flag:tt) => {
        //Topological Relationships****************************************************************

        diesel::define_sql_function! {
            /// Tests if two geometries spatially intersect in 3D - only for points, linestrings, polygons, polyhedral surface (area).
            #[sql_name="ST_3DIntersects"]
            fn st_3d_intersects(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if no points of B lie in the exterior of A, and A and B have at least one interior point in common.
            #[sql_name="ST_Contains"]
            fn st_contains(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if B intersects the interior of A but not the boundary or exterior.
            #[sql_name="ST_ContainsProperly"]
            fn st_contains_properly(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if no point in A is outside B
            #[sql_name="ST_CoveredBy"]
            fn st_covered_by<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if no point in B is outside A
            #[sql_name="ST_Covers"]
            fn st_covers<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries have some, but not all, interior points in common.
            #[sql_name="ST_Crosses"]
            fn st_crosses(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries are disjoint (they have no point in common).
            #[sql_name="ST_Disjoint"]
            fn st_disjoint(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries include the same set of points.
            #[sql_name="ST_Equals"]
            fn st_equals(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries intersect (they have at least one point in common).
            #[sql_name="ST_Intersects"]
            fn st_intersects<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Returns a number indicating the crossing behavior of two LineStrings.
            #[sql_name="ST_LineCrossingDirection"]
            fn st_line_crossing_direction(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries represent the same geometry and have points in the same directional order.
            #[sql_name="ST_OrderingEquals"]
            fn st_ordering_equals(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries intersect and have the same dimension, but are not completely contained by each other.
            #[sql_name="ST_Overlaps"]
            fn st_overlaps(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries have a topological relationship matching an Intersection Matrix pattern.
            #[sql_name="ST_Relate"]
            fn st_relate_check(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                intersection_matrix_mattern: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Computes Intersection Matrix of two geometries.
            #[sql_name="ST_Relate"]
            fn st_relate(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Computes Intersection Matrix of two geometries. The boundary node rule code is: 1: OGC/MOD2, 2: Endpoint, 3: MultivalentEndpoint, 4: MonovalentEndpoint.
            #[sql_name="ST_Relate"]
            fn st_relate_bnr(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                boundary_node_rule: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Tests if a DE-9IM Intersection Matrix matches an Intersection Matrix pattern
            #[sql_name="ST_RelateMatch"]
            fn st_relate_match(
                intersection_matrix: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                intersection_matrix_pattern: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries have at least one point in common, but their interiors do not intersect.
            #[sql_name="ST_Touches"]
            fn st_touches(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if no points of A lie in the exterior of B, and A and B have at least one interior point in common.
            #[sql_name="ST_Within"]
            fn st_within(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if A and B are within a given distance.
            #[sql_name="ST_DWithin"]
            fn st_d_within<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G),
                distance: $crate::geo_nul!($flag, ::diesel::sql_types::Double)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Computes a geometry covering all points within a given distance from a geometry.
            #[sql_name="ST_Buffer"]
            fn st_buffer<G: $crate::sql_types::GeoType>(
                geometry: $crate::geo_nul!($flag, G),
                radius_of_buffer: $crate::geo_nul!($flag, ::diesel::sql_types::Double),
                buffer_style_parameters: ::diesel::sql_types::Text
            ) -> $crate::geo_nul!($flag, G);
        }

        diesel::define_sql_function! {
            /// Returns a modified geometry having no segment longer than the given max_segment_length. Distance computation is
            /// performed in 2d only. For geometry, length units are in units of spatial reference. For geography, units are in
            /// meters.
            #[sql_name="ST_Segmentize"]
            fn st_segmentize<G: $crate::sql_types::GeoType>(
                geometry: $crate::geo_nul!($flag, G),
                max_segment_length: ::diesel::sql_types::Double
            ) -> $crate::geo_nul!($flag, G);
        }

        diesel::define_sql_function! {
            /// Divides geometry into parts until a part can be represented using no more than max_vertices.
            #[sql_name="ST_Subdivide"]
            fn st_subdivide<G: $crate::sql_types::GeoType>(
                geometry: $crate::geo_nul!($flag, G),
                max_vertices: ::diesel::sql_types::Integer,
                grid_size: ::diesel::sql_types::Float8
            ) -> $crate::geo_nul!($flag, G);
        }

        diesel::define_sql_function! {
            /// Return the X coordinate of the point, or NULL if not available. Input must be a point.
            #[sql_name="ST_X"]
            fn st_x(
                geometry: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Double);
        }

        diesel::define_sql_function! {
            /// Return the Y coordinate of the point, or NULL if not available. Input must be a point.
            #[sql_name="ST_Y"]
            fn st_y(
                geometry: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Double);
        }
    };
}

/// Скалярные accessor-функции (раздел «Accessors + SRID», 19 деклараций).
///
/// Все аргументы-геометрии — `Geometry` (design D3); координатные `ST_M`/`ST_Z`
/// — `Float8`. Возврат `ST_CoordDim`, `ST_NDims`, `ST_Zmflag` — `SmallInt`:
/// PostGIS 3.3 возвращает для них `smallint` (2 байта), и `diesel` отказывается
/// декодировать их как `Integer` («Was a SmallInt expression accidentally
/// marked as Integer?»), поэтому нормативная таблица spec (Integer для
/// CoordDim/NDims) скорректирована под фактический тип БД. `sql_name` —
/// реальные имена PostGIS (`ST_*`); на этапе 2.1 они были заглушками
/// `__stub_<SQL>`, чтобы интеграционный тест падал по поведению до реализации.
#[doc(hidden)]
#[macro_export]
macro_rules! accessors_fns {
    ($flag:tt) => {
        //Accessors + SRID**************************************************************************

        diesel::define_sql_function! {
            /// Return the coordinate dimension of a geometry (2, 3 or 4).
            #[sql_name="ST_CoordDim"]
            fn st_coord_dim(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::SmallInt);
        }

        diesel::define_sql_function! {
            /// Return the topological dimension of a geometry (point=0, line=1, polygon=2).
            #[sql_name="ST_Dimension"]
            fn st_dimension(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the geometry's type, such as ST_Point or ST_Polygon.
            #[sql_name="ST_GeometryType"]
            fn st_geometry_type(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Return true if a LineString's start and end points are coincident (a Point returns true).
            #[sql_name="ST_IsClosed"]
            fn st_is_closed(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if the geometry is a collection of some kind.
            #[sql_name="ST_IsCollection"]
            fn st_is_collection(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if this geometry contains no elements.
            #[sql_name="ST_IsEmpty"]
            fn st_is_empty(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if a LineString is closed and simple (linear features only).
            #[sql_name="ST_IsRing"]
            fn st_is_ring(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if the geometry has no anomalous geometric points, such as self-intersection.
            #[sql_name="ST_IsSimple"]
            fn st_is_simple(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return the M coordinate of a point, or NULL if not available.
            #[sql_name="ST_M"]
            fn st_m(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Return the coordinate dimension of the geometry taking into account M (2, 3 or 4).
            #[sql_name="ST_NDims"]
            fn st_ndims(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::SmallInt);
        }

        diesel::define_sql_function! {
            /// Return the number of points (vertices) in a geometry.
            #[sql_name="ST_NPoints"]
            fn st_npoints(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of rings in a polygonal geometry.
            #[sql_name="ST_NRings"]
            fn st_nrings(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of geometries in a collection (1 for a non-collection).
            #[sql_name="ST_NumGeometries"]
            fn st_num_geometries(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of interior rings in a polygonal geometry.
            #[sql_name="ST_NumInteriorRing"]
            fn st_num_interior_ring(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of interior rings in a polygonal geometry (alias of ST_NumInteriorRing).
            #[sql_name="ST_NumInteriorRings"]
            fn st_num_interior_rings(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of points in a LINESTRING (NULL for non-linear inputs).
            #[sql_name="ST_NumPoints"]
            fn st_num_points(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the value of the spatial reference identifier (SRID) for a geometry.
            #[sql_name="ST_SRID"]
            fn st_srid(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the Z coordinate of a point, or NULL if not available.
            #[sql_name="ST_Z"]
            fn st_z(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Return the ZM coordinate flag (0=XY, 1=XYM, 2=XYZ, 3=XYZM).
            #[sql_name="ST_Zmflag"]
            fn st_zmflag(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::SmallInt);
        }
    };
}

/// Порождённые NOT NULL-декларации legacy-функций (реэкспортятся из `functions`).
#[doc(hidden)]
pub mod legacy_generated_strict {
    crate::legacy_fns!(no);
}

/// Порождённые nullable-декларации legacy-функций (реэкспортятся из `functions_nullable`).
#[doc(hidden)]
pub mod legacy_generated_nullable {
    crate::legacy_fns!(yes);
}

/// Порождённые NOT NULL-декларации скалярных accessors (реэкспортятся из `functions`).
#[doc(hidden)]
pub mod accessors_generated_strict {
    crate::accessors_fns!(no);
}

/// Порождённые nullable-декларации скалярных accessors (реэкспортятся из `functions_nullable`).
#[doc(hidden)]
pub mod accessors_generated_nullable {
    crate::accessors_fns!(yes);
}

// ---------------------------------------------------------------------------
// Замерные функции раздела «Measurement» (19 SQL-имён / 23 декларации
// таблицы specs/postgis-sql-functions/spec.md:71-93).
// ---------------------------------------------------------------------------

/// Скалярные замерные функции (раздел «Measurement», 23 декларации / 19 SQL-имён).
///
/// Обобщённые через `G: GeoType` — `ST_Area`, `ST_Length`, `ST_Perimeter`,
/// `ST_Distance`, `ST_Azimuth` (design D3); остальные аргументы — `Geometry`
/// (PostGIS 3.3 принимает для них только geometry), возврат — `Float8`.
/// Аргументы не-геометрия (`spheroid: Text`, `densify_frac: Float8`) сохраняют
/// свой nullability. `sql_name` — реальные имена PostGIS (`ST_*`); на этапе 3.1
/// они были заглушками `__stub_<SQL>`, чтобы интеграционный тест падал по
/// поведению до реализации.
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
            /// Note: PostGIS 3.3 не имеет неявного каста `text -> spheroid`,
            /// поэтому bind-параметр типа `Text` не резолвится; spheroid
            /// передаётся SQL-литералом (см. Risks в design.md).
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
            /// Note: PostGIS 3.3 не имеет неявного каста `text -> spheroid`,
            /// поэтому bind-параметр типа `Text` не резолвится; spheroid
            /// передаётся SQL-литералом (см. Risks в design.md).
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

/// Порождённые NOT NULL-декларации замерных функций (реэкспортятся из `functions`).
#[doc(hidden)]
pub mod measures_generated_strict {
    crate::measures_fns!(no);
}

/// Порождённые nullable-декларации замерных функций (реэкспортятся из `functions_nullable`).
#[doc(hidden)]
pub mod measures_generated_nullable {
    crate::measures_fns!(yes);
}

// ---------------------------------------------------------------------------
// Валидационные функции раздела «Validation» (2 SQL-имени / 3 декларации
// таблицы specs/postgis-sql-functions/spec.md:107-127).
// ---------------------------------------------------------------------------

/// Скалярные валидационные функции (раздел «Validation», 3 декларации / 2 SQL-имени).
///
/// Нормативная таблица spec: `ST_IsValid` (базовая арность и арность с
/// `flags: Integer` — отдельная Rust-функция `st_is_valid_flags` по правилу
/// суффиксов design D2) и `ST_IsValidReason`. Аргументы — `Geometry`,
/// возврат — `Bool`/`Text`. `sql_name` — заглушки `__stub_<SQL>` на этапе
/// подготовки, чтобы интеграционный тест падал по поведению до реализации.
#[doc(hidden)]
#[macro_export]
macro_rules! validation_fns {
    ($flag:tt) => {
        //Validation*******************************************************************************

        diesel::define_sql_function! {
            /// Whether the geometry is valid.
            #[sql_name="ST_IsValid"]
            fn st_is_valid(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Whether the geometry is valid, with flags controlling the checks.
            /// PostGIS exposes the flag arity as `ST_IsValid(geom, flags)`
            /// (the standalone `ST_IsValidFlags` SQL name does not exist);
            /// the Rust suffix `_flags` follows design D2.
            #[sql_name="ST_IsValid"]
            fn st_is_valid_flags(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                flags: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Reason string for an invalid geometry (empty/no-op message when valid).
            #[sql_name="ST_IsValidReason"]
            fn st_is_valid_reason(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }
    };
}

/// Порождённые NOT NULL-декларации валидационных функций (реэкспортятся из `functions`).
#[doc(hidden)]
pub mod validation_generated_strict {
    crate::validation_fns!(no);
}

/// Порождённые nullable-декларации валидационных функций (реэкспортятся из `functions_nullable`).
#[doc(hidden)]
pub mod validation_generated_nullable {
    crate::validation_fns!(yes);
}

// Функции вывода раздела «Output» (12 SQL-имён / 27 деклараций таблицы
// specs/postgis-sql-functions/spec.md:128-163).
// ---------------------------------------------------------------------------

/// Скалярные функции вывода (раздел «Output», 27 деклараций / 12 SQL-имён).
///
/// Нормативная таблица spec: `ST_AsText`, `ST_AsEWKT`, `ST_AsBinary`,
/// `ST_AsEWKB`, `ST_AsHEXEWKB`, `ST_AsGeoJSON`, `ST_AsGML`, `ST_AsKML`,
/// `ST_AsSVG`, `ST_AsEncodedPolyline`, `ST_AsLatLonText`, `ST_GeoHash`.
/// Базовый аргумент — `G: GeoType` (geometry/geography) для
/// `ST_AsText/EWKT/Binary/GeoJSON/GML/KML/SVG`, только `Geometry` для
/// `ST_AsEWKB/HEXEWKB/EncodedPolyline/LatLonText` и `ST_GeoHash` (design D3).
/// Возврат — `Text`, бинарные выходы — `Bytea` (читается в `Vec<u8>`).
/// Дополнительные арности опциональных параметров — суффиксы по design D2
/// (`_maxdd`, `_options`, `_endian`, `_encoding`, `_rel`, `_precision`,
/// `_format`, `_maxchars` — накопительно). `sql_name` — заглушки
/// `__stub_<SQL>` на этапе подготовки, чтобы интеграционный тест падал по
/// поведению до реализации.
#[doc(hidden)]
#[macro_export]
macro_rules! output_fns {
    ($flag:tt) => {
        //Output***********************************************************************************

        diesel::define_sql_function! {
            /// Well-known text representation of the geometry.
            #[sql_name="__stub_ST_AsText"]
            fn st_as_text<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Well-known text with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="__stub_ST_AsText"]
            fn st_as_text_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Extended well-known text (includes SRID).
            #[sql_name="__stub_ST_AsEWKT"]
            fn st_as_ewkt<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Extended well-known text with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="__stub_ST_AsEWKT"]
            fn st_as_ewkt_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Well-known binary representation of the geometry.
            #[sql_name="__stub_ST_AsBinary"]
            fn st_as_binary<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Well-known binary with byte order `endian` (`NDR` or `XDR`).
            #[sql_name="__stub_ST_AsBinary"]
            fn st_as_binary_endian<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                endian: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Extended well-known binary (includes SRID).
            #[sql_name="__stub_ST_AsEWKB"]
            fn st_as_ewkb(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Extended well-known binary with byte order `endian` (`NDR` or `XDR`).
            #[sql_name="__stub_ST_AsEWKB"]
            fn st_as_ewkb_endian(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                endian: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Hex-encoded (E)WKB representation of the geometry.
            #[sql_name="__stub_ST_AsHEXEWKB"]
            fn st_as_hexewkb(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Hex-encoded (E)WKB with explicit `encoding` (`XDR`, `NDR`, `XDR-NDR` or `NDR-XDR`).
            #[sql_name="__stub_ST_AsHEXEWKB"]
            fn st_as_hexewkb_encoding(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                encoding: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON representation of the geometry.
            #[sql_name="__stub_ST_AsGeoJSON"]
            fn st_as_geojson<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="__stub_ST_AsGeoJSON"]
            fn st_as_geojson_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON with `maxdd` digits and `options` flags (e.g. version, bbox, CRS).
            #[sql_name="__stub_ST_AsGeoJSON"]
            fn st_as_geojson_maxdd_options<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                options: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML representation of the geometry.
            #[sql_name="__stub_ST_AsGML"]
            fn st_as_gml<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="__stub_ST_AsGML"]
            fn st_as_gml_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML with `maxdd` digits and `options` flags (GML version, etc.).
            #[sql_name="__stub_ST_AsGML"]
            fn st_as_gml_maxdd_options<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                options: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// KML representation of the geometry.
            #[sql_name="__stub_ST_AsKML"]
            fn st_as_kml<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// KML with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="__stub_ST_AsKML"]
            fn st_as_kml_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG representation of the geometry.
            #[sql_name="__stub_ST_AsSVG"]
            fn st_as_svg<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG with relative coordinates (`rel`: 0 absolute, 1 relative).
            #[sql_name="__stub_ST_AsSVG"]
            fn st_as_svg_rel<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                rel: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG with `rel` coordinates rounded to `maxdd` decimal digits.
            #[sql_name="__stub_ST_AsSVG"]
            fn st_as_svg_rel_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                rel: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Google-encoded polyline representation of the geometry.
            #[sql_name="__stub_ST_AsEncodedPolyline"]
            fn st_as_encoded_polyline(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Google-encoded polyline with `precision` significant digits.
            #[sql_name="__stub_ST_AsEncodedPolyline"]
            fn st_as_encoded_polyline_precision(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                precision: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Human-readable DMS latitude/longitude text of a point.
            #[sql_name="__stub_ST_AsLatLonText"]
            fn st_as_latlon_text(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// DMS latitude/longitude text of a point in the given `format`.
            #[sql_name="__stub_ST_AsLatLonText"]
            fn st_as_latlon_text_format(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                format: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Geohash string of the point (up to 12 characters).
            #[sql_name="__stub_ST_GeoHash"]
            fn st_geohash(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Geohash string of the point truncated to `maxchars` characters.
            #[sql_name="__stub_ST_GeoHash"]
            fn st_geohash_maxchars(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                maxchars: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }
    };
}

/// Порождённые NOT NULL-декларации функций вывода (реэкспортятся из `functions`).
#[doc(hidden)]
pub mod output_generated_strict {
    crate::output_fns!(no);
}

/// Порождённые nullable-декларации функций вывода (реэкспортятся из `functions_nullable`).
#[doc(hidden)]
pub mod output_generated_nullable {
    crate::output_fns!(yes);
}
