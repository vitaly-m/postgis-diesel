# EXP2 (Q2): стратегия буфера в SQLite ToSql — fresh Vec vs with_capacity vs borrowed blob

## Provenance

- Репозиторий: `postgis-diesel`, база — ветка `feature/add-transform-bench-harness`, HEAD `d80cb59fe3101041f94048c3505307b52653aa77`; spike-worktree (одноразовый, удалён): `.worktrees/spike-q2-sqlbuf`.
- Общий `CARGO_TARGET_DIR=.worktrees/spike-shared-target`; резолвится **diesel 2.4.0** (`cargo tree`: `diesel = "2.2"` → latest compatible; в реестре также 2.3.14 — форма API та же).
- Тулчейн: rustc/cargo 1.99.1 (58cf8f9c3, 2026-10-13), profile `bench` (optimized + debuginfo), x86-64, 32 ядра AMD Ryzen AI MAX+ 395.
- Дата прогонов: 2026-12-01 (MSK), `date` = 00:42 MSK.
- Критерий: criterion 0.5.1; ячейки `spike_body` — `sample_size=100`, `warm_up=500 мс`, `measurement=2 с`; `insert_spike_*` — дефолт criterion (сопоставимо с bench-report `insert/1000` ≈ 13 405 ns); `calib_write_fresh` — дефолт (реплика харнес-ячейки `write_fresh/linestring_1000`, bench-report 3 231 ns).
- Патч прототипа: `exp2-sqlbuf.patch` (правки `src/to_and_from_sql_geometry.rs` — LineString вынут из макроса и получил собственный sqlite-`ToSql` с четырьмя cfg-вариантами тела; `src/write_to_read_from_sql.rs` — экспорт `ewkb_len`; три новых bench-файла; dev-dep feature `i-implement-a-third-party-backend-and-opt-into-breaking-changes` — нужен для `SqliteBindCollector` в бенчах).
- Точные команды:
  - `cargo bench --features sqlite,__bench_internals --bench spike_sqlbuf` (полный бинарь, прогоны 1–3 → `exp2-transform-run1.txt…run3.txt`);
  - `cargo bench --features sqlite,__bench_internals[,__spike_bN] --bench spike_sqlbuf_insert` (по 3 прогона на вариант → `exp2-insert-runs.txt`);
  - `cargo bench --features sqlite,__bench_internals[,__spike_bN] --bench spike_sqlbuf -- spike_body/real_to_sql` (реальное тело per-build → `exp2-real-cell.txt`);
  - `cargo bench --features sqlite,__bench_internals --bench spike_sqlbuf_alloc` (счётчик аллокаций).

## Варианты

EWKB фикстура: `LineString<Point>` 2D, коорд. `(i, 2i)`, SRID 4326, n = 1 000, `write_to_sql(true, ..)`; фактическая длина **L = 16 013 B = 13 + 16·n** (заголовок `ewkb.rs::write_header`: 1 endian + 4 g_type|SRID + 4 srid; `linestring.rs::write_body`: 4 num_points + 16·n; pin-assert в бенче пройден).

- **B0** — прод: `Vec::new()` → write → `out.set_value(buffer)`.
- **B1** — `Vec::with_capacity(ewkb_len)` → write → `set_value`; cap == len ⇒ `From<Vec<u8>> for SqliteBindValue` (`b.into_boxed_slice()`, diesel 2.4.0, `sqlite/connection/bind_collector.rs:147`) не делает shrink-realloc.
- **B2** — thread-local буфер переиспользования + **заимствованный** blob в `set_value` (`&'static [u8]` → `BorrowedBinary`), 0 аллокаций в steady-state. Требует unsafe (см. вердикт ниже) — spike, осознанно.
- **B3** — sanity: тот же переиспользуемый буфер + копирование в свежий `Vec` (доказывает, что рычаг — резервирование ёмкости, а не переиспользование).

Transform-уровень меряется репликами ТЕЛ в одном процессе (включая шаг `into_boxed_slice`, как делает diesel) плюс ячейка `real_to_sql` — настоящее `ToSql::to_sql` активного билда через публичный `BindCollector::push_bound_value` (+1 константная аллокация binds-Vec на оп). Insert-уровень — реальная вставка через diesel `:memory:` (паттерн `benches/sqlite_roundtrip.rs`, insert+DELETE на итерацию) в четырёх фиче-билдах.

## Результаты

Первичные медианы transform — прогоны 1–2 (нижняя мода); прогон 3 частично переключился в верхнюю моду (см. Калибровка).

| Вариант | transform ns/op (нижняя мода, 3 прогона) | allocs/op | real_to_sql ns/op (per-build)* | insert µs/op (3 прогона) | gain transform vs B0 |
|:---|---:|---:|---:|---:|---:|
| B0 current | **1 025** (1023–1053) | **13** | 1.35 | **5.36** (5.22; 11.68) | 1.00× |
| B1 with_capacity | **837** (820–866) | **1** | 1.65 | **5.34** (3.82; 5.48) | **1.22×** (−18 %) |
| B2 reuse+borrowed | **837** (800–838) | **0** | 1.43 | **4.84** (4.35; 7.46) | 1.22× |
| B3 reuse+copy | 904 (895–904) | 1 | 1.66 | 4.78; 11.86; 11.51 | 1.13× |

\* одиночные прогоны `real_to_sql` в четырёх отдельных процессах: разброс между процессами (±0.3 мкс, modes) сопоставим с межавторантными различиями — эти четыре числа НЕ кросс-сопоставимы между собой (см. оговорку); в рамках одного процесса (`spike_body` прогоны 1–2) порядок стабилен: b1 ≈ b2 < b0 < b3.

Аллокации (точный счётчик, `spike_sqlbuf_alloc`, L=16013): B0 = **13** (двоичный рост 8→16384 = 12 + 1 shrink-realloc в `into_boxed_slice`), B1 = **1**, B2 = **0**, B3 = **1**, real B0 = 14 (= 13 + binds-Vec бенч-обвязки). Число 13 согласуется с dhat (12 alloc + shrink) и с формулой бюджета `ceil(log2 L)+1` (15 — консервативная верхняя граница, рост начинается с 8).

### Что видно и чего не видно

- **Transform-уровень**: B1 забирает весь выигрыш B2 (837 vs 837/800–838 мс-мод) при 1 аллокации вместо 0; второй аллокации/копирования, которые платит B3, не хватает даже чтобы догнать B0-реплику в нижней моде (904 vs 1025 — B3 быстрее B0: нет секвенции роста, но есть memcpy 16 KB).
- **Insert-уровень**: медианы B0/B1/B2 статистически неразличимы (5.2–5.4 / 4.8–5.5 мкс); разброс прогонов (±100 %, см. Калибровку) больше самого эффекта: transform-часть ≤ 25 % стоимости вставки, а mode-шум съедает её целиком. **Утверждать insert-level gain по этим данным нельзя.** Трансформационный выигрыш реален и воспроизводим; его отражение в e2e-вставке в этой сессии утонуло в шуме (фоновая загрузка 4–6 при прогонах вставок; baseline bench-report 13.4 мкс тоже выше всех наших значений — машина была менее загружена при снятии baseline).

## Вердикт по borrowed output (B2)

**Выразимо, но небезопасно для переиспользования — не принимать.**

Дизель (версия в сборке — 2.4.0, `~/.cargo/registry/src/index.crates.io-*/diesel-2.4.0/src/sqlite/connection/bind_collector.rs`) поддерживает заимствованный blob:

```rust
impl<'a> From<&'a [u8]> for SqliteBindValue<'a> {
    fn from(b: &'a [u8]) -> Self {
        Self { inner: SqliteBindValueRef::BorrowedBinary(b) }
    }
}
// и type Buffer = SqliteBindValue<'a>;  (то же в 2.3.14: InternalSqliteBindValue::BorrowedBinary)
```

т.е. `out.set_value(&buf[..])` компилируется и кладёт в collector `BorrowedBinary` без аллокации. Однако collector хранит `Vec<(SqliteBindValueRef<'a>, SqliteType)>` с жизненным временем `'a`, привязанным к собирающему запросу, а не к буферу: для батч-инсерта (`values(vec![a, b, c])`) несколько геометрий соберут по ссылке **один и тот же** thread-local буфер до execute — вторая запись перетирает первый бинд. Компилятор это запрещает тем, что не даёт безопасно пережить `Ref`-guard'у `RefCell`; spike обошёл это `transmute<&[u8], &'static [u8]>` (в патче помечен UNSOUND). В одиночном односторочном инсерте (наш бенч) байты совпали (гейты до и после цикла), но как продакшн-паттерн B2 неприемлем: safe-Rust реализации нет, а выигрыш над B1 ≈ 0 (одна malloc-аллокация ~ 0.02–0.1 мкс при 1 оп).

## Практичность `ewkb_len` как точной формулы

- Формула точна и проверена pin-assert'ом: для 2D-точек с SRID `13 + 16·n` (1 + 4 + 4 заголовок, 4 счётчик точек, 16n координаты); макет линеен по заголовочным счётчикам, точные формулы существуют для всех композитных типов.
- Для generic `P: PointT` размер точки = 16/24/24/32 (2D/Z/M/ZM) — статически известен для конкретных `Point*`; для `AnyPoint` — runtime-сумма по точкам (тоже точна).
- **Число мест, где нужен метод `ewkb_len`**: имплементоров `WriteToSql` в крейте — **8 impl-блоков**: 7 композитных generic (`linestring.rs`, `multipoint.rs`, `multiline.rs`, `polygon.rs`, `multipolygon.rs`, `geometrycollection.rs`, `geometrycontainer.rs`) + макрос `impl_point_read_write!(Point, PointZ, PointM, PointZM, AnyPoint)` (`points.rs:449`, 5 типов) — итого 13 семейств типов. География (`to_and_from_sql_geography.rs`) делегирует в Geometry-`ToSql` — отдельных формул не требует. Real-изменение: метод `fn ewkb_len(&self, include_srid: bool) -> usize` на `WriteToSql` с default-шапкой и 8 реализациями (или общий default через header + `ewkb_body_len`).

## Корректность (byte-identical)

Гейт выполнялся в КАЖДОМ прогоне каждого бинаря и пройден везде: тела B1, B2, B3 (реплики) и реальный blob, сохранённый в SQLite вариантами B1/B2/B3, **побитово равны** байтам B0 (`write_to_sql(true, ..)`, 16 013 B); `spike_ewkb_len_linestring` == фактическая длина записи; assert на layout `13 + 16n`. Проверялось дважды на вставках: setup (сразу после insert) и post-run (после timed-цикла — ловушка на «протухший» переиспользованный буфер B2; не сработала).

## Калибровка: bimodality (важно)

- Rеплика харнес-ячейки `calib_write_fresh/linestring_1000` (дефолт criterion): прогны 1–2 — **1.077/1.078 мкс**; прогон 3 — **3.397 мс-мод → 3.40 мкс**, что совпадает с bench-report baseline 3 231 ns. То есть write-путь, как и read-путь (EXP1b), **бимоден**: нижняя мода ≈ 1.08 мкс, верхняя ≈ 3.4 мкс.
- В прогоне 3 переключение моды произошло на середине бинаря: b0/b1/b2 остались в нижней (1.02/0.87/0.84), b3/real/calib — верхняя (2.72/3.60/3.40). То есть мода — свойство позиции/состояния длинного процесса (malloc-арены/размещение), а не варианта: B0 и B3 имеют разную аллокационную форму, но обе «видали» и 11.5, и 5 мкс на insert-уровне.
- Отброшено/учтено: полный прогон 1 transform использован в медиане (он же самый «чистый» по CI); ни один прогон не отброшен целиком — вместо этого первичные числа взяты из прогонов 1–2 (обеим нижняя мода, CI ±0.1–0.5 %), прогон 3 приведён как верхняя мода. На insert-уровне отброшено ничего; честный вывод — «различие B0/B1/B2 в пределах шума», а не «выигрыша нет на insert».
- Из-за этого же эффекта числа `real_to_sql` из четырёх отдельных процессов (1.35/1.65/1.43/1.66) не ранжируют варианты: каждый процесс — своя мода; порядок вариантов берём из попарно-однопроцессных реплик.

## Рекомендация (секция B реального изменения)

**Принять B1** — `Vec::with_capacity(ewkb_len)` + один write + `set_value`:

- аллокации на значение SQLite-ToSql: **13 → 1** (−92 %), байтовый churn 2L → L;
- transform-level: **1.22×** (1 025 → 837 ns, нижняя мода, n=1000; выигрыш линеен по n и выше в верхней моде, где секвенция роста платит page-faults);
- byte-identical по построению, без unsafe, совместим с любым diesel ≥ 2.2 (`From<Vec<u8>>` есть везде; `into_boxed_slice` при cap==len — no-op), работает во всех flow, включая батч-инсерты.

B2 не принимать: требует unsafe-обхода жизненного времени collector, ломает семантику батч-коллекта (алиасинг буфера), выигрыш над B1 ≈ 0. B3 не принимать (копирование дороже резервирования). Реализация для реального изменения: точный `ewkb_len` как метод `WriteToSql` (8 impl-блоков, см. выше) или `Vec::with_capacity(эвристика по points.len())` с поправкой Z/M — но точная формула предпочтительна (шанс misreserve = 0, аллокаций ровно 1).

**Бюджет аллокаций после фикса** (таблица `tests/alloc_budget_test.rs` / спеки): добавить нормативную строку «SQLite `ToSql` Geometry, LineString<P> (n) = **1**» (и общую форму «1 аллокация размера ewkb_len на значение» для всех типов); строка «write_into_fresh_vec = ceil(log2 L)+1» остаётся только для прямого `write_to_sql` в свежий Vec (публичный путь), ToSql-путь продакшена её больше не платит. Insert-level бюджет не меняется (внутренние аллокации diesel/sqlite вне области).

## Оговорки честности

- Ветвистость «real vs реплика»: ячейки b0..b3 в одном процессе — реплики тел в бенч-крайте (LTO выключен, как в EXP1b: монoморфизация та же, `write_to_sql` — default-метод тре́йта); fidelity-якорь `real_to_sql` в том же процессе: 1.13 мкс = b0-реплика 1.05 + обвязка collector — согласуется.
- Insert-уровень в этой сессии — «серая зона»: фоновая загрузка 4–6, медианы вариантов неразличимы; для секции B это не блокирующее (решение стоит на transform-числах и точном подсчёте аллокаций), но финальный патч стоит прогнать на свободной машине и приложить к insert-медиа-таблице.
- B2 измерялся с сознательным unsafe в spike-коде; в реальное изменение не предлагается.
