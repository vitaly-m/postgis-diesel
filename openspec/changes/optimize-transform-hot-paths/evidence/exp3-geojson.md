# EXP3 — GeoJSON serialize/deserialize: устранение промежуточных буферов (Q3)

Спайк-ветка: detached `d80cb59fe3101041f94048c3505307b52653aa77` (`feature/add-transform-bench-harness`),
worktree `.worktrees/spike-q3-geojson` (после отчёта удалён). Toolchain: rustc/cargo 1.99.1
(5f94df478 / 2026-10-13), Linux, AMD Ryzen AI MAX+ 395 (32 cores). Дата: 2026-12-01 (MSK).
serde_json 1.0.154 (форматтер float — **zmij 1.0.23**, не ryu); ryu 1.0.23 — транзитивный, добавлен
в dev-deps для варианта C2; zmij 1.0.23 добавлен в dev-deps для C3 (уже в дереве serde_json).

Прототипы живут только в bench-файле (`benches/spike_geojson.rs`, free-function реплики);
src не патчен. Патч: `exp3-geojson.patch` (Cargo.toml + новый bench, 620 строк).

## Методика

- Клетки criterion (`--bench` обязателен: без флага бинарь попадает в Mode::Test — замеров нет,
  только gates; найдено эмпирически):
  `ser/c0_prod, ser/c1_streaming, ser/c2_reuse, ser/c2_fresh, ser/c3_reuse, ser/c3_fresh,
  de/d0_prod, de/d1_streaming`, n=1000, fixture `common::line_string(1000)` (coords (i, 2i), SRID 4326).
- **Дисциплина «один бинарь — одна клетка»** (`PREP=0`, фильтр по одной клетке, свежий процесс): 6 rep.
  Сырые замеры (`raw_timings`, std::time) + счётчик аллокаций (CountingAlloc) в тех же бинарях.
- Логи: `exp3-geojson-run1.log` (test-mode: gates+allocs), `run2.log` (slow-mode полный),
  `run3.log` (fast-mode полный + micro), `exp3-geojson-iso.txt` (изолированные клетки).

### Калибровка / бимодальность (важно)

Подтверждена глобальная **двухмодность процесса** на alloc-тяжёлых клетках: rep1,4,5,6 — «slow»
(C0 ≈ 153–155 µs), rep3 — «fast» (C0 ≈ 51 µs); rep2 с дрейфом моды внутри процесса — **отброшен**.
Абсолютные значения между прогонами несопоставимы (амплитуда до 3×, шире, чем в EXP1b);
**относительные ускорения внутри одного процесса стабильны в обеих модах** — на них и вывод.
Все сравнения ниже — в пределах одного процесса.

## Результаты (LineString<Point> 2D WGS84, n=1000, criterion medians)

| Вариант | ns/op (slow-мода, медiana rep1,4,5,6) | ns/op (fast-мода, rep3) | allocs/op | gain vs C0/D0 |
|---|---|---|---|---|
| C0  prod `serde_json::to_vec` (промежуток Vec<Vec<f64>>) | 154 320 | 51 210 | 1009 | — |
| C1  streaming Serialize (`serialize_seq` + `(x,y)`-итератор) | 74 180 | 25 130 | 8 | **2.08× / 2.04×** |
| C2  hand-rolled writer + **ryu**, reuse | 196 300 | 65 900 | 0 | 0.79× / 0.78× (медленнее!) |
| C2  hand-rolled writer + **ryu**, fresh | 199 000 | 65 900 | 1 | 0.78× (медленнее!) |
| C3  hand-rolled writer + **zmij**, reuse | 79 510 | 26 530 | 0 | 1.94× / 1.93× |
| C3  hand-rolled writer + **zmij**, fresh | 79 310 | 26 570 | 1 | 1.95× / 1.93× |
| D0  prod `from_slice` (Vec<Vec<f64>> → from_geo_coordinates) | 132 330 | 45 220 | 1022 | — |
| D1  streaming manual visitor (Point прямо в Vec) | 82 400 | 27 480 | 8 | **1.61× / 1.65×** |

Micro-loop форматтеров (raw, 2000 форматов): **ryu pretty f64 ≈ 41 ns/число, zmij ≈ 13.4 ns/число**
(3× разница — причина того, что C2 медленнее C0); push-only петля того же объёма байт — 0.46 µs
(сам писатель почти ничего не стоит, всё в форматтере). В пределах одного процесса C1 чуть быстрее
C3 (~5–7 %), при этом C3 даёт 0 аллокаций.

## Корректность (гейты выполняются в каждом прогоне перед замерами)

- **Byte-equality:** C1, C2_reuse, C2_fresh, C3_reuse, C3_fresh — **побайтово идентичны C0**
  при n=10 и n=1000 (строгое `!=` по `Vec<u8>`, при рассогласовании печатается позиция и окно ±12
  байт — ни разу не сработало). GATE OK во всех прогонах.
- **D1 == D0:** результат идентичен pointwise (`assert_eq!` на LineString, n=10/1000), srid=4326.
- **Error parity (строковый элемент `"x"` вместо числа):** сообщения **полностью совпадают**:
  `invalid type: string "x", expected f64 at line 1 column 40` (D0 и D1).
- **Короткая координата `[[1.0]]`:** обе — ошибка, сообщения различаются (зафиксировано, как
  разрешено постановкой):
  - D0: `invalid coordinates: can't construct point: invalid size 1 for Point (line 1 col 43)`
  - D1: `invalid length 1, expected a coordinate of size 2 (line 1 col 41)`

## Что в src придётся переписать

`src/geojson.rs`: **10** `impl Serialize` — Point, PointZ, MultiPoint, LineString, MultiLineString,
Polygon, MultiPolygon, GeometryContainer, GeometryCollection, Feature.
Напрямую дёргают `to_geo_coordinates()` (источник промежуточных Vec) **7**: Point, PointZ (по
Vec<f64>), MultiPoint, LineString, MultiLineString, Polygon (Vec<Vec<f64>>), MultiPolygon (Vec⁴).
GeometryContainer (делегат), GeometryCollection (`"geometries"`, делегат per-geometry) и Feature
(геометрия + properties-делегат) выигрывают бесплатно после переписи базовых.
Deserialize-сторона: один общий `GeometryVisitor<T, V>` (`next_value::<Vec<V>>` → `from_geo_coordinates`)
+ `GeometryCollectionVisitor` — стриминг требует visitor'ов на каждый уровень вложенности координат
(для LineString — ровно как в D1).

## DB-обвязка

ToSql/FromSql для GeoJSON-типов в crate **отсутствуют** (проверено: ни одного impl json-пути в
`write_to_read_from_sql.rs` / `to_and_from_sql_*.rs`); `serde_geojson` — чистый serde-слой
(фича `serde_geojson = ["serde"]`). Замер на serde-уровне = ровно продакшн-путь; на DB-уровне
сверху ничего не добавляется, отдельного примечания не требует (кроме сохраняемой семантики
`check_srid_wgs84!` при сериализации).

## Рекомендация (секция C реального изменения)

1. **Serialize: C1 (streaming Serialize через `serialize_seq` с ленивым `(x,y)`-итератором)** —
   ожидаемо ~2× CPU и 1009→8 allocs, при этом формат float остаётся у serde_json (нулевой риск
   дрейфа байт), SRID-гейт `check_srid_wgs84!` сохраняется как есть. Начинать с LineString/MultiPoint,
   далее Polygon/MultiPolygon рекурсивно.
2. **Deserialize: D1 (manual visitor, Point прямо в Vec<Point>)** — ~1.6× и 1022→8 allocs.
   Ёмкость: serde `visit_seq` не даёт длину заранее — амортизированного роста (8 аллокаций на
   1000 точек) достаточно; опционально `Vec::with_capacity(access.size_hint().unwrap_or(16))`.
3. **C3 (ручной writer) — только если понадобится 0 аллокаций** и абсолютный минимум: тогда
   форматтер — строго **zmij** (тот же, что у serde_json 1.0.154 → побайтовое совпадение
   структурно), с обязательной веткой non-finite → `null` (семантика serde_json).
   **Ryu брать нельзя**: он не только в 3× медленнее на f64 pretty (замерено), но и не является
   форматтером serde_json — совпадение байт здесь эмпирическое, т.е. реальный риск дрейфа.
   Разница reuse/fresh у C3 в пределах шума → переиспользование буфера не обязательно.
4. Суммарно для round-trip LineString(1000): ~2× на сериализации + ~1.6× на десериализации
   (slow-мода 286 µs → ~157 µs). Гипотеза масштабирования с n не проверялась отдельно, но
   устраняемая стоимость — ровно по аллокации на точку, так что ожидаемо сохранение ~2× и на больших n
   (в EXP1b read-path масштабирование было линейным — правдоподобно аналогично; UNVERIFIED).

Риски: (а) дрейф формата f64 — закрыт выбором C1 / zmij для C3; (б) семантика `check_srid_wgs84!`
(Err на non-WGS84) должна остаться во всех переписанных impl; (в) различие сообщений об ошибках
короткой координаты (см. выше) — принять или воспроизвести текст D0; (г) GeometryCollection/Feature
— другой ключ (`geometries`) и делегаты, их не «чинить» одним махом.

## Provenance / команды

```
git -C /home/vitaly/Projects/postgis-diesel worktree add .worktrees/spike-q3-geojson --detach feature/add-transform-bench-harness
export CARGO_TARGET_DIR=/home/vitaly/Projects/postgis-diesel/.worktrees/spike-shared-target
cargo bench --features serde_geojson --bench spike_geojson --no-run
# полный прогон (gates + allocs + raw + все клетки):
<bin> --bench                      # run1 — ошибочно без --bench (Mode::Test): gates+allocs валидны
<bin> --bench > run2.log 2>&1     # slow-мода
<bin> --bench > run3.log 2>&1     # fast-мода + micro
# изолированные клетки (x6 rep, rep2 отброшен):
PREP=0 <bin> --bench -- 'ser/c0_prod'   # и т.д. по каждой клетке
git add -N benches/spike_geojson.rs && git diff > ../spikes/exp3-geojson.patch
```
