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
        transform_fns_affine_force!($flag);
        transform_fns_rotate_scale!($flag);
        transform_fns_transform_translate!($flag);
    };
}

macro_rules! transform_fns_affine_force {
    ($flag:tt) => {
        //Affine, flip, force-dimension and precision operations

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
    };
}

macro_rules! transform_fns_rotate_scale {
    ($flag:tt) => {
        //Rotate, scale, scroll and longitude-shift operations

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
    };
}

macro_rules! transform_fns_transform_translate {
    ($flag:tt) => {
        //Transform, translate and wrap operations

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
