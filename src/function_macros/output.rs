/// Scalar output functions ("Output" section, 27 declarations / 12 SQL names).
///
/// Normative spec table: `ST_AsText`, `ST_AsEWKT`, `ST_AsBinary`,
/// `ST_AsEWKB`, `ST_AsHEXEWKB`, `ST_AsGeoJSON`, `ST_AsGML`, `ST_AsKML`,
/// `ST_AsSVG`, `ST_AsEncodedPolyline`, `ST_AsLatLonText`, `ST_GeoHash`.
/// Base argument — `G: GeoType` (geometry/geography) for
/// `ST_AsText/EWKT/Binary/GeoJSON/GML/KML/SVG`, `Geometry` only for
/// `ST_AsEWKB/HEXEWKB/EncodedPolyline/LatLonText` and `ST_GeoHash`.
/// Return — `Text`; binary outputs — `Bytea` (read into `Vec<u8>`).
/// Extra arities of optional parameters use cumulative suffixes
/// (`_maxdd`, `_options`, `_endian`, `_encoding`, `_rel`, `_precision`,
/// `_format`, `_maxchars`).
#[doc(hidden)]
#[macro_export]
macro_rules! output_fns {
    ($flag:tt) => {
        //Output***********************************************************************************

        diesel::define_sql_function! {
            /// Well-known text representation of the geometry.
            ///
            /// SQL: `ST_AsText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_text;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_text(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsText"]
            fn st_as_text<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Well-known text with coordinates rounded to `maxdd` decimal digits.
            ///
            /// SQL: `ST_AsText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_text_maxdd;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_text_maxdd(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 2);
            /// ```
            #[sql_name="ST_AsText"]
            fn st_as_text_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Extended well-known text (includes SRID).
            ///
            /// SQL: `ST_AsEWKT`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_ewkt;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_ewkt(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsEWKT"]
            fn st_as_ewkt<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Extended well-known text with coordinates rounded to `maxdd` decimal digits.
            ///
            /// SQL: `ST_AsEWKT`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_ewkt_maxdd;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_ewkt_maxdd(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 2);
            /// ```
            #[sql_name="ST_AsEWKT"]
            fn st_as_ewkt_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Well-known binary representation of the geometry.
            ///
            /// SQL: `ST_AsBinary`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_binary;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_binary(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsBinary"]
            fn st_as_binary<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Well-known binary with byte order `endian` (`NDR` or `XDR`).
            ///
            /// SQL: `ST_AsBinary`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_binary_endian;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_binary_endian(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "NDR");
            /// ```
            #[sql_name="ST_AsBinary"]
            fn st_as_binary_endian<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                endian: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Extended well-known binary (includes SRID).
            ///
            /// SQL: `ST_AsEWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_ewkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_ewkb(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsEWKB"]
            fn st_as_ewkb(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Extended well-known binary with byte order `endian` (`NDR` or `XDR`).
            ///
            /// SQL: `ST_AsEWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_ewkb_endian;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_ewkb_endian(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "NDR");
            /// ```
            #[sql_name="ST_AsEWKB"]
            fn st_as_ewkb_endian(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                endian: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Bytea);
        }

        diesel::define_sql_function! {
            /// Hex-encoded (E)WKB representation of the geometry.
            ///
            /// SQL: `ST_AsHEXEWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_hexewkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_hexewkb(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsHEXEWKB"]
            fn st_as_hexewkb(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Hex-encoded (E)WKB with explicit `encoding` (`XDR`, `NDR`, `XDR-NDR` or `NDR-XDR`).
            ///
            /// SQL: `ST_AsHEXEWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_hexewkb_encoding;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_hexewkb_encoding(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "NDR");
            /// ```
            #[sql_name="ST_AsHEXEWKB"]
            fn st_as_hexewkb_encoding(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                encoding: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON representation of the geometry.
            ///
            /// SQL: `ST_AsGeoJSON`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_geojson;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_geojson(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsGeoJSON"]
            fn st_as_geojson<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON with coordinates rounded to `maxdd` decimal digits.
            ///
            /// SQL: `ST_AsGeoJSON`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_geojson_maxdd;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_geojson_maxdd(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 2);
            /// ```
            #[sql_name="ST_AsGeoJSON"]
            fn st_as_geojson_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GeoJSON with `maxdd` digits and `options` flags (e.g. version, bbox, CRS).
            ///
            /// SQL: `ST_AsGeoJSON`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_geojson_maxdd_options;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_geojson_maxdd_options(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 2, 0);
            /// ```
            #[sql_name="ST_AsGeoJSON"]
            fn st_as_geojson_maxdd_options<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                options: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML representation of the geometry.
            ///
            /// SQL: `ST_AsGML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_gml;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_gml(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsGML"]
            fn st_as_gml<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML with coordinates rounded to `maxdd` decimal digits.
            ///
            /// SQL: `ST_AsGML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_gml_maxdd;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_gml_maxdd(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 2);
            /// ```
            #[sql_name="ST_AsGML"]
            fn st_as_gml_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// GML with `maxdd` digits and `options` flags (GML version, etc.).
            ///
            /// SQL: `ST_AsGML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_gml_maxdd_options;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_gml_maxdd_options(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 2, 0);
            /// ```
            #[sql_name="ST_AsGML"]
            fn st_as_gml_maxdd_options<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                options: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// KML representation of the geometry.
            ///
            /// SQL: `ST_AsKML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_kml;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_kml(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsKML"]
            fn st_as_kml<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// KML with coordinates rounded to `maxdd` decimal digits.
            ///
            /// SQL: `ST_AsKML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_kml_maxdd;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_kml_maxdd(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 2);
            /// ```
            #[sql_name="ST_AsKML"]
            fn st_as_kml_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG representation of the geometry.
            ///
            /// SQL: `ST_AsSVG`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_svg;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_svg(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsSVG"]
            fn st_as_svg<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG with relative coordinates (`rel`: 0 absolute, 1 relative).
            ///
            /// SQL: `ST_AsSVG`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_svg_rel;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_svg_rel(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 0);
            /// ```
            #[sql_name="ST_AsSVG"]
            fn st_as_svg_rel<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                rel: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// SVG with `rel` coordinates rounded to `maxdd` decimal digits.
            ///
            /// SQL: `ST_AsSVG`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_svg_rel_maxdd;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_svg_rel_maxdd(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 0, 2);
            /// ```
            #[sql_name="ST_AsSVG"]
            fn st_as_svg_rel_maxdd<G: $crate::sql_types::GeoType>(
                geom: $crate::geo_nul!($flag, G),
                rel: $crate::geo_nul!($flag, ::diesel::sql_types::Integer),
                maxdd: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Google-encoded polyline representation of the geometry.
            ///
            /// SQL: `ST_AsEncodedPolyline`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_encoded_polyline;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_encoded_polyline(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsEncodedPolyline"]
            fn st_as_encoded_polyline(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Google-encoded polyline with `precision` significant digits.
            ///
            /// SQL: `ST_AsEncodedPolyline`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_encoded_polyline_precision;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_encoded_polyline_precision(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 6);
            /// ```
            #[sql_name="ST_AsEncodedPolyline"]
            fn st_as_encoded_polyline_precision(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                precision: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Human-readable DMS latitude/longitude text of a point.
            ///
            /// SQL: `ST_AsLatLonText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_latlon_text;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_latlon_text(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_AsLatLonText"]
            fn st_as_latlon_text(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// DMS latitude/longitude text of a point in the given `format`.
            ///
            /// SQL: `ST_AsLatLonText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_as_latlon_text_format;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_as_latlon_text_format(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), "D M S");
            /// ```
            #[sql_name="ST_AsLatLonText"]
            fn st_as_latlon_text_format(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                format: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Geohash string of the point (up to 12 characters).
            ///
            /// SQL: `ST_GeoHash`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geohash;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geohash(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_GeoHash"]
            fn st_geohash(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }

        diesel::define_sql_function! {
            /// Geohash string of the point truncated to `maxchars` characters.
            ///
            /// SQL: `ST_GeoHash`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geohash_maxchars;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geohash_maxchars(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"), 3);
            /// ```
            #[sql_name="ST_GeoHash"]
            fn st_geohash_maxchars(
                geom: $crate::geo_nul!($flag, $crate::sql_types::Geometry),
                maxchars: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, ::diesel::sql_types::Text);
        }
    };
}
