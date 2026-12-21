/// Scalar validation functions ("Validation" section, 3 declarations / 2 SQL names).
///
/// `ST_IsValid` (base arity and the `flags: Integer`
/// arity as a separate Rust function `st_is_valid_flags` via suffix
/// naming) and `ST_IsValidReason`. Arguments — `Geometry`,
/// return — `Bool`/`Text`. `sql_name` — real PostGIS names (`ST_*`).
#[doc(hidden)]
#[macro_export]
macro_rules! validation_fns {
    ($flag:tt) => {
        //Validation*******************************************************************************

        diesel::define_sql_function! {
            /// Whether the geometry is valid.
            ///
            /// SQL: `ST_IsValid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_valid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_valid(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_IsValid"]
            fn st_is_valid(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Whether the geometry is valid, with flags controlling the checks.
            /// PostGIS exposes the flag arity as `ST_IsValid(geom, flags)`
            /// (the standalone `ST_IsValidFlags` SQL name does not exist);
            /// the Rust suffix `_flags` follows the suffix naming convention.
            ///
            /// SQL: `ST_IsValid`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_valid_flags;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_valid_flags(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 0);
            /// ```
            #[sql_name="ST_IsValid"]
            fn st_is_valid_flags(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                flags: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bool);
        }

        diesel::define_sql_function! {
            /// Reason string for an invalid geometry (empty/no-op message when valid).
            ///
            /// SQL: `ST_IsValidReason`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_is_valid_reason;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_is_valid_reason(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_IsValidReason"]
            fn st_is_valid_reason(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }
    };
}
