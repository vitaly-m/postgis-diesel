# Proposal

## Why

Библиотека `postgis_diesel` предоставляет только ~22 SQL-функции PostGIS (в основном топологические отношения) при 296 функциях в reference-руководстве PostGIS 3.4. Отправной точкой была глава 8 руководства PostGIS 1.5, но ряд её имён удалён/переименован в PostGIS 2.x–3.x (`ST_Force_2D` → `ST_Force2D`, `ST_Accum`, `ST_Mem_Size`), а тестовый контур репозитория — `postgis/postgis:15-3.3`. Эталон набора в этом change — современные имена PostGIS 3.x; категории из 1.5 использованы только как карта.

Первая волна — скалярные функции (возвращают `Bool`/`Integer`/`Float8`/`Text`/`Bytea`): они не требуют новых Rust/SQL-типов и дают основную массу повседневной выразительности (фильтры `.filter(st_area(...).gt(x))`, выборки `.select(st_as_geojson(...))`).

## What Changes

Добавляется 52 SQL-функции PostGIS (73 Rust-деклараций с учётом арностей) в пяти группах (точные сигнатуры — в delta-spec):

- **Geometry Accessors (скалярные), 18**: `ST_CoordDim`, `ST_Dimension`, `ST_GeometryType`, `ST_IsClosed`, `ST_IsCollection`, `ST_IsEmpty`, `ST_IsRing`, `ST_IsSimple`, `ST_M`, `ST_NDims`, `ST_NPoints`, `ST_NRings`, `ST_NumGeometries`, `ST_NumInteriorRing(s)`, `ST_NumPoints`, `ST_Z`, `ST_Zmflag`.
- **Measurement, 19** (включая 3D/2D-варианты): `ST_Angle`, `ST_Area`, `ST_Azimuth`, `ST_Distance` (+`Sphere`/`Spheroid`), `ST_Length` (+`2D`/`Spheroid`), `ST_MaxDistance`, `ST_MinimumClearance`, `ST_Perimeter` (+`2D`), `ST_FrechetDistance`, `ST_HausdorffDistance`, `ST_3DDistance`, `ST_3DLength`, `ST_3DPerimeter`, `ST_3DMaxDistance`.
- **Geometry Validation, 2**: `ST_IsValid` (+арность с flags), `ST_IsValidReason`.
- **SRS (скаляр), 1**: `ST_SRID`.
- **Geometry Output, 12 SQL-функций / 27 деклараций**: `ST_AsText`, `ST_AsEWKT`, `ST_AsBinary`, `ST_AsEWKB`, `ST_AsHEXEWKB`, `ST_AsGeoJSON`, `ST_AsGML`, `ST_AsKML`, `ST_AsSVG`, `ST_AsEncodedPolyline`, `ST_AsLatLonText`, `ST_GeoHash` (опциональные параметры PostGIS — фиксированным набором арностей по существующему паттерну `st_relate_bnr`).

Модификация внутренней структуры: декларации функций переносятся в `macro_rules!`-генератор, из которого собираются оба публичных модуля — `functions` (NOT NULL) и `functions_nullable` (Nullable). Публичные пути и имена функций не меняются; существующие 22 функции мигрируют в генератор без изменения API.

Вне объёма (фиксируется как out-of-scope): агрегаты и Box2D/Box3D, set-returning (`ST_Dump*`), нишевые форматы (`ST_AsMVT*`, Geobuf, FlatGeobuf, TWKB, MARC21, X3D), deprecated-алиасы (`ST_MakePoint`, `ST_MakePointM`, `ST_MemSize`, `ST_Summary`), curve-специфичные (`ST_ForceCurve`, `ST_CurveToLine`, `ST_HasArc`, `ST_LineToCurve`), rowtype-возвращаемые (`ST_IsValidDetail`), SFCGAL/topology/clustering/trajectory, все geometry-возвращающие функции (следующий change `add-postgis-geometry-functions`).

## Capabilities

### New Capabilities
- `postgis-sql-functions`: типобезопасные привязки SQL-функций PostGIS к Diesel DSL — правила деклараций (имена, арности, nullability, generics `GeoType`), публичные модули `functions`/`functions_nullable` и покрытие скалярных функций PostGIS 3.x (accessors, measures, validation, SRS, output).

### Modified Capabilities

(нет — существующих спецификаций в `openspec/specs/` нет)

## Impact

- `src/functions.rs`, `src/functions_nullable.rs` — перегенерируются из общего генератора; публичный API аддитивен.
- `src/sql_types.rs` — возможное расширение вспомогательных элементов для генератора (без изменения `Geometry`/`Geography`/`GeoType`).
- Новые интеграционные тесты по группам (`tests/scalar_*_functions_test.rs`, паттерн существующего `tests/geom_accessors_functions_test.rs`), контур — docker `postgis/postgis:15-3.3`.
- README — раздел о покрытых SQL-функциях; rustdoc на каждой функции.
- Зависимости: нет новых. Минимальная версия PostGIS для нового набора — 3.2+ (`ST_FrechetDistance`), проверяется на 3.3.
