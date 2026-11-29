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
/// CoordDim/NDims) скорректирована под фактический тип БД. На этапе 2.1
/// `sql_name` намеренно указывает на заглушки `__stub_<SQL>`: декларации
/// компилируются, но на живой БД дают «function does not exist», поэтому
/// интеграционный тест красный ровно до замены имён реальными (этап 2.3).
#[doc(hidden)]
#[macro_export]
macro_rules! accessors_fns {
    ($flag:tt) => {
        //Accessors + SRID**************************************************************************

        diesel::define_sql_function! {
            /// Return the coordinate dimension of a geometry (2, 3 or 4).
            #[sql_name="__stub_ST_CoordDim"]
            fn st_coord_dim(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::SmallInt);
        }

        diesel::define_sql_function! {
            /// Return the topological dimension of a geometry (point=0, line=1, polygon=2).
            #[sql_name="__stub_ST_Dimension"]
            fn st_dimension(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the geometry's type, such as ST_Point or ST_Polygon.
            #[sql_name="__stub_ST_GeometryType"]
            fn st_geometry_type(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Return true if a LineString's start and end points are coincident (a Point returns true).
            #[sql_name="__stub_ST_IsClosed"]
            fn st_is_closed(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if the geometry is a collection of some kind.
            #[sql_name="__stub_ST_IsCollection"]
            fn st_is_collection(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if this geometry contains no elements.
            #[sql_name="__stub_ST_IsEmpty"]
            fn st_is_empty(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if a LineString is closed and simple (linear features only).
            #[sql_name="__stub_ST_IsRing"]
            fn st_is_ring(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return true if the geometry has no anomalous geometric points, such as self-intersection.
            #[sql_name="__stub_ST_IsSimple"]
            fn st_is_simple(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Return the M coordinate of a point, or NULL if not available.
            #[sql_name="__stub_ST_M"]
            fn st_m(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Return the coordinate dimension of the geometry taking into account M (2, 3 or 4).
            #[sql_name="__stub_ST_NDims"]
            fn st_ndims(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::SmallInt);
        }

        diesel::define_sql_function! {
            /// Return the number of points (vertices) in a geometry.
            #[sql_name="__stub_ST_NPoints"]
            fn st_npoints(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of rings in a polygonal geometry.
            #[sql_name="__stub_ST_NRings"]
            fn st_nrings(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of geometries in a collection (1 for a non-collection).
            #[sql_name="__stub_ST_NumGeometries"]
            fn st_num_geometries(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of interior rings in a polygonal geometry.
            #[sql_name="__stub_ST_NumInteriorRing"]
            fn st_num_interior_ring(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of interior rings in a polygonal geometry (alias of ST_NumInteriorRing).
            #[sql_name="__stub_ST_NumInteriorRings"]
            fn st_num_interior_rings(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the number of points in a LINESTRING (NULL for non-linear inputs).
            #[sql_name="__stub_ST_NumPoints"]
            fn st_num_points(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the value of the spatial reference identifier (SRID) for a geometry.
            #[sql_name="__stub_ST_SRID"]
            fn st_srid(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Return the Z coordinate of a point, or NULL if not available.
            #[sql_name="__stub_ST_Z"]
            fn st_z(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Return the ZM coordinate flag (0=XY, 1=XYM, 2=XYZ, 3=XYZM).
            #[sql_name="__stub_ST_Zmflag"]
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
