/// Geometry constructors (parsing) — parsers of text/binary/WKB-variants/
/// geohash/GML/KML/GeoJSON encodings (63 declarations / 38 SQL names,
/// specs/postgis-sql-functions/spec.md:3-85). `sql_name` values are the real
/// PostGIS names. Two-argument `*FromText`/`*FromWKB`/`*FromGML` overloads
/// carry the `_srid` suffix per design D2. Geography-returning parsers
/// (`ST_GeogFromText`, `ST_GeogFromWKB`, `ST_GeographyFromText`) return
/// `Geography`; every other declaration returns `Geometry`.
#[doc(hidden)]
#[macro_export]
macro_rules! constructors_parse_fns {
    ($flag:tt) => {
        //Constructors (parsing)

        diesel::define_sql_function! {
            /// Returns a geography value from a WKT text representation.
            ///
            /// SQL: `ST_GeogFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geog_from_text;
            ///
            /// let _expr = st_geog_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeogFromText"]
            fn st_geog_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geography);
        }

        diesel::define_sql_function! {
            /// Returns a geography value from OGC WKB binary.
            ///
            /// SQL: `ST_GeogFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geog_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geog_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_GeogFromWKB"]
            fn st_geog_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geography);
        }

        diesel::define_sql_function! {
            /// Returns a geography value from a WKT text representation (alias of ST_GeogFromText).
            ///
            /// SQL: `ST_GeographyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geography_from_text;
            ///
            /// let _expr = st_geography_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeographyFromText"]
            fn st_geography_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geography);
        }

        diesel::define_sql_function! {
            /// Returns a GEOMETRYCOLLECTION from a WKT text representation.
            ///
            /// SQL: `ST_GeomCollFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_coll_from_text;
            ///
            /// let _expr = st_geom_coll_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomCollFromText"]
            fn st_geom_coll_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a GEOMETRYCOLLECTION from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomCollFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_coll_from_text_srid;
            ///
            /// let _expr = st_geom_coll_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_GeomCollFromText"]
            fn st_geom_coll_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a GEOMETRYCOLLECTION from OGC WKB binary.
            ///
            /// SQL: `ST_GeomCollFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_coll_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_coll_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_GeomCollFromWKB"]
            fn st_geom_coll_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a GEOMETRYCOLLECTION from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomCollFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_coll_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_coll_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_GeomCollFromWKB"]
            fn st_geom_coll_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from extended WKB (includes the SRID).
            ///
            /// SQL: `ST_GeomFromEWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_ewkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_from_ewkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_GeomFromEWKB"]
            fn st_geom_from_ewkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from EWKT text (includes the SRID).
            ///
            /// SQL: `ST_GeomFromEWKT`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_ewkt;
            ///
            /// let _expr = st_geom_from_ewkt("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromEWKT"]
            fn st_geom_from_ewkt(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from GML text.
            ///
            /// SQL: `ST_GeomFromGML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_gml;
            ///
            /// let _expr = st_geom_from_gml("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromGML"]
            fn st_geom_from_gml(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from GML text. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomFromGML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_gml_srid;
            ///
            /// let _expr = st_geom_from_gml_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_GeomFromGML"]
            fn st_geom_from_gml_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a geohash string, precise to `p2` characters.
            ///
            /// SQL: `ST_GeomFromGeoHash`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_geo_hash;
            ///
            /// let _expr = st_geom_from_geo_hash("POINT(1 2)", 1);
            /// ```
            #[sql_name="ST_GeomFromGeoHash"]
            fn st_geom_from_geo_hash(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a GeoJSON text representation.
            ///
            /// SQL: `ST_GeomFromGeoJSON`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_geo_json;
            ///
            /// let _expr = st_geom_from_geo_json("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromGeoJSON"]
            fn st_geom_from_geo_json(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from KML text.
            ///
            /// SQL: `ST_GeomFromKML`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_kml;
            ///
            /// let _expr = st_geom_from_kml("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromKML"]
            fn st_geom_from_kml(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a WKT text representation.
            ///
            /// SQL: `ST_GeomFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_text;
            ///
            /// let _expr = st_geom_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeomFromText"]
            fn st_geom_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_text_srid;
            ///
            /// let _expr = st_geom_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_GeomFromText"]
            fn st_geom_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from OGC WKB binary.
            ///
            /// SQL: `ST_GeomFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_GeomFromWKB"]
            fn st_geom_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeomFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geom_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_geom_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_GeomFromWKB"]
            fn st_geom_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a WKT text representation (alias of ST_GeomFromText).
            ///
            /// SQL: `ST_GeometryFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geometry_from_text;
            ///
            /// let _expr = st_geometry_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_GeometryFromText"]
            fn st_geometry_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a geometry from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_GeometryFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_geometry_from_text_srid;
            ///
            /// let _expr = st_geometry_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_GeometryFromText"]
            fn st_geometry_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from a Google encoded polyline (`nprecision` significant digits).
            ///
            /// SQL: `ST_LineFromEncodedPolyline`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_encoded_polyline;
            ///
            /// let _expr = st_line_from_encoded_polyline("POINT(1 2)", 1);
            /// ```
            #[sql_name="ST_LineFromEncodedPolyline"]
            fn st_line_from_encoded_polyline(
                txtin: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                nprecision: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from a MULTIPOINT.
            ///
            /// SQL: `ST_LineFromMultiPoint`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_multi_point;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_from_multi_point(sql::<postgis_diesel::sql_types::Geometry>("ST_GeomFromText('POINT(1 2)')"));
            /// ```
            #[sql_name="ST_LineFromMultiPoint"]
            fn st_line_from_multi_point(
                p1: $crate::geo_nul!($flag, $crate::sql_types::Geometry)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from a WKT text representation.
            ///
            /// SQL: `ST_LineFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_text;
            ///
            /// let _expr = st_line_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_LineFromText"]
            fn st_line_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_LineFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_text_srid;
            ///
            /// let _expr = st_line_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_LineFromText"]
            fn st_line_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from OGC WKB binary.
            ///
            /// SQL: `ST_LineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_LineFromWKB"]
            fn st_line_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_LineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_line_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_line_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_LineFromWKB"]
            fn st_line_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from OGC WKB binary (alias of ST_LineFromWKB).
            ///
            /// SQL: `ST_LinestringFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_linestring_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_linestring_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_LinestringFromWKB"]
            fn st_linestring_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a LINESTRING from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_LinestringFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_linestring_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_linestring_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_LinestringFromWKB"]
            fn st_linestring_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from a WKT text representation.
            ///
            /// SQL: `ST_MLineFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_line_from_text;
            ///
            /// let _expr = st_m_line_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MLineFromText"]
            fn st_m_line_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MLineFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_line_from_text_srid;
            ///
            /// let _expr = st_m_line_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MLineFromText"]
            fn st_m_line_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from OGC WKB binary.
            ///
            /// SQL: `ST_MLineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_line_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_line_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MLineFromWKB"]
            fn st_m_line_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MLineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_line_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_line_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MLineFromWKB"]
            fn st_m_line_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from a WKT text representation.
            ///
            /// SQL: `ST_MPointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_point_from_text;
            ///
            /// let _expr = st_m_point_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MPointFromText"]
            fn st_m_point_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MPointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_point_from_text_srid;
            ///
            /// let _expr = st_m_point_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MPointFromText"]
            fn st_m_point_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from OGC WKB binary.
            ///
            /// SQL: `ST_MPointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_point_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_point_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MPointFromWKB"]
            fn st_m_point_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MPointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_point_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_point_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MPointFromWKB"]
            fn st_m_point_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from a WKT text representation.
            ///
            /// SQL: `ST_MPolyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_poly_from_text;
            ///
            /// let _expr = st_m_poly_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MPolyFromText"]
            fn st_m_poly_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MPolyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_poly_from_text_srid;
            ///
            /// let _expr = st_m_poly_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MPolyFromText"]
            fn st_m_poly_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from OGC WKB binary.
            ///
            /// SQL: `ST_MPolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_poly_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_poly_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MPolyFromWKB"]
            fn st_m_poly_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MPolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_m_poly_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_m_poly_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MPolyFromWKB"]
            fn st_m_poly_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from OGC WKB binary (alias of ST_MLineFromWKB).
            ///
            /// SQL: `ST_MultiLineFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_line_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_line_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MultiLineFromWKB"]
            fn st_multi_line_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from a WKT text representation (alias of ST_MLineFromText).
            ///
            /// SQL: `ST_MultiLineStringFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_line_string_from_text;
            ///
            /// let _expr = st_multi_line_string_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MultiLineStringFromText"]
            fn st_multi_line_string_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTILINESTRING from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MultiLineStringFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_line_string_from_text_srid;
            ///
            /// let _expr = st_multi_line_string_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MultiLineStringFromText"]
            fn st_multi_line_string_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from a WKT text representation (alias of ST_MPointFromText).
            ///
            /// SQL: `ST_MultiPointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_point_from_text;
            ///
            /// let _expr = st_multi_point_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MultiPointFromText"]
            fn st_multi_point_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from OGC WKB binary (alias of ST_MPointFromWKB).
            ///
            /// SQL: `ST_MultiPointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_point_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_point_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MultiPointFromWKB"]
            fn st_multi_point_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOINT from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MultiPointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_point_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_point_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MultiPointFromWKB"]
            fn st_multi_point_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from OGC WKB binary (alias of ST_MPolyFromWKB).
            ///
            /// SQL: `ST_MultiPolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_poly_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_poly_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_MultiPolyFromWKB"]
            fn st_multi_poly_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MultiPolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_poly_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_multi_poly_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_MultiPolyFromWKB"]
            fn st_multi_poly_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from a WKT text representation (alias of ST_MPolyFromText).
            ///
            /// SQL: `ST_MultiPolygonFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_polygon_from_text;
            ///
            /// let _expr = st_multi_polygon_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_MultiPolygonFromText"]
            fn st_multi_polygon_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a MULTIPOLYGON from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_MultiPolygonFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_multi_polygon_from_text_srid;
            ///
            /// let _expr = st_multi_polygon_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_MultiPolygonFromText"]
            fn st_multi_polygon_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from a geohash string, precise to `p2` characters.
            ///
            /// SQL: `ST_PointFromGeoHash`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_geo_hash;
            ///
            /// let _expr = st_point_from_geo_hash("POINT(1 2)", 1);
            /// ```
            #[sql_name="ST_PointFromGeoHash"]
            fn st_point_from_geo_hash(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from a WKT text representation.
            ///
            /// SQL: `ST_PointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_text;
            ///
            /// let _expr = st_point_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_PointFromText"]
            fn st_point_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PointFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_text_srid;
            ///
            /// let _expr = st_point_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_PointFromText"]
            fn st_point_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from OGC WKB binary.
            ///
            /// SQL: `ST_PointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_point_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_PointFromWKB"]
            fn st_point_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POINT from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PointFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_point_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_point_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_PointFromWKB"]
            fn st_point_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from a WKT text representation.
            ///
            /// SQL: `ST_PolyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_poly_from_text;
            ///
            /// let _expr = st_poly_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_PolyFromText"]
            fn st_poly_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PolyFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_poly_from_text_srid;
            ///
            /// let _expr = st_poly_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_PolyFromText"]
            fn st_poly_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from OGC WKB binary.
            ///
            /// SQL: `ST_PolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_poly_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_poly_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_PolyFromWKB"]
            fn st_poly_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PolyFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_poly_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_poly_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_PolyFromWKB"]
            fn st_poly_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from a WKT text representation (alias of ST_PolyFromText).
            ///
            /// SQL: `ST_PolygonFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_polygon_from_text;
            ///
            /// let _expr = st_polygon_from_text("POINT(1 2)");
            /// ```
            #[sql_name="ST_PolygonFromText"]
            fn st_polygon_from_text(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from a WKT text representation. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PolygonFromText`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_polygon_from_text_srid;
            ///
            /// let _expr = st_polygon_from_text_srid("POINT(1 2)", 4326);
            /// ```
            #[sql_name="ST_PolygonFromText"]
            fn st_polygon_from_text_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Text),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from OGC WKB binary (alias of ST_PolyFromWKB).
            ///
            /// SQL: `ST_PolygonFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_polygon_from_wkb;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_polygon_from_wkb(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"));
            /// ```
            #[sql_name="ST_PolygonFromWKB"]
            fn st_polygon_from_wkb(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }

        diesel::define_sql_function! {
            /// Returns a POLYGON from OGC WKB binary. The `srid` argument sets the spatial reference identifier explicitly.
            ///
            /// SQL: `ST_PolygonFromWKB`.
            ///
            /// ```
            /// use postgis_diesel::functions::st_polygon_from_wkb_srid;
            /// use diesel::dsl::sql;
            ///
            /// let _expr = st_polygon_from_wkb_srid(sql::<diesel::sql_types::Bytea>("decode('0101000000', 'hex')"), 4326);
            /// ```
            #[sql_name="ST_PolygonFromWKB"]
            fn st_polygon_from_wkb_srid(
                p1: $crate::geo_nul!($flag, ::diesel::sql_types::Bytea),
                p2: $crate::geo_nul!($flag, ::diesel::sql_types::Integer)
            ) -> $crate::geo_nul!($flag, $crate::sql_types::Geometry);
        }
    };
}
