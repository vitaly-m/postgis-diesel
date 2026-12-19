#![cfg(feature = "diesel")]
//! Macro generator of SQL function declarations with dual nullability (design D1).
//!
//! A single declaration source for both module flavours:
//! `geo_nul!($flag, T)` wraps a type in `Nullable<T>` driven by the `yes|no`
//! flag; the group macros (`legacy_fns!`, `accessors_fns!`, `measures_fns!`,
//! `validation_fns!`, `output_fns!`, `constructors_parse_fns!`,
//! `constructors_direct_fns!`, `linear_ref_fns!`, `transform_fns!`,
//! `processing_fns!`, `predicates_fns!`, `measures2_fns!`) expand into
//! `diesel::define_sql_function!` blocks (one per declaration — the diesel
//! proc-macro parses a single `fn` per invocation) and are called twice —
//! with `no` for `functions` and `yes` for `functions_nullable`. Types in
//! the expansion use full paths, otherwise they do not resolve in the
//! consuming module.

/// Wraps a type in `Nullable<T>` driven by the nullability flag (`yes|no`).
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

/// The existing 24 topological/coordinate function declarations (legacy API).
/// SQL names, arities and doc comments — a single source for both
/// nullability flavours. Scalar parameters of `st_buffer`, `st_segmentize`
/// and `st_subdivide` are deliberately NOT wrapped in `Nullable` — as in
/// the original pre-migration API.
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

/// Scalar accessor functions ("Accessors + SRID" section, 19 declarations).
///
/// All geometry arguments are `Geometry` (design D3); coordinate `ST_M`/`ST_Z`
/// are `Float8`. `ST_CoordDim`, `ST_NDims`, `ST_Zmflag` return `SmallInt`:
/// PostGIS 3.3 returns `smallint` for them (2 bytes) and `diesel` refuses to
/// decode them as `Integer` ("Was a SmallInt expression accidentally
/// marked as Integer?"), so the normative spec table (Integer for
/// CoordDim/NDims) was corrected to the actual database type. `sql_name` —
/// real PostGIS names (`ST_*`); at step 2.1 they were `__stub_<SQL>`
/// placeholders so the integration test failed on behavior before implementation.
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

/// Generated NOT NULL legacy function declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod legacy_generated_strict {
    crate::legacy_fns!(no);
}

/// Generated nullable legacy function declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod legacy_generated_nullable {
    crate::legacy_fns!(yes);
}

/// Generated NOT NULL scalar accessor declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod accessors_generated_strict {
    crate::accessors_fns!(no);
}

/// Generated nullable scalar accessor declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod accessors_generated_nullable {
    crate::accessors_fns!(yes);
}

// ---------------------------------------------------------------------------
// Measurement functions of the "Measurement" section (19 SQL names / 23 table
// declarations in specs/postgis-sql-functions/spec.md:71-93).
// ---------------------------------------------------------------------------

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

/// Generated NOT NULL measurement declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod measures_generated_strict {
    crate::measures_fns!(no);
}

/// Generated nullable measurement declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod measures_generated_nullable {
    crate::measures_fns!(yes);
}

// ---------------------------------------------------------------------------
// Validation functions of the "Validation" section (2 SQL names / 3 table
// declarations in specs/postgis-sql-functions/spec.md:107-126).
// ---------------------------------------------------------------------------

/// Scalar validation functions ("Validation" section, 3 declarations / 2 SQL names).
///
/// Normative spec table: `ST_IsValid` (base arity and the `flags: Integer`
/// arity as a separate Rust function `st_is_valid_flags` per the design D2
/// suffix rule) and `ST_IsValidReason`. Arguments — `Geometry`,
/// return — `Bool`/`Text`. `sql_name` — real PostGIS names (`ST_*`); at step
/// 4.1 they were `__stub_<SQL>` placeholders so the integration test failed
/// on behavior before implementation.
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

/// Generated NOT NULL validation declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod validation_generated_strict {
    crate::validation_fns!(no);
}

/// Generated nullable validation declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod validation_generated_nullable {
    crate::validation_fns!(yes);
}

// Output functions of the "Output" section (12 SQL names / 27 table
// declarations in specs/postgis-sql-functions/spec.md:128-163).
// ---------------------------------------------------------------------------

/// Scalar output functions ("Output" section, 27 declarations / 12 SQL names).
///
/// Normative spec table: `ST_AsText`, `ST_AsEWKT`, `ST_AsBinary`,
/// `ST_AsEWKB`, `ST_AsHEXEWKB`, `ST_AsGeoJSON`, `ST_AsGML`, `ST_AsKML`,
/// `ST_AsSVG`, `ST_AsEncodedPolyline`, `ST_AsLatLonText`, `ST_GeoHash`.
/// Base argument — `G: GeoType` (geometry/geography) for
/// `ST_AsText/EWKT/Binary/GeoJSON/GML/KML/SVG`, `Geometry` only for
/// `ST_AsEWKB/HEXEWKB/EncodedPolyline/LatLonText` and `ST_GeoHash` (design D3).
/// Return — `Text`; binary outputs — `Bytea` (read into `Vec<u8>`).
/// Extra arities of optional parameters — suffixes per design D2
/// (`_maxdd`, `_options`, `_endian`, `_encoding`, `_rel`, `_precision`,
/// `_format`, `_maxchars` — cumulative).
#[doc(hidden)]
#[macro_export]
macro_rules! output_fns {
    ($flag:tt) => {
        //Output***********************************************************************************

        diesel::define_sql_function! {
            /// Well-known text representation of the geometry.
            #[sql_name="ST_AsText"]
            fn st_as_text<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Well-known text with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsText"]
            fn st_as_text_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Extended well-known text (includes SRID).
            #[sql_name="ST_AsEWKT"]
            fn st_as_ewkt<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Extended well-known text with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsEWKT"]
            fn st_as_ewkt_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Well-known binary representation of the geometry.
            #[sql_name="ST_AsBinary"]
            fn st_as_binary<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Well-known binary with byte order `endian` (`NDR` or `XDR`).
            #[sql_name="ST_AsBinary"]
            fn st_as_binary_endian<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                endian: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Extended well-known binary (includes SRID).
            #[sql_name="ST_AsEWKB"]
            fn st_as_ewkb(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Extended well-known binary with byte order `endian` (`NDR` or `XDR`).
            #[sql_name="ST_AsEWKB"]
            fn st_as_ewkb_endian(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                endian: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Hex-encoded (E)WKB representation of the geometry.
            #[sql_name="ST_AsHEXEWKB"]
            fn st_as_hexewkb(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Hex-encoded (E)WKB with explicit `encoding` (`XDR`, `NDR`, `XDR-NDR` or `NDR-XDR`).
            #[sql_name="ST_AsHEXEWKB"]
            fn st_as_hexewkb_encoding(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                encoding: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON representation of the geometry.
            #[sql_name="ST_AsGeoJSON"]
            fn st_as_geojson<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsGeoJSON"]
            fn st_as_geojson_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON with `maxdd` digits and `options` flags (e.g. version, bbox, CRS).
            #[sql_name="ST_AsGeoJSON"]
            fn st_as_geojson_maxdd_options<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                options: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML representation of the geometry.
            #[sql_name="ST_AsGML"]
            fn st_as_gml<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsGML"]
            fn st_as_gml_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML with `maxdd` digits and `options` flags (GML version, etc.).
            #[sql_name="ST_AsGML"]
            fn st_as_gml_maxdd_options<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                options: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// KML representation of the geometry.
            #[sql_name="ST_AsKML"]
            fn st_as_kml<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// KML with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsKML"]
            fn st_as_kml_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG representation of the geometry.
            #[sql_name="ST_AsSVG"]
            fn st_as_svg<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG with relative coordinates (`rel`: 0 absolute, 1 relative).
            #[sql_name="ST_AsSVG"]
            fn st_as_svg_rel<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                rel: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG with `rel` coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsSVG"]
            fn st_as_svg_rel_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                rel: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Google-encoded polyline representation of the geometry.
            #[sql_name="ST_AsEncodedPolyline"]
            fn st_as_encoded_polyline(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Google-encoded polyline with `precision` significant digits.
            #[sql_name="ST_AsEncodedPolyline"]
            fn st_as_encoded_polyline_precision(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                precision: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Human-readable DMS latitude/longitude text of a point.
            #[sql_name="ST_AsLatLonText"]
            fn st_as_latlon_text(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// DMS latitude/longitude text of a point in the given `format`.
            #[sql_name="ST_AsLatLonText"]
            fn st_as_latlon_text_format(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                format: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Geohash string of the point (up to 12 characters).
            #[sql_name="ST_GeoHash"]
            fn st_geohash(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Geohash string of the point truncated to `maxchars` characters.
            #[sql_name="ST_GeoHash"]
            fn st_geohash_maxchars(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                maxchars: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }
    };
}

/// Generated NOT NULL output declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod output_generated_strict {
    crate::output_fns!(no);
}

/// Generated nullable output declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod output_generated_nullable {
    crate::output_fns!(yes);
}

// ---------------------------------------------------------------------------
// Group macros for the additional PostGIS function families. Each macro is
// the single declaration source for one function group (normative tables in
// `openspec/changes/add-postgis-geometry-functions/`); `sql_name` values are
// the real PostGIS names. Geometry results need no new nullability handling —
// the existing `geo_nul!` mechanism already covers `Nullable<Geometry>` etc.
// (design D1). The two `G: GeoType`-generic declarations (`st_set_srid`,
// `st_intersection`) do not fit the macro shape and are hand-written in
// `src/functions.rs` / `src/functions_nullable.rs` instead.
// ---------------------------------------------------------------------------

/// Geometry constructors (parsing) — parsers of text/binary/WKB-variants/
/// geohash/GML/KML/GeoJSON encodings (63 declarations / 38 SQL names,
/// specs/postgis-sql-functions/spec.md:3-85). `sql_name` values are the real
/// PostGIS names. Two-argument `*FromText`/`*FromWKB`/`*FromGML` overloads
/// carry the `_srid` suffix per design D2. Geography-returning parsers
/// (`ST_GeogFromText`, `ST_GeogFromWKB`, `ST_GeographyFromText`) return
/// `Geography`; every other declaration returns `Geometry`.
#[doc(hidden)]
#[macro_export]
macro_rules! constructors_parse_fns {
    ($flag:tt) => {
        //Constructors (parsing)

        diesel::define_sql_function! {
            /// Returns a geography value from a WKT text representation.
            ///
            /// SQL: `ST_GeogFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geog_from_text;
            ///
            /// let _expr = st_geog_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeogFromText"]
            fn st_geog_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geography);
        }

        diesel::define_sql_function! {
            /// Returns a geography value from OGC WKB binary.
            ///
            /// SQL: `ST_GeogFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geog_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geog_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_GeogFromWKB"]
            fn st_geog_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geography);
        }

        diesel::define_sql_function! {
            /// Returns a geography value from a WKT text representation (alias of ST_GeogFromText).
            ///
            /// SQL: `ST_GeographyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geography_from_text;
            ///
            /// let _expr = st_geography_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeographyFromText"]
            fn st_geography_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geography);
        }

        diesel::define_sql_function! {
            /// Returns a GEOMETRYCOLLECTION from a WKT text representation.
            ///
            /// SQL: `ST_GeomCollFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_coll_from_text;
            ///
            /// let _expr = st_geom_coll_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomCollFromText"]
            fn st_geom_coll_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a GEOMETRYCOLLECTION from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomCollFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_coll_from_text_srid;
            ///
            /// let _expr = st_geom_coll_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_GeomCollFromText"]
            fn st_geom_coll_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a GEOMETRYCOLLECTION from OGC WKB binary.
            ///
            /// SQL: `ST_GeomCollFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_coll_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_coll_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_GeomCollFromWKB"]
            fn st_geom_coll_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a GEOMETRYCOLLECTION from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomCollFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_coll_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_coll_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_GeomCollFromWKB"]
            fn st_geom_coll_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from extended WKB (includes the SRID).
            ///
            /// SQL: `ST_GeomFromEWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_ewkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_from_ewkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_GeomFromEWKB"]
            fn st_geom_from_ewkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from EWKT text (includes the SRID).
            ///
            /// SQL: `ST_GeomFromEWKT`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_ewkt;
            ///
            /// let _expr = st_geom_from_ewkt("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromEWKT"]
            fn st_geom_from_ewkt(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from GML text.
            ///
            /// SQL: `ST_GeomFromGML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_gml;
            ///
            /// let _expr = st_geom_from_gml("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromGML"]
            fn st_geom_from_gml(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from GML text. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomFromGML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_gml_srid;
            ///
            /// let _expr = st_geom_from_gml_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_GeomFromGML"]
            fn st_geom_from_gml_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a geohash string, precise to `p2` characters.
            ///
            /// SQL: `ST_GeomFromGeoHash`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_geo_hash;
            ///
            /// let _expr = st_geom_from_geo_hash("POINT(1 2)", 1);
            /// ```
            #[sql_name="ST_GeomFromGeoHash"]
            fn st_geom_from_geo_hash(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a GeoJSON text representation.
            ///
            /// SQL: `ST_GeomFromGeoJSON`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_geo_json;
            ///
            /// let _expr = st_geom_from_geo_json("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromGeoJSON"]
            fn st_geom_from_geo_json(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from KML text.
            ///
            /// SQL: `ST_GeomFromKML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_kml;
            ///
            /// let _expr = st_geom_from_kml("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromKML"]
            fn st_geom_from_kml(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a WKT text representation.
            ///
            /// SQL: `ST_GeomFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_text;
            ///
            /// let _expr = st_geom_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromText"]
            fn st_geom_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_text_srid;
            ///
            /// let _expr = st_geom_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_GeomFromText"]
            fn st_geom_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from OGC WKB binary.
            ///
            /// SQL: `ST_GeomFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_GeomFromWKB"]
            fn st_geom_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_GeomFromWKB"]
            fn st_geom_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a WKT text representation (alias of ST_GeomFromText).
            ///
            /// SQL: `ST_GeometryFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geometry_from_text;
            ///
            /// let _expr = st_geometry_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeometryFromText"]
            fn st_geometry_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeometryFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geometry_from_text_srid;
            ///
            /// let _expr = st_geometry_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_GeometryFromText"]
            fn st_geometry_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from a Google encoded polyline (`nprecision` significant digits).
            ///
            /// SQL: `ST_LineFromEncodedPolyline`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_encoded_polyline;
            ///
            /// let _expr = st_line_from_encoded_polyline("POINT(1 2)", 1);
            /// ```
            #[sql_name="ST_LineFromEncodedPolyline"]
            fn st_line_from_encoded_polyline(
                txtin: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                nprecision: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from a MULTIPOINT.
            ///
            /// SQL: `ST_LineFromMultiPoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_multi_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_from_multi_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_LineFromMultiPoint"]
            fn st_line_from_multi_point(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from a WKT text representation.
            ///
            /// SQL: `ST_LineFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_text;
            ///
            /// let _expr = st_line_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_LineFromText"]
            fn st_line_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_LineFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_text_srid;
            ///
            /// let _expr = st_line_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_LineFromText"]
            fn st_line_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from OGC WKB binary.
            ///
            /// SQL: `ST_LineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_LineFromWKB"]
            fn st_line_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_LineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_LineFromWKB"]
            fn st_line_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from OGC WKB binary (alias of ST_LineFromWKB).
            ///
            /// SQL: `ST_LinestringFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_linestring_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_linestring_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_LinestringFromWKB"]
            fn st_linestring_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_LinestringFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_linestring_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_linestring_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_LinestringFromWKB"]
            fn st_linestring_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from a WKT text representation.
            ///
            /// SQL: `ST_MLineFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_line_from_text;
            ///
            /// let _expr = st_m_line_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MLineFromText"]
            fn st_m_line_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MLineFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_line_from_text_srid;
            ///
            /// let _expr = st_m_line_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MLineFromText"]
            fn st_m_line_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from OGC WKB binary.
            ///
            /// SQL: `ST_MLineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_line_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_line_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MLineFromWKB"]
            fn st_m_line_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MLineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_line_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_line_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MLineFromWKB"]
            fn st_m_line_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from a WKT text representation.
            ///
            /// SQL: `ST_MPointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_point_from_text;
            ///
            /// let _expr = st_m_point_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MPointFromText"]
            fn st_m_point_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MPointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_point_from_text_srid;
            ///
            /// let _expr = st_m_point_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MPointFromText"]
            fn st_m_point_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from OGC WKB binary.
            ///
            /// SQL: `ST_MPointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_point_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_point_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MPointFromWKB"]
            fn st_m_point_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MPointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_point_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_point_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MPointFromWKB"]
            fn st_m_point_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from a WKT text representation.
            ///
            /// SQL: `ST_MPolyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_poly_from_text;
            ///
            /// let _expr = st_m_poly_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MPolyFromText"]
            fn st_m_poly_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MPolyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_poly_from_text_srid;
            ///
            /// let _expr = st_m_poly_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MPolyFromText"]
            fn st_m_poly_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from OGC WKB binary.
            ///
            /// SQL: `ST_MPolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_poly_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_poly_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MPolyFromWKB"]
            fn st_m_poly_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MPolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_poly_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_poly_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MPolyFromWKB"]
            fn st_m_poly_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from OGC WKB binary (alias of ST_MLineFromWKB).
            ///
            /// SQL: `ST_MultiLineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_line_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_line_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MultiLineFromWKB"]
            fn st_multi_line_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from a WKT text representation (alias of ST_MLineFromText).
            ///
            /// SQL: `ST_MultiLineStringFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_line_string_from_text;
            ///
            /// let _expr = st_multi_line_string_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MultiLineStringFromText"]
            fn st_multi_line_string_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MultiLineStringFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_line_string_from_text_srid;
            ///
            /// let _expr = st_multi_line_string_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MultiLineStringFromText"]
            fn st_multi_line_string_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from a WKT text representation (alias of ST_MPointFromText).
            ///
            /// SQL: `ST_MultiPointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_point_from_text;
            ///
            /// let _expr = st_multi_point_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MultiPointFromText"]
            fn st_multi_point_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from OGC WKB binary (alias of ST_MPointFromWKB).
            ///
            /// SQL: `ST_MultiPointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_point_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_point_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MultiPointFromWKB"]
            fn st_multi_point_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MultiPointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_point_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_point_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MultiPointFromWKB"]
            fn st_multi_point_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from OGC WKB binary (alias of ST_MPolyFromWKB).
            ///
            /// SQL: `ST_MultiPolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_poly_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_poly_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MultiPolyFromWKB"]
            fn st_multi_poly_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MultiPolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_poly_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_poly_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MultiPolyFromWKB"]
            fn st_multi_poly_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from a WKT text representation (alias of ST_MPolyFromText).
            ///
            /// SQL: `ST_MultiPolygonFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_polygon_from_text;
            ///
            /// let _expr = st_multi_polygon_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MultiPolygonFromText"]
            fn st_multi_polygon_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MultiPolygonFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_polygon_from_text_srid;
            ///
            /// let _expr = st_multi_polygon_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MultiPolygonFromText"]
            fn st_multi_polygon_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from a geohash string, precise to `p2` characters.
            ///
            /// SQL: `ST_PointFromGeoHash`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_geo_hash;
            ///
            /// let _expr = st_point_from_geo_hash("POINT(1 2)", 1);
            /// ```
            #[sql_name="ST_PointFromGeoHash"]
            fn st_point_from_geo_hash(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from a WKT text representation.
            ///
            /// SQL: `ST_PointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_text;
            ///
            /// let _expr = st_point_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_PointFromText"]
            fn st_point_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_text_srid;
            ///
            /// let _expr = st_point_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_PointFromText"]
            fn st_point_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from OGC WKB binary.
            ///
            /// SQL: `ST_PointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_point_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_PointFromWKB"]
            fn st_point_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_point_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_PointFromWKB"]
            fn st_point_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from a WKT text representation.
            ///
            /// SQL: `ST_PolyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_poly_from_text;
            ///
            /// let _expr = st_poly_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_PolyFromText"]
            fn st_poly_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PolyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_poly_from_text_srid;
            ///
            /// let _expr = st_poly_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_PolyFromText"]
            fn st_poly_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from OGC WKB binary.
            ///
            /// SQL: `ST_PolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_poly_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_poly_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_PolyFromWKB"]
            fn st_poly_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_poly_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_poly_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_PolyFromWKB"]
            fn st_poly_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from a WKT text representation (alias of ST_PolyFromText).
            ///
            /// SQL: `ST_PolygonFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_polygon_from_text;
            ///
            /// let _expr = st_polygon_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_PolygonFromText"]
            fn st_polygon_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PolygonFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_polygon_from_text_srid;
            ///
            /// let _expr = st_polygon_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_PolygonFromText"]
            fn st_polygon_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from OGC WKB binary (alias of ST_PolyFromWKB).
            ///
            /// SQL: `ST_PolygonFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_polygon_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_polygon_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_PolygonFromWKB"]
            fn st_polygon_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PolygonFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_polygon_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_polygon_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_PolygonFromWKB"]
            fn st_polygon_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }
    };
}

/// Generated NOT NULL constructor (parsing) declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod constructors_parse_generated_strict {
    crate::constructors_parse_fns!(no);
}

/// Generated nullable constructor (parsing) declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod constructors_parse_generated_nullable {
    crate::constructors_parse_fns!(yes);
}

/// Geometry constructors (direct and grid) — points, envelopes, grids and
/// other direct constructors (23 declarations / 21 SQL names,
/// specs/postgis-sql-functions/spec.md:86-128). `sql_name` values are the
/// real PostGIS names. Multi-arity names follow the design D2 naming table:
/// `ST_AddPoint` (g,g) → `st_add_point`, (g,g,idx) → `st_add_point_index`;
/// `ST_Point` (x,y) → `st_point`, (x,y,srid) → `st_point_srid`.
/// `ST_PointInsideCircle` returns `Bool`; every other declaration returns
/// `Geometry`.
#[doc(hidden)]
#[macro_export]
macro_rules! constructors_direct_fns {
    ($flag:tt) => {
        //Constructors (direct and grid)

        diesel::define_sql_function! {
            /// Returns a geometry with the additional point added at the end.
            ///
            /// SQL: `ST_AddPoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_add_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_add_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AddPoint"]
            fn st_add_point(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry with the additional point added at the given index position.
            ///
            /// SQL: `ST_AddPoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_add_point_index;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_add_point_index(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_AddPoint"]
            fn st_add_point_index(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the exterior ring of a polygon as a LINESTRING.
            ///
            /// SQL: `ST_ExteriorRing`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_exterior_ring;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_exterior_ring(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ExteriorRing"]
            fn st_exterior_ring(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the N-th geometry of a multi-geometry (1-based).
            ///
            /// SQL: `ST_GeometryN`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geometry_n;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geometry_n(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_GeometryN"]
            fn st_geometry_n(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a single hexagonal tile of a hexagonal grid.
            ///
            /// SQL: `ST_Hexagon`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_hexagon;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_hexagon(1.0, 1, 1, sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Hexagon"]
            fn st_hexagon(
                size: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                cell_i: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                cell_j: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                origin: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the N-th interior ring of a polygon as a LINESTRING.
            ///
            /// SQL: `ST_InteriorRingN`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_interior_ring_n;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_interior_ring_n(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_InteriorRingN"]
            fn st_interior_ring_n(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a rectangular POLYGON envelope defined by its corner coordinates and SRID.
            ///
            /// SQL: `ST_MakeEnvelope`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_make_envelope;
            ///
            /// let _expr = st_make_envelope(1.0, 1.0, 1.0, 1.0, 1);
            /// ```
            #[sql_name="ST_MakeEnvelope"]
            fn st_make_envelope(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p5: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from a LINESTRING shell.
            ///
            /// SQL: `ST_MakePolygon`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_make_polygon;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_make_polygon(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_MakePolygon"]
            fn st_make_polygon(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Converts a geometry into its multi-geometry representation.
            ///
            /// SQL: `ST_Multi`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Multi"]
            fn st_multi(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the N-th patch of a polygonal geometry collection (1-based).
            ///
            /// SQL: `ST_PatchN`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_patch_n;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_patch_n(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_PatchN"]
            fn st_patch_n(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT geometry from X and Y coordinates.
            ///
            /// SQL: `ST_Point`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point;
            ///
            /// let _expr = st_point(1.0, 1.0);
            /// ```
            #[sql_name="ST_Point"]
            fn st_point(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT geometry from X and Y coordinates. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_Point`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_srid;
            ///
            /// let _expr = st_point_srid(1.0, 1.0, 4326);
            /// ```
            #[sql_name="ST_Point"]
            fn st_point_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns true if the point lies inside the circle defined by its center and radius.
            ///
            /// SQL: `ST_PointInsideCircle`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_inside_circle;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_point_inside_circle(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_PointInsideCircle"]
            fn st_point_inside_circle(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Returns a POINTM geometry from X, Y and M coordinates. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PointM`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_m;
            ///
            /// let _expr = st_point_m(1.0, 1.0, 1.0, 1);
            /// ```
            #[sql_name="ST_PointM"]
            fn st_point_m(
                xcoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                ycoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                mcoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                srid: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the N-th point of a LINESTRING or CIRCULARSTRING (1-based).
            ///
            /// SQL: `ST_PointN`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_n;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_point_n(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_PointN"]
            fn st_point_n(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT geometry guaranteed to lie on the surface of a geometry.
            ///
            /// SQL: `ST_PointOnSurface`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_on_surface;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_point_on_surface(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_PointOnSurface"]
            fn st_point_on_surface(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINTZ geometry from X, Y and Z coordinates. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PointZ`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_z;
            ///
            /// let _expr = st_point_z(1.0, 1.0, 1.0, 1);
            /// ```
            #[sql_name="ST_PointZ"]
            fn st_point_z(
                xcoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                ycoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                zcoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                srid: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINTZM geometry from X, Y, Z and M coordinates. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PointZM`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_zm;
            ///
            /// let _expr = st_point_zm(1.0, 1.0, 1.0, 1.0, 1);
            /// ```
            #[sql_name="ST_PointZM"]
            fn st_point_zm(
                xcoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                ycoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                zcoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                mcoordinate: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                srid: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT of all vertices of a geometry.
            ///
            /// SQL: `ST_Points`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_points;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_points(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Points"]
            fn st_points(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON with the given SRID from a LINESTRING shell.
            ///
            /// SQL: `ST_Polygon`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_polygon;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_polygon(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_Polygon"]
            fn st_polygon(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry with the N-th point replaced by the given point.
            ///
            /// SQL: `ST_SetPoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_set_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_set_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1, sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_SetPoint"]
            fn st_set_point(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                p3: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a single square tile of a square grid.
            ///
            /// SQL: `ST_Square`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_square;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_square(1.0, 1, 1, sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Square"]
            fn st_square(
                size: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                cell_i: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                cell_j: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                origin: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON envelope of a map tile in a web Mercator tile grid.
            ///
            /// SQL: `ST_TileEnvelope`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_tile_envelope;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_tile_envelope(1, 1, 1, sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_TileEnvelope"]
            fn st_tile_envelope(
                zoom: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                x: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                y: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                bounds: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                margin: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }
    };
}

/// Generated NOT NULL direct/grid constructor declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod constructors_direct_generated_strict {
    crate::constructors_direct_fns!(no);
}

/// Generated nullable direct/grid constructor declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod constructors_direct_generated_nullable {
    crate::constructors_direct_fns!(yes);
}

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

/// Generated NOT NULL linear-referencing declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod linear_ref_generated_strict {
    crate::linear_ref_fns!(no);
}

/// Generated nullable linear-referencing declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod linear_ref_generated_nullable {
    crate::linear_ref_fns!(yes);
}

/// Transform and coordinate operations — affine, rotate, scale, transform,
/// translate (34 declarations / 22 SQL names,
/// specs/postgis-sql-functions/spec.md:159-212; `st_set_srid` is the
/// hand-written generic, not a table row). `sql_name` values are the real
/// PostGIS names. `ST_Affine`, `ST_ForceSFS`, `ST_Rotate`, `ST_Scale`,
/// `ST_Transform` and `ST_Translate` carry several Rust names for their
/// arities — design D2 suffix naming; every declaration returns `Geometry`.
#[doc(hidden)]
#[macro_export]
macro_rules! transform_fns {
    ($flag:tt) => {
        //Transform and coordinate operations

        diesel::define_sql_function! {
            /// Applies an affine transformation to a geometry.
            ///
            /// SQL: `ST_Affine`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_affine;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_affine(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_Affine"]
            fn st_affine(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p5: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p6: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p7: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Applies a full affine transformation matrix (with translation,
            /// scaling and shearing) to a geometry.
            ///
            /// SQL: `ST_Affine`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_affine_matrix;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_affine_matrix(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_Affine"]
            fn st_affine_matrix(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p5: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p6: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p7: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p8: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p9: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p10: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p11: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p12: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p13: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Flips the x and y coordinates of a geometry.
            ///
            /// SQL: `ST_FlipCoordinates`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_flip_coordinates;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_flip_coordinates(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_FlipCoordinates"]
            fn st_flip_coordinates(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces the geometry into two-dimensional (2D) format.
            ///
            /// SQL: `ST_Force2D`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force2_d;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force2_d(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Force2D"]
            fn st_force2_d(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces the geometry into three-dimensional (3D) format with
            /// the given Z value.
            ///
            /// SQL: `ST_Force3D`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force3_d;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force3_d(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Force3D"]
            fn st_force3_d(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                zvalue: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces the geometry into three-dimensional (3D) format with
            /// the given M value.
            ///
            /// SQL: `ST_Force3DM`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force3_dm;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force3_dm(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Force3DM"]
            fn st_force3_dm(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                mvalue: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces the geometry into three-dimensional (3DZ) format with
            /// the given Z value.
            ///
            /// SQL: `ST_Force3DZ`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force3_dz;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force3_dz(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Force3DZ"]
            fn st_force3_dz(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                zvalue: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces the geometry into four-dimensional (4D) format with the
            /// given Z and M values.
            ///
            /// SQL: `ST_Force4D`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force4_d;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force4_d(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_Force4D"]
            fn st_force4_d(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                zvalue: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                mvalue: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces the geometry into the SFS (Simple Feature)
            /// representation.
            ///
            /// SQL: `ST_ForceSFS`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force_sfs;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force_sfs(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ForceSFS"]
            fn st_force_sfs(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces the geometry into the SFS (Simple Feature)
            /// representation, with the given version.
            ///
            /// SQL: `ST_ForceSFS`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force_sfs_version;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force_sfs_version(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "POINT(1 2)");
            /// ```
            #[sql_name="ST_ForceSFS"]
            fn st_force_sfs_version(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Rounds all coordinate values to the given precision;
            /// coordinates that become equal are dropped.
            ///
            /// SQL: `ST_QuantizeCoordinates`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_quantize_coordinates;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_quantize_coordinates(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1, 1, 1, 1);
            /// ```
            #[sql_name="ST_QuantizeCoordinates"]
            fn st_quantize_coordinates(
                g: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                prec_x: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                prec_y: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                prec_z: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                prec_m: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Reduces the precision of a geometry by snapping the
            /// coordinates to a grid of the given size.
            ///
            /// SQL: `ST_ReducePrecision`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_reduce_precision;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_reduce_precision(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_ReducePrecision"]
            fn st_reduce_precision(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                gridsize: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Rotates the geometry counter-clockwise by the given amount of
            /// radians about the origin point.
            ///
            /// SQL: `ST_Rotate`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_rotate;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_rotate(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Rotate"]
            fn st_rotate(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Rotates the geometry counter-clockwise by the given amount of
            /// radians about the given origin point.
            ///
            /// SQL: `ST_Rotate`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_rotate_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_rotate_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Rotate"]
            fn st_rotate_point(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Rotates the geometry around the x, y and z axes by the given
            /// amounts (in radians).
            ///
            /// SQL: `ST_Rotate`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_rotate_xyz;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_rotate_xyz(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_Rotate"]
            fn st_rotate_xyz(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Rotates the geometry around the x-axis by the given amount
            /// (in radians).
            ///
            /// SQL: `ST_RotateX`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_rotate_x;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_rotate_x(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_RotateX"]
            fn st_rotate_x(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Rotates the geometry around the y-axis by the given amount
            /// (in radians).
            ///
            /// SQL: `ST_RotateY`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_rotate_y;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_rotate_y(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_RotateY"]
            fn st_rotate_y(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Rotates the geometry around the z-axis by the given amount
            /// (in radians).
            ///
            /// SQL: `ST_RotateZ`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_rotate_z;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_rotate_z(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_RotateZ"]
            fn st_rotate_z(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Scales the geometry by the given scaling factor.
            ///
            /// SQL: `ST_Scale`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_scale_factor;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_scale_factor(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Scale"]
            fn st_scale_factor(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Scales the geometry by the given scaling factor around the
            /// given origin point.
            ///
            /// SQL: `ST_Scale`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_scale_factor_origin;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_scale_factor_origin(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Scale"]
            fn st_scale_factor_origin(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p3: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Scales the geometry by the given factors around the origin
            /// point.
            ///
            /// SQL: `ST_Scale`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_scale_origin;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_scale_origin(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_Scale"]
            fn st_scale_origin(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Scales the geometry by the given x and y factors.
            ///
            /// SQL: `ST_Scale`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_scale_xf_yf;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_scale_xf_yf(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_Scale"]
            fn st_scale_xf_yf(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Scrolls (shifts) the geometry along the given scroll
            /// geometry.
            ///
            /// SQL: `ST_Scroll`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_scroll;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_scroll(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Scroll"]
            fn st_scroll(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Shifts the longitudes of a geometry for antimeridian
            /// normalization.
            ///
            /// SQL: `ST_ShiftLongitude`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_shift_longitude;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_shift_longitude(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ShiftLongitude"]
            fn st_shift_longitude(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Applies a combined translation and scaling transformation to
            /// a geometry.
            ///
            /// SQL: `ST_TransScale`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_trans_scale;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_trans_scale(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_TransScale"]
            fn st_trans_scale(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p5: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Converts a geometry from its current spatial reference system
            /// to the given target SRID.
            ///
            /// SQL: `ST_Transform`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_transform;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_transform(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_Transform"]
            fn st_transform(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                to_proj: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Converts a geometry from the given source projection to the
            /// given target SRID.
            ///
            /// SQL: `ST_Transform`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_transform_from_proj_to_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_transform_from_proj_to_srid(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_Transform"]
            fn st_transform_from_proj_to_srid(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                from_proj: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                to_proj: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Converts a geometry from the given source projection to the
            /// given target projection.
            ///
            /// SQL: `ST_Transform`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_transform_from_to;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_transform_from_to(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "POINT(1 2)", "POINT(1 2)");
            /// ```
            #[sql_name="ST_Transform"]
            fn st_transform_from_to(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                from_proj: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                to_proj: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Converts a geometry to the given target projection.
            ///
            /// SQL: `ST_Transform`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_transform_to_proj;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_transform_to_proj(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "POINT(1 2)");
            /// ```
            #[sql_name="ST_Transform"]
            fn st_transform_to_proj(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                to_proj: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Translates the geometry by the given x and y amounts.
            ///
            /// SQL: `ST_Translate`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_translate;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_translate(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_Translate"]
            fn st_translate(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Translates the geometry by the given x, y and z amounts.
            ///
            /// SQL: `ST_Translate`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_translate_z;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_translate_z(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_Translate"]
            fn st_translate_z(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Wraps the geometry around the given wrap meridian, moving the
            /// wrapped coordinates by the given amount.
            ///
            /// The normative table's `move` parameter (spec.md:199) is a Rust
            /// keyword, so the declaration names it `move_`; the parameter is
            /// positional, the SQL binding is unaffected.
            ///
            /// SQL: `ST_WrapX`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_wrap_x;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_wrap_x(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_WrapX"]
            fn st_wrap_x(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                wrap: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                move_: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }
    };
}

/// Generated NOT NULL transform declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod transform_generated_strict {
    // `st_affine_matrix` binds the normative 13-argument `ST_Affine` overload
    // (spec.md:167), so its generated wrapper necessarily takes 13 params.
    #![allow(clippy::too_many_arguments)]
    crate::transform_fns!(no);
}

/// Generated nullable transform declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod transform_generated_nullable {
    // See `transform_generated_strict` — same 13-param `st_affine_matrix`.
    #![allow(clippy::too_many_arguments)]
    crate::transform_fns!(yes);
}

/// Geometry processing — overlay, simplify, valid, hull, union/collect/
/// make-line f-overloads (63 declarations / 54 SQL names,
/// specs/postgis-sql-functions/spec.md:213-295; `st_intersection` is the
/// hand-written generic, not a table row). `sql_name` values are the real
/// PostGIS names. `ST_Centroid`, `ST_CollectionExtract`, `ST_Intersection`,
/// `ST_MakeValid`, `ST_Simplify`, `ST_SnapToGrid` and `ST_Union` carry
/// several Rust names for their arities — design D2 suffix naming; every
/// declaration returns `Geometry` except `st_centroid_spheroid` (`Geography`).
#[doc(hidden)]
#[macro_export]
macro_rules! processing_fns {
    ($flag:tt) => {
        //Geometry processing

        diesel::define_sql_function! {
            /// Returns the closest points of two geometries joined by a shortest 3D line.
            ///
            /// SQL: `ST_3DClosestPoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3d_closest_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3d_closest_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_3DClosestPoint"]
            fn st_3d_closest_point(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the longest 3D line between two geometries.
            ///
            /// SQL: `ST_3DLongestLine`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3d_longest_line;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3d_longest_line(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_3DLongestLine"]
            fn st_3d_longest_line(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the shortest 3D line between two geometries.
            ///
            /// SQL: `ST_3DShortestLine`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3d_shortest_line;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3d_shortest_line(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_3DShortestLine"]
            fn st_3d_shortest_line(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the boundary of a geometry.
            ///
            /// SQL: `ST_Boundary`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_boundary;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_boundary(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Boundary"]
            fn st_boundary(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the bounding diagonal (a line segment) of a geometry.
            ///
            /// SQL: `ST_BoundingDiagonal`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_bounding_diagonal;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_bounding_diagonal(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), true);
            /// ```
            #[sql_name="ST_BoundingDiagonal"]
            fn st_bounding_diagonal(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                fits: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Builds an area geometry covering the elements of a point/line collection.
            ///
            /// SQL: `ST_BuildArea`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_build_area;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_build_area(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_BuildArea"]
            fn st_build_area(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the geometric centroid of a geometry.
            ///
            /// SQL: `ST_Centroid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_centroid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_centroid(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Centroid"]
            fn st_centroid(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the centroid of a geography, optionally computed on the spheroid.
            ///
            /// SQL: `ST_Centroid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_centroid_spheroid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_centroid_spheroid(sql::<postgis_diesel::sql_types::Geography>("ST_GeogFromText('POINT(1 2)')"), true);
            /// ```
            #[sql_name="ST_Centroid"]
            fn st_centroid_spheroid(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geography),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geography);
        }

        diesel::define_sql_function! {
            /// Smooths a geometry with the Chaikin subdivision algorithm.
            ///
            /// SQL: `ST_ChaikinSmoothing`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_chaikin_smoothing;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_chaikin_smoothing(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1, true);
            /// ```
            #[sql_name="ST_ChaikinSmoothing"]
            fn st_chaikin_smoothing(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Cleans and normalizes the internal structure of a geometry.
            ///
            /// SQL: `ST_CleanGeometry`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_clean_geometry;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_clean_geometry(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_CleanGeometry"]
            fn st_clean_geometry(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the point on a geometry closest to another geometry.
            ///
            /// SQL: `ST_ClosestPoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_closest_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_closest_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ClosestPoint"]
            fn st_closest_point(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Collects two geometries into a geometry collection.
            ///
            /// SQL: `ST_Collect`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_collect;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_collect(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Collect"]
            fn st_collect(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Extracts the sub-geometries of one type from a geometry collection.
            ///
            /// SQL: `ST_CollectionExtract`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_collection_extract;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_collection_extract(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_CollectionExtract"]
            fn st_collection_extract(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Extracts the sub-geometries of the given type number from a geometry collection.
            ///
            /// SQL: `ST_CollectionExtract`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_collection_extract_type;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_collection_extract_type(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_CollectionExtract"]
            fn st_collection_extract_type(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Homogenizes a geometry collection so all elements share one type.
            ///
            /// SQL: `ST_CollectionHomogenize`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_collection_homogenize;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_collection_homogenize(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_CollectionHomogenize"]
            fn st_collection_homogenize(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a concave polygonal hull covering the given geometry.
            ///
            /// SQL: `ST_ConcaveHull`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_concave_hull;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_concave_hull(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, true);
            /// ```
            #[sql_name="ST_ConcaveHull"]
            fn st_concave_hull(
                param_geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                param_pctconvex: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                param_allow_holes: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the minimal convex polygon covering the given geometry.
            ///
            /// SQL: `ST_ConvexHull`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_convex_hull;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_convex_hull(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ConvexHull"]
            fn st_convex_hull(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Computes the Delaunay triangulation of the vertices of a geometry.
            ///
            /// SQL: `ST_DelaunayTriangles`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_delaunay_triangles;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_delaunay_triangles(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1);
            /// ```
            #[sql_name="ST_DelaunayTriangles"]
            fn st_delaunay_triangles(
                g1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                tolerance: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                flags: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the part of the first geometry not covered by the second, snapped to `gridsize`.
            ///
            /// SQL: `ST_Difference`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_difference;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_difference(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Difference"]
            fn st_difference(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                gridsize: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the end point of a linestring or circular string.
            ///
            /// SQL: `ST_EndPoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_end_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_end_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_EndPoint"]
            fn st_end_point(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the bounding envelope (polygon) of a geometry.
            ///
            /// SQL: `ST_Envelope`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_envelope;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_envelope(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Envelope"]
            fn st_envelope(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces a geometry into a collection of dimension one.
            ///
            /// SQL: `ST_ForceCollection`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force_collection;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force_collection(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ForceCollection"]
            fn st_force_collection(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces the exterior ring of polygons to counter-clockwise winding.
            ///
            /// SQL: `ST_ForcePolygonCCW`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force_polygon_ccw;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force_polygon_ccw(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ForcePolygonCCW"]
            fn st_force_polygon_ccw(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces the exterior ring of polygons to clockwise winding.
            ///
            /// SQL: `ST_ForcePolygonCW`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force_polygon_cw;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force_polygon_cw(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ForcePolygonCW"]
            fn st_force_polygon_cw(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Forces all rings of polygons to right-hand-rule (clockwise) orientation.
            ///
            /// SQL: `ST_ForceRHR`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_force_rhr;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_force_rhr(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ForceRHR"]
            fn st_force_rhr(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Computes the geometric median (point of minimal total distance) of a geometry.
            ///
            /// SQL: `ST_GeometricMedian`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geometric_median;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geometric_median(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1, true);
            /// ```
            #[sql_name="ST_GeometricMedian"]
            fn st_geometric_median(
                g: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                tolerance: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                max_iter: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                fail_if_not_converged: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the intersection of two geometries, snapped to `gridsize`.
            ///
            /// SQL: `ST_Intersection`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_intersection_gridsize;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_intersection_gridsize(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Intersection"]
            fn st_intersection_gridsize(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                gridsize: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the longest line between two geometries.
            ///
            /// SQL: `ST_LongestLine`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_longest_line;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_longest_line(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_LongestLine"]
            fn st_longest_line(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Creates a linestring from two geometries.
            ///
            /// SQL: `ST_MakeLine`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_make_line;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_make_line(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_MakeLine"]
            fn st_make_line(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a valid representation of an invalid geometry.
            ///
            /// SQL: `ST_MakeValid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_make_valid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_make_valid(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_MakeValid"]
            fn st_make_valid(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a valid representation of a geometry using the given validity parameters.
            ///
            /// SQL: `ST_MakeValid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_make_valid_params;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_make_valid_params(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "POINT(1 2)");
            /// ```
            #[sql_name="ST_MakeValid"]
            fn st_make_valid_params(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                params: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the minimum bounding circle (polygonal approximation) of a geometry.
            ///
            /// SQL: `ST_MinimumBoundingCircle`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_minimum_bounding_circle;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_minimum_bounding_circle(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_MinimumBoundingCircle"]
            fn st_minimum_bounding_circle(
                inputgeom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                segs_per_quarter: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the line segment of minimum clearance of a geometry.
            ///
            /// SQL: `ST_MinimumClearanceLine`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_minimum_clearance_line;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_minimum_clearance_line(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_MinimumClearanceLine"]
            fn st_minimum_clearance_line(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Nodes a set of linestrings at all shared crossing points.
            ///
            /// SQL: `ST_Node`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_node;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_node(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Node"]
            fn st_node(
                g: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Canonicalizes the vertex order and orientation of a geometry.
            ///
            /// SQL: `ST_Normalize`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_normalize;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_normalize(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Normalize"]
            fn st_normalize(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the minimum-area envelope rotated to fit the geometry.
            ///
            /// SQL: `ST_OrientedEnvelope`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_oriented_envelope;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_oriented_envelope(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_OrientedEnvelope"]
            fn st_oriented_envelope(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Removes the point at the given index from a linestring or circular string.
            ///
            /// SQL: `ST_RemovePoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_remove_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_remove_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_RemovePoint"]
            fn st_remove_point(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Removes repeated (consecutive) points of a geometry within `tolerance`.
            ///
            /// SQL: `ST_RemoveRepeatedPoints`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_remove_repeated_points;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_remove_repeated_points(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_RemoveRepeatedPoints"]
            fn st_remove_repeated_points(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                tolerance: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Reverses the vertex order of a geometry.
            ///
            /// SQL: `ST_Reverse`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_reverse;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_reverse(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Reverse"]
            fn st_reverse(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Sets the effective area threshold of each vertex of a triangulated surface.
            ///
            /// SQL: `ST_SetEffectiveArea`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_set_effective_area;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_set_effective_area(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1);
            /// ```
            #[sql_name="ST_SetEffectiveArea"]
            fn st_set_effective_area(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the shared directional paths of two line geometries.
            ///
            /// SQL: `ST_SharedPaths`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_shared_paths;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_shared_paths(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_SharedPaths"]
            fn st_shared_paths(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the shortest line between two geometries.
            ///
            /// SQL: `ST_ShortestLine`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_shortest_line;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_shortest_line(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ShortestLine"]
            fn st_shortest_line(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Simplifies a geometry with the Douglas-Peucker algorithm.
            ///
            /// SQL: `ST_Simplify`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_simplify;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_simplify(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Simplify"]
            fn st_simplify(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Simplifies a geometry, optionally preserving the input topology.
            ///
            /// SQL: `ST_Simplify`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_simplify_preserved;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_simplify_preserved(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, true);
            /// ```
            #[sql_name="ST_Simplify"]
            fn st_simplify_preserved(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Simplifies a polygonal hull down to at most the given vertex fraction.
            ///
            /// SQL: `ST_SimplifyPolygonHull`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_simplify_polygon_hull;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_simplify_polygon_hull(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, true);
            /// ```
            #[sql_name="ST_SimplifyPolygonHull"]
            fn st_simplify_polygon_hull(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                vertex_fraction: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                is_outer: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a simplified geometry that preserves the input topology (Visvalingam-Whyatt).
            ///
            /// SQL: `ST_SimplifyPreserveTopology`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_simplify_preserve_topology;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_simplify_preserve_topology(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_SimplifyPreserveTopology"]
            fn st_simplify_preserve_topology(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Simplifies a geometry with the Visvalingam-Whyatt algorithm.
            ///
            /// SQL: `ST_SimplifyVW`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_simplify_vw;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_simplify_vw(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_SimplifyVW"]
            fn st_simplify_vw(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Snaps the first geometry to the second within a tolerance.
            ///
            /// SQL: `ST_Snap`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_snap;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_snap(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Snap"]
            fn st_snap(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Snaps the vertices of a geometry to a grid of the given size.
            ///
            /// SQL: `ST_SnapToGrid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_snap_to_grid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_snap_to_grid(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_SnapToGrid"]
            fn st_snap_to_grid(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Snaps the vertices of a geometry to a grid of the given size anchored at an origin.
            ///
            /// SQL: `ST_SnapToGrid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_snap_to_grid_origin;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_snap_to_grid_origin(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_SnapToGrid"]
            fn st_snap_to_grid_origin(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p5: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Snaps one geometry to another, both snapped to grids of the given sizes.
            ///
            /// SQL: `ST_SnapToGrid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_snap_to_grid_pair;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_snap_to_grid_pair(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0, 1.0, 1.0);
            /// ```
            #[sql_name="ST_SnapToGrid"]
            fn st_snap_to_grid_pair(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p5: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p6: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Snaps the vertices of a geometry to a grid with separate x and y sizes.
            ///
            /// SQL: `ST_SnapToGrid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_snap_to_grid_sx_sy;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_snap_to_grid_sx_sy(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 1.0);
            /// ```
            #[sql_name="ST_SnapToGrid"]
            fn st_snap_to_grid_sx_sy(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Splits a geometry with a blade geometry.
            ///
            /// SQL: `ST_Split`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_split;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_split(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Split"]
            fn st_split(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the start point of a linestring or circular string.
            ///
            /// SQL: `ST_StartPoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_start_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_start_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_StartPoint"]
            fn st_start_point(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the symmetric difference (XOR) of two geometries, snapped to `gridsize`.
            ///
            /// SQL: `ST_SymDifference`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_sym_difference;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_sym_difference(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_SymDifference"]
            fn st_sym_difference(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                gridsize: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the symmetric difference (XOR) of two geometries.
            ///
            /// SQL: `ST_SymmetricDifference`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_symmetric_difference;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_symmetric_difference(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_SymmetricDifference"]
            fn st_symmetric_difference(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Triangulates a polygon into a set of triangles.
            ///
            /// SQL: `ST_TriangulatePolygon`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_triangulate_polygon;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_triangulate_polygon(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_TriangulatePolygon"]
            fn st_triangulate_polygon(
                g1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Unions the members of a geometry collection within a grid size.
            ///
            /// SQL: `ST_UnaryUnion`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_unary_union;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_unary_union(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_UnaryUnion"]
            fn st_unary_union(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Unions two geometries into one (no grid snapping).
            ///
            /// SQL: `ST_Union`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_union;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_union(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Union"]
            fn st_union(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Unions two geometries into one, snapped to `gridsize`.
            ///
            /// SQL: `ST_Union`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_union_gridsize;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_union_gridsize(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Union"]
            fn st_union_gridsize(
                geom1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                geom2: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                gridsize: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Computes the Voronoi diagram lines of a geometry.
            ///
            /// SQL: `ST_VoronoiLines`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_voronoi_lines;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_voronoi_lines(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_VoronoiLines"]
            fn st_voronoi_lines(
                g1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                tolerance: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                extend_to: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Computes the Voronoi diagram polygons of a geometry.
            ///
            /// SQL: `ST_VoronoiPolygons`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_voronoi_polygons;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_voronoi_polygons(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_VoronoiPolygons"]
            fn st_voronoi_polygons(
                g1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                tolerance: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                extend_to: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }
    };
}

/// Generated NOT NULL geometry-processing declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod processing_generated_strict {
    crate::processing_fns!(no);
}

/// Generated nullable geometry-processing declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod processing_generated_nullable {
    crate::processing_fns!(yes);
}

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

/// Generated NOT NULL distance-based predicate declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod predicates_generated_strict {
    crate::predicates_fns!(no);
}

/// Generated nullable distance-based predicate declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod predicates_generated_nullable {
    crate::predicates_fns!(yes);
}

/// Scalar measurement completion — `ST_Area2D`, `ST_NumPatches`,
/// `ST_Length2DSpheroid` (3 declarations / 3 SQL names,
/// specs/postgis-sql-functions/spec.md:317-331). `sql_name` values are the
/// real PostGIS names. `st_length_2d_spheroid` binds the spheroid WKT as
/// `Text` (design D3, mirroring the scalar-module `st_length_spheroid`) —
/// pass it as a SQL literal on PostGIS 3.3 (Risks).
#[doc(hidden)]
#[macro_export]
macro_rules! measures2_fns {
    ($flag:tt) => {
        //Measurement completion

        diesel::define_sql_function! {
            /// Area of a polygonal geometry computed from its 2D coordinates only.
            ///
            /// SQL: `ST_Area2D`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_area_2d;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_area_2d(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Area2D"]
            fn st_area_2d(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Float8);
        }

        diesel::define_sql_function! {
            /// Spheroidal 2D length of a lon/lat LINESTRING (meters).
            ///
            /// Note: PostGIS 3.3 has no implicit `text -> spheroid` cast, so a
            /// bind parameter of type `Text` does not resolve; pass the spheroid
            /// as a SQL literal (see Risks in design.md).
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

/// Generated NOT NULL measurement-completion declarations (re-exported from `functions`).
#[doc(hidden)]
pub mod measures2_generated_strict {
    crate::measures2_fns!(no);
}

/// Generated nullable measurement-completion declarations (re-exported from `functions_nullable`).
#[doc(hidden)]
pub mod measures2_generated_nullable {
    crate::measures2_fns!(yes);
}
