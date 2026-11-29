#![cfg(feature = "diesel")]
//! NOT NULL-версии SQL-функций PostGIS.
//!
//! Декларации порождаются макро-генератором [`crate::legacy_fns`]
//! (см. `src/function_macros.rs`) и реэкспортируются здесь; публичные
//! пути модуля не меняются.

pub use crate::function_macros::legacy_generated_strict::{
    st_3d_intersects, st_buffer, st_contains, st_contains_properly, st_covered_by, st_covers,
    st_crosses, st_d_within, st_disjoint, st_equals, st_intersects, st_line_crossing_direction,
    st_ordering_equals, st_overlaps, st_relate, st_relate_bnr, st_relate_check, st_relate_match,
    st_segmentize, st_subdivide, st_touches, st_within, st_x, st_y,
};

pub use crate::function_macros::accessors_generated_strict::{
    st_coord_dim, st_dimension, st_geometry_type, st_is_closed, st_is_collection, st_is_empty,
    st_is_ring, st_is_simple, st_m, st_ndims, st_npoints, st_nrings, st_num_geometries,
    st_num_interior_ring, st_num_interior_rings, st_num_points, st_srid, st_z, st_zmflag,
};
