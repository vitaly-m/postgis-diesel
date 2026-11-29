# Tasks

Якоря — `путь:строки` от корня репозитория (worktree change). Роли: Подготовка — структура/заглушки, чтобы тесты компилировались и падали по поведению; Тест — только тесты, красные до реализации; Реализация — код, озеленяющий предыдущий тест; Контракт/Конфигурация/Документация/Проверка — по названию.

## 1. Инфраструктура генератора

- [x] 1.1 **Подготовка** — создать `src/function_macros.rs`: макро `geo_nul!` (флаг nullability → `T`/`Nullable<T>`, проверено зондом) и групповые макры `legacy_fns!`, принимаемые в `geo_nul!`; мигрировать в `legacy_fns!` все 22 существующие декларации из `src/functions.rs` / `src/functions_nullable.rs` (SQL-имена, арности, doc-комментарии сохранить); в обоих модулях оставить `use`-реэкспорт порождённых имён, публичные пути `functions::`/`functions_nullable::` не меняются. Якорь: `openspec/changes/add-postgis-scalar-functions/design.md:31-39`, `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:3-24`. Проверка: `cargo check --all-features && cargo clippy --all-features -- -D warnings && cargo test --all-features --no-run` (существующие тесты компилируются без правок).

## 2. Accessors + SRID

- [x] 2.1 **Подготовка** — групповое макро `accessors_fns!` со всеми 19 декларациями таблицы (18 accessors + `st_srid`), типы аргументов/возврата по таблице, `sql_name` — заглушки `__stub_<sql>`; подключить к обеим сборкам `geo_nul!`. Якорь: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:25-61`, `openspec/changes/add-postgis-scalar-functions/design.md:43-45`. Проверка: `cargo check --all-features`.
- [x] 2.2 **Тест** — `tests/scalar_accessors_test.rs` (`#![cfg(feature = "postgres")]`, фикстура-таблица по образцу `tests/geom_accessors_functions_test.rs`: точка 2D/3D/M, линия, полигон, NULL-колонка): все 19 функций на NOT NULL-модуле со значениями из сценариев; `functions_nullable::st_ndims` на NULL → `None`. Якорь: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:54-61`, `openspec/changes/add-postgis-scalar-functions/design.md:46-48`. Проверка: `docker compose up -d && cargo test --all-features --test scalar_accessors_test` → FAIL (`__stub_... does not exist`).
- [x] 2.3 **Реализация** — заменить `__stub_*` на реальные SQL-имена таблицы. Проверка: `cargo test --all-features --test scalar_accessors_test` → PASS.

## 3. Measurement

- [x] 3.1 **Подготовка** — макро `measures_fns!`: 24 декларации таблицы (арности `st_angle`/`_3pts`/`_4pts`, `_densify` у Frechet/Hausdorff, `G: GeoType` где указано), `sql_name` — заглушки. Якорь: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:62-106`, `openspec/changes/add-postgis-scalar-functions/design.md:43-45`. Проверка: `cargo check --all-features`.
- [x] 3.2 **Тест** — `tests/scalar_measures_test.rs`: сценарии spec (площадь/периметр квадрата, 2D vs 3D длина, `st_distance_sphere` ≈111195 м ±1 %, `st_length_spheroid`/`st_distance_spheroid` с WKT `SPHEROID["WGS 84",6378137,298.257223563]`, azimuth, hausdorff/frechet на фиксированных линиях, `st_minimum_clearance`); nullable-проверка `st_area` → `None`. Якорь: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:95-106`, `openspec/changes/add-postgis-scalar-functions/design.md:52-59`. Проверка: `cargo test --all-features --test scalar_measures_test` → FAIL.
- [x] 3.3 **Реализация** — реальные SQL-имена; если spheroid-параметр как bind `Text` не резолвится на 3.3 — применить fallback из Risks (SQL-литерал) и зафиксировать это в описании MR. Якорь: `openspec/changes/add-postgis-scalar-functions/design.md:52-59`. Проверка: `cargo test --all-features --test scalar_measures_test` → PASS.

## 4. Validation

- [ ] 4.1 **Подготовка** — макро `validation_fns!`: `st_is_valid`, `st_is_valid_flags`, `st_is_valid_reason`, `sql_name` — заглушки. Якорь: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:107-127`. Проверка: `cargo check --all-features`.
- [ ] 4.2 **Тест** — `tests/scalar_validation_test.rs`: бабочка `POLYGON((0 0, 2 2, 0 2, 2 0, 0 0))` → `st_is_valid` false, `st_is_valid_reason` содержит `Self-intersection`; корректный полигон → true; nullable-проверка. Якорь: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:120-127`. Проверка: `cargo test --all-features --test scalar_validation_test` → FAIL.
- [ ] 4.3 **Реализация** — реальные SQL-имена. Проверка: `cargo test --all-features --test scalar_validation_test` → PASS.

## 5. Output

- [ ] 5.1 **Подготовка** — макро `output_fns!`: 27 деклараций таблицы (базовые `G: GeoType` где указано; `_maxdd`/`_options`/`_endian`/`_encoding`/`_rel`/`_precision`/`_format`/`_maxchars`), `sql_name` — заглушки. Якорь: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:128-163`, `openspec/changes/add-postgis-scalar-functions/design.md:40-45`. Проверка: `cargo check --all-features`.
- [ ] 5.2 **Тест** — `tests/scalar_output_test.rs`: сценарии spec (`st_as_text_maxdd` = `POINT(1.12 2.99)`; `st_as_geojson` парсится serde_json и содержит `"type":"Point"`; `st_as_binary`/`st_as_ewkb` → `Vec<u8>` и декод библиотеки возвращает эквивалентную геометрию; `st_as_gml`/`st_as_kml` содержат корневой тег; `st_geohash` префикс; `st_as_latlon_text` формат `D M S`; суффиксные арности не конфликтуют); nullable-проверка `st_as_text` → `None`. Якорь: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:165-176`. Проверка: `cargo test --all-features --test scalar_output_test` → FAIL.
- [ ] 5.3 **Реализация** — реальные SQL-имена. Проверка: `cargo test --all-features --test scalar_output_test` → PASS.

## 6. Контракт и документация

- [ ] 6.1 **Контракт** — манифест публичных имён: скриптом сверить, что каждое Rust-имя из таблиц spec присутствует ровно по одному разу в таблицах `src/function_macros.rs` и суммарно деклараций 22+73; ни одно имя не пересекается со старыми 22. Якорь: `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:177-183`. Проверка: скрипт сверки (положить рядом с change, `scripts/check_api_manifest.sh`) завершается с кодом 0 и пустым выводом различий.
- [ ] 6.2 **Документация** — README: раздел «Supported functions» по группам (ссылки на руководство PostGIS 3.4), примечание `st_frechet_distance* — PostGIS ≥ 3.2`, общая минимальная версия PostGIS ≥ 3.0; doc-комментарии групповых макров. Якорь: `openspec/changes/add-postgis-scalar-functions/design.md:49-51`, `openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md:184-189`. Проверка: `cargo doc --all-features --no-deps` без предупреждений broken-link.

## 7. Проверка change

- [ ] 7.1 **Проверка** — полный прогон статики: `cargo fmt --check && cargo clippy --all-features -- -D warnings && cargo test --all-features --no-run` и `mise x node@22.21.1 -- openspec validate add-postgis-scalar-functions --strict` (из корня worktree). Проверка: exit 0 всех команд; интеграционные тесты с БД прогоняет ведущий.
