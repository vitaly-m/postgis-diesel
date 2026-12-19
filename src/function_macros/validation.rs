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
