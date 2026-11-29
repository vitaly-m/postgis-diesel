#![cfg(feature = "diesel")]
//! Nullable-версии SQL-функций PostGIS (`Nullable<T>` в аргументах и возврате).
//!
//! Декларации порождаются тем же макро-генератором [`crate::legacy_fns`]
//! с флагом `yes` (см. `src/function_macros.rs`) и реэкспортируются здесь;
//! публичные пути модуля не меняются.

pub use crate::function_macros::legacy_generated_nullable::{
    st_3d_intersects, st_buffer, st_contains, st_contains_properly, st_covered_by, st_covers,
    st_crosses, st_d_within, st_disjoint, st_equals, st_intersects, st_line_crossing_direction,
    st_ordering_equals, st_overlaps, st_relate, st_relate_bnr, st_relate_check, st_relate_match,
    st_segmentize, st_subdivide, st_touches, st_within, st_x, st_y,
};
