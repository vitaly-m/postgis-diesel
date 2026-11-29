## ADDED Requirements

### Requirement: Генератор деклараций с двойной nullability
Библиотека SHALL порождать декларации SQL-функций из одного `macro_rules!`-генератора (файл `src/function_macros.rs`), собирающего модуль `postgis_diesel::functions` с типом возврата `T`, а модуль `postgis_diesel::functions_nullable` — с `Nullable<T>`; арность, SQL-имена и порядок аргументов в обоих модулях обязано задаёт одна таблица генератора. Эталон сигнатур — руководство PostGIS 3.4; в дельта-таблицах `G` = `<G: GeoType>`, `geom` = `Geometry`, типы — из `diesel::sql_types`.

#### Scenario: Одна таблица — два модуля
- **WHEN** в таблицу генератора добавлена функция `st_foo(geom) -> Integer`
- **THEN** компилируются и `functions::st_foo(...)` с типом результата `Integer`, и `functions_nullable::st_foo(...)` с типом `Nullable<Integer>`

#### Scenario: NULL на входе nullable-модуля
- **WHEN** `functions_nullable::st_area` вызвана на колонке со значением SQL NULL и выполнена `.load::<Option<f64>>()`
- **THEN** возвращается `None` без ошибки

### Requirement: Сохранение существующего публичного API
Весь существующий публичный API — 24 Rust-декларации, соответствующие 22 различным SQL-именам PostGIS (перечислены в сценарии; `st_relate`, `st_relate_check` и `st_relate_bnr` — три арности одного SQL-имени `ST_Relate`) — SHALL остаться под теми же путями `functions::` / `functions_nullable::`, с теми же сигнатурами и SQL-именами после миграции в генератор.

#### Scenario: Перечень сохраняемых функций
- **WHEN** change применён
- **THEN** под обоими модулями доступны с прежними сигнатурами: `st_3d_intersects`, `st_buffer`, `st_contains`, `st_contains_properly`, `st_covered_by`, `st_covers`, `st_crosses`, `st_disjoint`, `st_d_within`, `st_equals`, `st_intersects`, `st_line_crossing_direction`, `st_ordering_equals`, `st_overlaps`, `st_relate`, `st_relate_check`, `st_relate_bnr`, `st_relate_match`, `st_segmentize`, `st_subdivide`, `st_touches`, `st_within`, `st_x`, `st_y`

#### Scenario: Сборка существующих интеграционных тестов без правок
- **WHEN** применён генератор и выполняется `cargo test --all-features --no-run`
- **THEN** все существующие тестовые файлы компилируются без изменений

### Requirement: Скалярные accessors геометрий
Библиотека SHALL предоставлять 19 скалярных функций accessors/SRS по нормативной таблице сценария, в обоих модулях nullability.

#### Scenario: Нормативная таблица accessors
- **WHEN** собираются модули `functions` и `functions_nullable`
- **THEN** доступны ровно эти декларации:

| SQL | Rust | Аргументы | Возврат |
|---|---|---|---|
| ST_CoordDim | st_coord_dim | geom | SmallInt |
| ST_Dimension | st_dimension | geom | Integer |
| ST_GeometryType | st_geometry_type | geom | Text |
| ST_IsClosed | st_is_closed | geom | Bool |
| ST_IsCollection | st_is_collection | geom | Bool |
| ST_IsEmpty | st_is_empty | geom | Bool |
| ST_IsRing | st_is_ring | geom | Bool |
| ST_IsSimple | st_is_simple | geom | Bool |
| ST_M | st_m | geom | Float8 |
| ST_NDims | st_ndims | geom | SmallInt |
| ST_NPoints | st_npoints | geom | Integer |
| ST_NRings | st_nrings | geom | Integer |
| ST_NumGeometries | st_num_geometries | geom | Integer |
| ST_NumInteriorRing | st_num_interior_ring | geom | Integer |
| ST_NumInteriorRings | st_num_interior_rings | geom | Integer |
| ST_NumPoints | st_num_points | geom | Integer |
| ST_SRID | st_srid | geom | Integer |
| ST_Z | st_z | geom | Float8 |
| ST_Zmflag | st_zmflag | geom | SmallInt |

#### Scenario: Измерения точечной 3D-геометрии
- **WHEN** для `POINT Z (1 2 3)` выбрать `st_z`, `st_ndims`, `st_zmflag`
- **THEN** получаем `3.0`, `3`, `2` соответственно

#### Scenario: Тип геометрии как текст
- **WHEN** для `POLYGON` выбрать `st_geometry_type`
- **THEN** возвращается строка `ST_Polygon`

### Requirement: Функции измерений
Библиотека SHALL предоставлять 23 декларации измерительных функций (19 SQL-имён) по нормативной таблице сценария, в обоих модулях nullability.

#### Scenario: Нормативная таблица измерений
- **WHEN** собираются модули `functions` и `functions_nullable`
- **THEN** доступны ровно эти декларации:

| SQL | Rust | Аргументы | Возврат |
|---|---|---|---|
| ST_Angle | st_angle | line1: geom, line2: geom | Float8 |
| ST_Angle | st_angle_3pts | p1: geom, p2: geom, p3: geom | Float8 |
| ST_Angle | st_angle_4pts | p1: geom, p2: geom, p3: geom, p4: geom | Float8 |
| ST_Area | st_area | G | Float8 |
| ST_Azimuth | st_azimuth | origin: G, target: G | Float8 |
| ST_Distance | st_distance | left: G, right: G | Float8 |
| ST_DistanceSphere | st_distance_sphere | left: geom, right: geom | Float8 |
| ST_DistanceSpheroid | st_distance_spheroid | left: geom, right: geom, spheroid: Text | Float8 |
| ST_FrechetDistance | st_frechet_distance | left: geom, right: geom | Float8 |
| ST_FrechetDistance | st_frechet_distance_densify | left: geom, right: geom, densify_frac: Float8 | Float8 |
| ST_HausdorffDistance | st_hausdorff_distance | left: geom, right: geom | Float8 |
| ST_HausdorffDistance | st_hausdorff_distance_densify | left: geom, right: geom, densify_frac: Float8 | Float8 |
| ST_Length | st_length | G | Float8 |
| ST_Length2D | st_length_2d | geom | Float8 |
| ST_LengthSpheroid | st_length_spheroid | geom, spheroid: Text | Float8 |
| ST_MaxDistance | st_max_distance | left: geom, right: geom | Float8 |
| ST_MinimumClearance | st_minimum_clearance | geom | Float8 |
| ST_Perimeter | st_perimeter | G | Float8 |
| ST_Perimeter2D | st_perimeter_2d | geom | Float8 |
| ST_3DDistance | st_3d_distance | left: geom, right: geom | Float8 |
| ST_3DLength | st_3d_length | geom | Float8 |
| ST_3DPerimeter | st_3d_perimeter | geom | Float8 |
| ST_3DMaxDistance | st_3d_max_distance | left: geom, right: geom | Float8 |

#### Scenario: Площадь и периметр квадрата
- **WHEN** для `POLYGON((0 0, 2 0, 2 2, 0 2, 0 0))` выбрать `st_area` и `st_perimeter`
- **THEN** получаем `4.0` и `8.0`

#### Scenario: 3D-длина отрезка с Z
- **WHEN** для `LINESTRING Z (0 0 0, 0 0 4)` выбрать `st_length` и `st_3d_length`
- **THEN** получаем `4.0` и `4.0`, а для `LINESTRING Z (3 4 0, 3 4 12)` — `0.0` (2D-проекция) и `12.0` (3D) соответственно

#### Scenario: Сферическое расстояние
- **WHEN** `st_distance_sphere` между `(0 0)` и `(0 1)` (SRID 4326)
- **THEN** результат ≈ 111195 м (допуск 1 %)

### Requirement: Валидация геометрий
Библиотека SHALL предоставлять функции валидации по нормативной таблице сценария, в обоих модулях nullability.

#### Scenario: Нормативная таблица валидации
- **WHEN** собираются модули `functions` и `functions_nullable`
- **THEN** доступны ровно эти декларации:

| SQL | Rust | Аргументы | Возврат |
|---|---|---|---|
| ST_IsValid | st_is_valid | geom | Bool |
| ST_IsValid | st_is_valid_flags | geom, flags: Integer | Bool |
| ST_IsValidReason | st_is_valid_reason | geom | Text |

#### Scenario: Некорректная бабочка
- **WHEN** для `POLYGON((0 0, 2 2, 0 2, 2 0, 0 0))` выбрать `st_is_valid`
- **THEN** получаем `false`

#### Scenario: Причина некорректности
- **WHEN** для той же геометрии выбрать `st_is_valid_reason`
- **THEN** возвращается строка, содержащая `Self-intersection`

### Requirement: Вывод геометрий в текстовые/бинарные форматы
Библиотека SHALL предоставлять 27 деклараций вывода (12 SQL-имён) по нормативной таблице сценария, в обоих модулях nullability. Общий объём change — 52 SQL-функции PostGIS, 72 Rust-декларации (19 accessors/SRS + 23 measures + 3 validation + 27 output).

#### Scenario: Нормативная таблица вывода
- **WHEN** собираются модули `functions` и `functions_nullable`
- **THEN** доступны ровно эти декларации:

| SQL | Rust | Аргументы | Возврат |
|---|---|---|---|
| ST_AsText | st_as_text | G | Text |
| ST_AsText | st_as_text_maxdd | G, maxdd: Integer | Text |
| ST_AsEWKT | st_as_ewkt | G | Text |
| ST_AsEWKT | st_as_ewkt_maxdd | G, maxdd: Integer | Text |
| ST_AsBinary | st_as_binary | G | Bytea |
| ST_AsBinary | st_as_binary_endian | G, endian: Text | Bytea |
| ST_AsEWKB | st_as_ewkb | geom | Bytea |
| ST_AsEWKB | st_as_ewkb_endian | geom, endian: Text | Bytea |
| ST_AsHEXEWKB | st_as_hexewkb | geom | Text |
| ST_AsHEXEWKB | st_as_hexewkb_encoding | geom, encoding: Text | Text |
| ST_AsGeoJSON | st_as_geojson | G | Text |
| ST_AsGeoJSON | st_as_geojson_maxdd | G, maxdd: Integer | Text |
| ST_AsGeoJSON | st_as_geojson_maxdd_options | G, maxdd: Integer, options: Integer | Text |
| ST_AsGML | st_as_gml | G | Text |
| ST_AsGML | st_as_gml_maxdd | G, maxdd: Integer | Text |
| ST_AsGML | st_as_gml_maxdd_options | G, maxdd: Integer, options: Integer | Text |
| ST_AsKML | st_as_kml | G | Text |
| ST_AsKML | st_as_kml_maxdd | G, maxdd: Integer | Text |
| ST_AsSVG | st_as_svg | G | Text |
| ST_AsSVG | st_as_svg_rel | G, rel: Integer | Text |
| ST_AsSVG | st_as_svg_rel_maxdd | G, rel: Integer, maxdd: Integer | Text |
| ST_AsEncodedPolyline | st_as_encoded_polyline | geom | Text |
| ST_AsEncodedPolyline | st_as_encoded_polyline_precision | geom, precision: Integer | Text |
| ST_AsLatLonText | st_as_latlon_text | geom | Text |
| ST_AsLatLonText | st_as_latlon_text_format | geom, format: Text | Text |
| ST_GeoHash | st_geohash | geom | Text |
| ST_GeoHash | st_geohash_maxchars | geom, maxchars: Integer | Text |

#### Scenario: WKT с ограничением знаков
- **WHEN** для `POINT(1.123456789 2.987654321)` выбрать `st_as_text_maxdd(g, 2)`
- **THEN** возвращается `POINT(1.12 2.99)`

#### Scenario: GeoJSON корректен
- **WHEN** для `POINT(1 2)` выбрать `st_as_geojson`
- **THEN** возвращается строка, парсящаяся как GeoJSON с `"type":"Point"`

#### Scenario: Бинарные форматы
- **WHEN** для `POINT(1 2)` выбрать `st_as_binary` и `st_as_ewkb`
- **THEN** возвращаются `Vec<u8>`, парсящие существующим декодером EWKB библиотеки в эквивалентную геометрию

### Requirement: Соглашения имён и арностей
Rust-имя каждой функции SHALL быть `st_` + snake_case(SQL-имя); базовое Rust-имя соответствует канонической (наиболее общей) арности, дополнительная арность опционального параметра — суффикс по первому дополнительному параметру (`_maxdd`, `_flags`, `_endian`, `_encoding`, `_rel`, `_precision`, `_format`, `_maxchars`, `_densify`, `_3pts`, `_4pts`, `_options` — накопительно). Имена из нормативных таблиц — публичный контракт.

#### Scenario: Суффиксная арность не конфликтует
- **WHEN** в одном модуле объявлены `st_as_gml`, `st_as_gml_maxdd`, `st_as_gml_maxdd_options`
- **THEN** все три резолвятся раздельно и каждая вызывает SQL-имя `ST_AsGML` нужной арности

### Requirement: Минимальная версия PostGIS
Каждая новая функция SHALL существовать в PostGIS 3.3 (контур docker-compose); документация библиотеки обязана указывать общие требования ≥ 3.0, а `st_frechet_distance`/`st_frechet_distance_densify` — явно помечать требование PostGIS ≥ 3.2.

#### Scenario: Обнаружение отсутствующей функции в тестовом контуре
- **WHEN** интеграционный тест вызывает функцию, отсутствующую в PostGIS 3.3
- **THEN** тест падает с `function ... does not exist`, и такая функция не входит в релиз до подтверждения
