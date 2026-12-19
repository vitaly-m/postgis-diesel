/// Geometry constructors (direct and grid) — points, envelopes, grids and
/// other direct constructors (28 declarations / 24 SQL names).
/// `sql_name` values are the
/// real PostGIS names. Multi-arity names follow the naming table:
/// `ST_AddPoint` (g,g) → `st_add_point`, (g,g,idx) → `st_add_point_index`;
/// `ST_MakePoint` (x,y) → `st_make_point`, (x,y,z) → `st_make_point_z`,
/// (x,y,z,m) → `st_make_point_zm`; `ST_MakePointM` (x,y,m) →
/// `st_make_point_m`; `ST_Point` (x,y) → `st_point`, (x,y,srid) →
/// `st_point_srid`. `ST_PointInsideCircle` returns `Bool`; every other
/// declaration returns `Geometry`.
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
            /// Returns the input text rendered as a collection of letter geometries.
            ///
            /// SQL: `ST_Letters`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_letters;
            ///
            /// let _expr = st_letters("PostGIS");
            /// ```
            #[sql_name="__stub_ST_Letters"]
            fn st_letters(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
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
            /// Returns a POINT geometry from X and Y coordinates.
            ///
            /// SQL: `ST_MakePoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_make_point;
            ///
            /// let _expr = st_make_point(1.0, 2.0);
            /// ```
            #[sql_name="__stub_ST_MakePoint"]
            fn st_make_point(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINTZ geometry from X, Y and Z coordinates.
            ///
            /// SQL: `ST_MakePoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_make_point_z;
            ///
            /// let _expr = st_make_point_z(1.0, 2.0, 3.0);
            /// ```
            #[sql_name="__stub_ST_MakePoint"]
            fn st_make_point_z(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINTZM geometry from X, Y, Z and M coordinates.
            ///
            /// SQL: `ST_MakePoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_make_point_zm;
            ///
            /// let _expr = st_make_point_zm(1.0, 2.0, 3.0, 4.0);
            /// ```
            #[sql_name="__stub_ST_MakePoint"]
            fn st_make_point_zm(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p4: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINTM geometry from X, Y and M coordinates.
            ///
            /// SQL: `ST_MakePointM`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_make_point_m;
            ///
            /// let _expr = st_make_point_m(1.0, 2.0, 3.0);
            /// ```
            #[sql_name="__stub_ST_MakePointM"]
            fn st_make_point_m(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Float8),
                p3: $crate::geo_nul!($flag, ::diesel::sql_types::Float8)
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
