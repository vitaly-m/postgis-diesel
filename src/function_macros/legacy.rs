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
            ///
            /// SQL: `ST_3DIntersects`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_3d_intersects;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_3d_intersects(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_3DIntersects"]
            fn st_3d_intersects(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if no points of B lie in the exterior of A, and A and B have at least one interior point in common.
            ///
            /// SQL: `ST_Contains`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_contains;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_contains(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Contains"]
            fn st_contains(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if B intersects the interior of A but not the boundary or exterior.
            ///
            /// SQL: `ST_ContainsProperly`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_contains_properly;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_contains_properly(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_ContainsProperly"]
            fn st_contains_properly(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if no point in A is outside B
            ///
            /// SQL: `ST_CoveredBy`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_covered_by;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_covered_by(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_CoveredBy"]
            fn st_covered_by<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if no point in B is outside A
            ///
            /// SQL: `ST_Covers`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_covers;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_covers(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Covers"]
            fn st_covers<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries have some, but not all, interior points in common.
            ///
            /// SQL: `ST_Crosses`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_crosses;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_crosses(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Crosses"]
            fn st_crosses(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries are disjoint (they have no point in common).
            ///
            /// SQL: `ST_Disjoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_disjoint;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_disjoint(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Disjoint"]
            fn st_disjoint(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries include the same set of points.
            ///
            /// SQL: `ST_Equals`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_equals;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_equals(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Equals"]
            fn st_equals(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries intersect (they have at least one point in common).
            ///
            /// SQL: `ST_Intersects`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_intersects;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_intersects(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Intersects"]
            fn st_intersects<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Returns a number indicating the crossing behavior of two LineStrings.
            ///
            /// SQL: `ST_LineCrossingDirection`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_crossing_direction;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_crossing_direction(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_LineCrossingDirection"]
            fn st_line_crossing_direction(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Integer);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries represent the same geometry and have points in the same directional order.
            ///
            /// SQL: `ST_OrderingEquals`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_ordering_equals;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_ordering_equals(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_OrderingEquals"]
            fn st_ordering_equals(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries intersect and have the same dimension, but are not completely contained by each other.
            ///
            /// SQL: `ST_Overlaps`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_overlaps;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_overlaps(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Overlaps"]
            fn st_overlaps(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries have a topological relationship matching an Intersection Matrix pattern.
            ///
            /// SQL: `ST_Relate`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_relate_check;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_relate_check(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "T*****FF*");
            /// ```
            #[sql_name="ST_Relate"]
            fn st_relate_check(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                intersection_matrix_mattern: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Computes Intersection Matrix of two geometries.
            ///
            /// SQL: `ST_Relate`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_relate;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_relate(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Relate"]
            fn st_relate(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Computes Intersection Matrix of two geometries. The boundary node rule code is: 1: OGC/MOD2, 2: Endpoint, 3: MultivalentEndpoint, 4: MonovalentEndpoint.
            ///
            /// SQL: `ST_Relate`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_relate_bnr;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_relate_bnr(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1);
            /// ```
            #[sql_name="ST_Relate"]
            fn st_relate_bnr(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                boundary_node_rule: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Tests if a DE-9IM Intersection Matrix matches an Intersection Matrix pattern
            ///
            /// SQL: `ST_RelateMatch`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_relate_match;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_relate_match("FF1FFF102", "T*****FF*");
            /// ```
            #[sql_name="ST_RelateMatch"]
            fn st_relate_match(
                intersection_matrix: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                intersection_matrix_pattern: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if two geometries have at least one point in common, but their interiors do not intersect.
            ///
            /// SQL: `ST_Touches`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_touches;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_touches(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Touches"]
            fn st_touches(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if no points of A lie in the exterior of B, and A and B have at least one interior point in common.
            ///
            /// SQL: `ST_Within`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_within;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_within(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Within"]
            fn st_within(
                left: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                right: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Tests if A and B are within a given distance.
            ///
            /// SQL: `ST_DWithin`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_d_within;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_d_within(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_DWithin"]
            fn st_d_within<G: $crate::sql_types::GeoType>(
                left: $crate::geo_nul!($flag, G),
                right: $crate::geo_nul!($flag, G),
                distance: $crate::geo_nul!($flag, ::diesel::sql_types::Double)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Computes a geometry covering all points within a given distance from a geometry.
            ///
            /// SQL: `ST_Buffer`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_buffer;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_buffer(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, "quad_segs=4");
            /// ```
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
            ///
            /// SQL: `ST_Segmentize`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_segmentize;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_segmentize(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="ST_Segmentize"]
            fn st_segmentize<G: $crate::sql_types::GeoType>(
                geometry: $crate::geo_nul!($flag, G),
                max_segment_length: ::diesel::sql_types::Double
            ) -> $crate::geo_nul!($flag, G);
        }

        diesel::define_sql_function! {
            /// Divides geometry into parts until a part can be represented using no more than max_vertices.
            ///
            /// `ST_Subdivide` is a set-returning function in PostgreSQL: when it
            /// appears in a query's SELECT list, PostgreSQL expands it into one
            /// output row per sub-geometry, and each expanded row decodes as a
            /// `Geometry` value. The Rust declaration remains a scalar
            /// fixed-arity function because Diesel cannot express set-returning
            /// functions — callers rely on the SELECT-list expansion to receive
            /// the individual pieces.
            ///
            /// SQL: `ST_Subdivide`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_subdivide;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_subdivide(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 256, 0.25);
            /// ```
            #[sql_name="ST_Subdivide"]
            fn st_subdivide<G: $crate::sql_types::GeoType>(
                geometry: $crate::geo_nul!($flag, G),
                max_vertices: ::diesel::sql_types::Integer,
                grid_size: ::diesel::sql_types::Float8
            ) -> $crate::geo_nul!($flag, G);
        }

        diesel::define_sql_function! {
            /// Return the X coordinate of the point, or NULL if not available. Input must be a point.
            ///
            /// SQL: `ST_X`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_x;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_x(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_X"]
            fn st_x(
                geometry: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Double);
        }

        diesel::define_sql_function! {
            /// Return the Y coordinate of the point, or NULL if not available. Input must be a point.
            ///
            /// SQL: `ST_Y`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_y;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_y(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_Y"]
            fn st_y(
                geometry: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Double);
        }
    };
}
