/// Geometry processing — overlay, simplify, valid, hull, union/collect/
/// make-line f-overloads (65 declarations / 55 SQL names;
/// `st_intersection` is the
/// hand-written generic, not a table row). `sql_name` values are the real
/// PostGIS names. `ST_Centroid`, `ST_CollectionExtract`, `ST_Expand`,
/// `ST_Intersection`, `ST_LineMerge`, `ST_MakeValid`, `ST_Simplify`,
/// `ST_SnapToGrid` and `ST_Union` carry several Rust names for their
/// arities — suffix naming; every declaration returns `Geometry` except
/// `st_centroid_spheroid` (`Geography`).
#[doc(hidden)]
#[macro_export]
macro_rules! processing_fns {
    ($flag:tt) => {
        processing_fns_3d_bounds_centroids!($flag);
        processing_fns_collections_hulls_force!($flag);
        processing_fns_make_valid_minimum!($flag);
        processing_fns_merge_offset_expand!($flag);
        processing_fns_simplify_union!($flag);
    };
}

macro_rules! processing_fns_3d_bounds_centroids {
    ($flag:tt) => {
        //3D lines, boundary, bounding diagonal, build area, centroid, smoothing and cleaning operations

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
    };
}

macro_rules! processing_fns_collections_hulls_force {
    ($flag:tt) => {
        //Collection, hull, triangulation, difference, endpoint, envelope and force-orientation operations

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
    };
}

macro_rules! processing_fns_make_valid_minimum {
    ($flag:tt) => {
        //Median, intersection, make-line/make-valid, minimum-bound, node, normalize, removal and shared/shortest-line operations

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
    };
}

macro_rules! processing_fns_simplify_union {
    ($flag:tt) => {
        //Simplify, snap, split, sym-difference, triangulate, union and voronoi operations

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

macro_rules! processing_fns_merge_offset_expand {
    ($flag:tt) => {
        //Bounding-box expansion, line-merge and offset-curve operations

        diesel::define_sql_function! {
            /// Returns the bounding box of a geometry expanded by `dx` in the
            /// X and Y directions (square expansion: `dy` equals `dx`).
            ///
            /// SQL: `ST_Expand`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_expand;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_expand(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0);
            /// ```
            #[sql_name="__stub_ST_Expand"]
            fn st_expand(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                dx: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the bounding box of a geometry expanded by `dx`, `dy`,
            /// `dz` and `dm` in the X, Y, Z and M directions.
            ///
            /// SQL: `ST_Expand`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_expand_dy;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_expand_dy(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 1.0, 2.0, 0.0, 0.0);
            /// ```
            #[sql_name="__stub_ST_Expand"]
            fn st_expand_dy(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                dx: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                dy: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                dz: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                dm: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING (or MULTILINESTRING) formed by merging the
            /// connected lines of a MULTILINESTRING or line collection.
            ///
            /// SQL: `ST_LineMerge`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_merge;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_merge(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('MULTILINESTRING((0 0, 1 1),(1 1, 2 2))')"));
            /// ```
            #[sql_name="__stub_ST_LineMerge"]
            fn st_line_merge(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Merges the connected lines of a MULTILINESTRING or line
            /// collection; `directed` controls whether the line direction is
            /// preserved while merging.
            ///
            /// SQL: `ST_LineMerge`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_merge_directed;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_merge_directed(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('MULTILINESTRING((0 0, 1 1),(1 1, 2 2))')"), true);
            /// ```
            #[sql_name="__stub_ST_LineMerge"]
            fn st_line_merge_directed(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Bool)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns the offset line or ring of a geometry at the given
            /// distance, computed with the given offset parameters.
            ///
            /// SQL: `ST_OffsetCurve`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_offset_curve;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_offset_curve(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('LINESTRING(0 0, 1 1)')"), 1.0, "quad_segs=4");
            /// ```
            #[sql_name="__stub_ST_OffsetCurve"]
            fn st_offset_curve(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }
    };
}
