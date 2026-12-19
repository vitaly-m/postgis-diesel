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

// One module per function group: each file holds the group's declaration
// table macro (`<group>_fns!`), #[macro_export]-anchored at the crate root
// and invoked by the generated modules below. The large transform and
// processing tables are composed from internal sub-table macros declared in
// their group files; those two mods are #[macro_use]-imported so the
// sub-table names resolve at the expansion site (macro_rules! macros are
// not path-qualified).
mod legacy;
mod accessors;
mod measures;
mod validation;
mod output;
mod constructors_parse;
mod constructors_direct;
mod linear_ref;
#[macro_use]
mod transform;
#[macro_use]
mod processing;
mod predicates;
mod measures2;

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

