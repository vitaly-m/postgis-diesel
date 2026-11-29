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

pub use crate::function_macros::accessors_generated_nullable::{
    st_coord_dim, st_dimension, st_geometry_type, st_is_closed, st_is_collection, st_is_empty,
    st_is_ring, st_is_simple, st_m, st_ndims, st_npoints, st_nrings, st_num_geometries,
    st_num_interior_ring, st_num_interior_rings, st_num_points, st_srid, st_z, st_zmflag,
};

pub use crate::function_macros::measures_generated_nullable::{
    st_3d_distance, st_3d_length, st_3d_max_distance, st_3d_perimeter, st_angle, st_angle_3pts,
    st_angle_4pts, st_area, st_azimuth, st_distance, st_distance_sphere, st_distance_spheroid,
    st_frechet_distance, st_frechet_distance_densify, st_hausdorff_distance,
    st_hausdorff_distance_densify, st_length, st_length_2d, st_length_spheroid, st_max_distance,
    st_minimum_clearance, st_perimeter, st_perimeter_2d,
};

pub use crate::function_macros::validation_generated_nullable::{
    st_is_valid, st_is_valid_flags, st_is_valid_reason,
};

pub use crate::function_macros::output_generated_nullable::{
    st_as_binary, st_as_binary_endian, st_as_encoded_polyline, st_as_encoded_polyline_precision,
    st_as_ewkb, st_as_ewkb_endian, st_as_ewkt, st_as_ewkt_maxdd, st_as_geojson,
    st_as_geojson_maxdd, st_as_geojson_maxdd_options, st_as_gml, st_as_gml_maxdd,
    st_as_gml_maxdd_options, st_as_hexewkb, st_as_hexewkb_encoding, st_as_kml, st_as_kml_maxdd,
    st_as_latlon_text, st_as_latlon_text_format, st_as_svg, st_as_svg_rel, st_as_svg_rel_maxdd,
    st_as_text, st_as_text_maxdd, st_geohash, st_geohash_maxchars,
};
