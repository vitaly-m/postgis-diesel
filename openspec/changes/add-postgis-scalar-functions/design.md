# Design

## Context

Паттерн репозитория: `diesel::define_sql_function!` c `#[sql_name=...]`, по одной декларации на Rust-имя; опциональные параметры PostGIS переданы отдельными именами с суффиксом (`st_relate` / `st_relate_bnr` / `st_relate_check`); общая применимость к `Geometry|Geography` — через `<G: GeoType>`. Каждая функция продублирована вручную в двух модулях: `src/functions.rs` (NOT NULL) и `src/functions_nullable.rs` (`Nullable<…>` в аргументах и возвращаемом типе), имена Rust-функций одинаковые, различие — путь импорта. Интеграционные тесты — по одному файлу на группу (`tests/geom_accessors_functions_test.rs`), postgres-only (`#![cfg(feature = "postgres")]`), таблица-фикстура через `diesel::sql_query`, БД — docker `postgis/postgis:15-3.3`.

Эталон набора — `postgis.net/docs/manual-3.4/reference.html` (296 функций, категории `Geometry Accessors`, `Measurement`, `Geometry Validation`, `SRS`, `Geometry Outputs`). Категории главы 8 руководства 1.5 использованы только как карта; имена, удалённые в PostGIS 2.x–3.x, не включаются.

Проверено одноразовым зондом в этом worktree (затем откачен; `cargo check --features postgres` и `cargo clippy --all-targets` — без ошибок):
1. `define_sql_function!` принимает типы, порождённые вложенным `macro_rules!` (макро-вызов на месте `:ty`-фрагмента — и в аргументах, и в возвращаемом типе).
2. Переключение `Nullable<T>`/`T` флагом-`tt` (`yes|no`) работает внутри одной генерируемой декларации.
3. Типы в развёртке нужно писать полными путями (`$crate::sql_types::Geometry`, `::diesel::sql_types::Nullable<…>`), иначе они не резолвятся в модуле-потребителе.
4. Generic-аргумент `<G: $crate::sql_types::GeoType>` в порождённой декларации компилируется; порождённая nullable-функция требует `AsExpression<Nullable<…>>` (ожидание подтверждено note'ом rustc).

## Goals / Non-Goals

**Goals:**
- ~56 деклараций скалярных SQL-функций PostGIS 3.x (состав и сигнатуры — в delta-spec `specs/postgis-sql-functions/spec.md`), одинаково доступных в `functions` и `functions_nullable`.
- Единый источник декларации для обеих nullability-версий (макро-генератор вместо ручного дублирования).
- Публичный API существующих 22 функций не меняется (пути, имена, сигнатуры).
- Интеграционные тесты по группам против docker `postgis/postgis:15-3.3`.

**Non-Goals:**
- Geometry-возвращающие функции — следующий change (`add-postgis-geometry-functions`).
- Агрегаты и Box2D/Box3D, SRF (`ST_Dump*`), нишевые форматы (`ST_AsMVT*`, Geobuf, FlatGeobuf, TWKB, MARC21, X3D), deprecated-алиасы (`ST_MakePoint`, `ST_MakePointM`, `ST_MemSize`, `ST_Summary`), curve-функции, rowtype-возвращаемые (`ST_IsValidDetail`), SFCGAL/topology/clustering/trajectory.
- Поддержка вызова функций на sqlite-бэкенде (SQL PostGIS-специфичен; как и сейчас — postgres-гейт тестов).
- Смена поддерживаемого диапазона версий PostGIS (новый набор требует 3.2+, тестируется на 3.3; фиксируется в README).

## Decisions

### D1. Макро-генератор nullability вместо ручного дублирования
Новый приватный модуль `src/function_macros.rs` содержит:
- `geo_nul!($flag, $t)` — обёртка `Nullable<T>` по флагу `yes|no` (полные пути типов — см. факт 3 Контекста);
- по одному `#[macro_export] macro_rules!` на группу функций (`scalar_accessors_fns!($flag)`, `scalar_measures_fns!($flag)`, `scalar_validation_fns!($flag)`, `scalar_srs_fns!($flag)`, `scalar_output_fns!($flag)`), внутри — блок(и) `diesel::define_sql_function!` с `geo_nul!($flag, …)` на каждом типе.
`src/functions.rs`: существующие декларации мигрируют в `legacy_fns!($flag)` и вызываются как `crate::legacy_fns!(no);` — содержимое модуля эквивалентно нынешнему. `src/functions_nullable.rs` вызывает те же макросы с `yes`.
Групповые макросы отдельными (а не один монолитный) — чтобы группы оставались независимо добавляемыми единицами работы и ревью.
Альтернативы: proc-macro (лишняя сборочная зависимость — отвергнуто); скрипт-кодоген с коммичаемым выводом (дрейф source/генерата — отвергнуто); сохранить ручной дубль (отвергнуто решением пользователя).
Риск зависимости от внутренней грамматики `define_sql_function!` (diesel 2.2) покрыт фактом 1 Контекста и CI `cargo check --all-features`.

### D2. Соглашения имён и аристий
Rust-имя = `st_` + snake_case SQL-имени (существующее правило). Базовое имя — наиболее частая арность; каждая дополнительная арность опционального параметра — отдельная функция с суффиксом по первому дополнительному параметру: `st_is_valid_flags`, `st_as_text_maxdd`, `st_as_ewkt_maxdd`, `st_as_geojson_maxdd`, `st_as_geojson_maxdd_options`, `st_as_gml_maxdd`, `st_as_gml_maxdd_options`, `st_as_kml_maxdd`, `st_as_svg_rel`, `st_as_svg_rel_maxdd`, `st_as_binary_endian`, `st_as_ewkb_endian`, `st_as_hexewkb_encoding`, `st_geohash_maxchars`, `st_as_encoded_polyline_precision`, `st_as_latlon_text_format`, `st_frechet_distance_densify`, `st_hausdorff_distance_densify`, `st_angle_3pts`, `st_angle_4pts`. Точный список имён — в спецификации (имена public API после релиза менять нельзя).

### D3. Типы
Аргументы-геометрии: `Geometry`, либо `<G: GeoType>` там, где PostGIS принимает и geography (`ST_Area`, `ST_Length`, `ST_Perimeter`, `ST_Distance`, `ST_Azimuth`, `ST_AsText/EWKT/Binary`, `ST_AsGeoJSON/GML/KML/SVG`); `ST_SRID`, `ST_GeoHash`, `ST_AsEWKB/HEXEWKB/EncodedPolyline/LatLonText`, `ST_DistanceSphere/Spheroid`, 3D/2D-меры — только `Geometry` по signature list 3.4. Числовые параметры — `Float8`/`Integer` по руководству 3.4; `ST_Zmflag` возвращает `SmallInt`; `spheroid` (WKT эллипсоида), `endian`/`format` — `Text`. Возврат: `Bool`/`Integer`/`SmallInt`/`Float8`/`Text`; бинарные выходы (`ST_AsBinary`, `ST_AsEWKB`) — `Bytea` (читается в `Vec<u8>` стандартными имплементациями diesel — новых Rust-типов не требуется). Параметр `use_spheroid` у geography-форм не выставляется (встроенный default `true`).

### D4. Тесты
Новые файлы: `tests/scalar_accessors_test.rs`, `tests/scalar_measures_test.rs`, `tests/scalar_validation_test.rs`, `tests/scalar_output_test.rs` (SRS входит в accessors). Паттерн существующего `tests/geom_accessors_functions_test.rs`: `#![cfg(feature = "postgres")]`, фикстура-таблица с несколькими геометриями (включая NULL-колонку), `.select(...)`/`.filter(...)` с проверкой ожидаемого значения на стороне Rust. Каждый тест проверяет: (а) все функции группы на NOT NULL-модуле, (б) минимум одну функцию группы на `functions_nullable` с NULL-входом → `None`. Прогон тестов — за человеком (docker compose up + cargo test), автоматическая проверка change — компиляция + clippy.

### D5. Документация
README: раздел «SQL functions» (обзор модулей и ссылку на rustdoc; без ручного перечня всех функций, чтобы не дрейфовать). `///`-док у каждой декларации — из руководства PostGIS (1–2 строки).

## Risks / Trade-offs

- **Грамматики diesel**: развёртка макроса зависит от парсера `define_sql_function!`; подтверждено на diesel 2.2 (факты 1–4), апгрейд diesel — обычным CI.
- **Двойной public-API** (`functions` + `functions_nullable`) остаётся — это совместимость; макрос лишь устраняет дублирование исходника.
- **Subset аристий GML/KML/GeoJSON**: полная матрица опций не покрывается; расширение — аддитивными суффиксными вариантами в будущих change.
- **rustdoc для генерируемых элементов**: ссылки на порождённые функции в docs видны как обычные порождённые items (проверено зондом); якоря docs могут отличаться от ручных деклараций — приемлемо.
- **ST_FrechetDistance требует PostGIS ≥ 3.2** — единственная функция с порогом выше общего (тест-контур 3.3, риск только для пользователей со старыми версиями; документируется).
- **spheroid-параметр как `Text`**: у `ST_LengthSpheroid`/`ST_DistanceSpheroid` canonical-тип параметра — `spheroid` с implicit cast от text; если prepared-запрос с bind типа `text` не резолвится на 3.3, интеграционный тест это поймает — fallback: передавать spheroid SQL-литералом (`diesel::dsl::sql::<...>`), что фиксируется в PR-описании задачи Реализации.
