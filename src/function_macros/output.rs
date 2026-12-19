/// Scalar output functions ("Output" section, 27 declarations / 12 SQL names).
///
/// Normative spec table: `ST_AsText`, `ST_AsEWKT`, `ST_AsBinary`,
/// `ST_AsEWKB`, `ST_AsHEXEWKB`, `ST_AsGeoJSON`, `ST_AsGML`, `ST_AsKML`,
/// `ST_AsSVG`, `ST_AsEncodedPolyline`, `ST_AsLatLonText`, `ST_GeoHash`.
/// Base argument — `G: GeoType` (geometry/geography) for
/// `ST_AsText/EWKT/Binary/GeoJSON/GML/KML/SVG`, `Geometry` only for
/// `ST_AsEWKB/HEXEWKB/EncodedPolyline/LatLonText` and `ST_GeoHash` (design D3).
/// Return — `Text`; binary outputs — `Bytea` (read into `Vec<u8>`).
/// Extra arities of optional parameters — suffixes per design D2
/// (`_maxdd`, `_options`, `_endian`, `_encoding`, `_rel`, `_precision`,
/// `_format`, `_maxchars` — cumulative).
#[doc(hidden)]
#[macro_export]
macro_rules! output_fns {
    ($flag:tt) => {
        //Output***********************************************************************************

        diesel::define_sql_function! {
            /// Well-known text representation of the geometry.
            #[sql_name="ST_AsText"]
            fn st_as_text<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Well-known text with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsText"]
            fn st_as_text_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Extended well-known text (includes SRID).
            #[sql_name="ST_AsEWKT"]
            fn st_as_ewkt<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Extended well-known text with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsEWKT"]
            fn st_as_ewkt_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Well-known binary representation of the geometry.
            #[sql_name="ST_AsBinary"]
            fn st_as_binary<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Well-known binary with byte order `endian` (`NDR` or `XDR`).
            #[sql_name="ST_AsBinary"]
            fn st_as_binary_endian<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                endian: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Extended well-known binary (includes SRID).
            #[sql_name="ST_AsEWKB"]
            fn st_as_ewkb(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Extended well-known binary with byte order `endian` (`NDR` or `XDR`).
            #[sql_name="ST_AsEWKB"]
            fn st_as_ewkb_endian(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                endian: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Hex-encoded (E)WKB representation of the geometry.
            #[sql_name="ST_AsHEXEWKB"]
            fn st_as_hexewkb(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Hex-encoded (E)WKB with explicit `encoding` (`XDR`, `NDR`, `XDR-NDR` or `NDR-XDR`).
            #[sql_name="ST_AsHEXEWKB"]
            fn st_as_hexewkb_encoding(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                encoding: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON representation of the geometry.
            #[sql_name="ST_AsGeoJSON"]
            fn st_as_geojson<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsGeoJSON"]
            fn st_as_geojson_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON with `maxdd` digits and `options` flags (e.g. version, bbox, CRS).
            #[sql_name="ST_AsGeoJSON"]
            fn st_as_geojson_maxdd_options<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                options: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML representation of the geometry.
            #[sql_name="ST_AsGML"]
            fn st_as_gml<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsGML"]
            fn st_as_gml_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML with `maxdd` digits and `options` flags (GML version, etc.).
            #[sql_name="ST_AsGML"]
            fn st_as_gml_maxdd_options<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                options: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// KML representation of the geometry.
            #[sql_name="ST_AsKML"]
            fn st_as_kml<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// KML with coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsKML"]
            fn st_as_kml_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG representation of the geometry.
            #[sql_name="ST_AsSVG"]
            fn st_as_svg<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG with relative coordinates (`rel`: 0 absolute, 1 relative).
            #[sql_name="ST_AsSVG"]
            fn st_as_svg_rel<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                rel: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG with `rel` coordinates rounded to `maxdd` decimal digits.
            #[sql_name="ST_AsSVG"]
            fn st_as_svg_rel_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                rel: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Google-encoded polyline representation of the geometry.
            #[sql_name="ST_AsEncodedPolyline"]
            fn st_as_encoded_polyline(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Google-encoded polyline with `precision` significant digits.
            #[sql_name="ST_AsEncodedPolyline"]
            fn st_as_encoded_polyline_precision(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                precision: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Human-readable DMS latitude/longitude text of a point.
            #[sql_name="ST_AsLatLonText"]
            fn st_as_latlon_text(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// DMS latitude/longitude text of a point in the given `format`.
            #[sql_name="ST_AsLatLonText"]
            fn st_as_latlon_text_format(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                format: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Geohash string of the point (up to 12 characters).
            #[sql_name="ST_GeoHash"]
            fn st_geohash(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Geohash string of the point truncated to `maxchars` characters.
            #[sql_name="ST_GeoHash"]
            fn st_geohash_maxchars(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                maxchars: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }
    };
}
