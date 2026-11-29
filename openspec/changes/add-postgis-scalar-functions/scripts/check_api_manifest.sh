#!/usr/bin/env bash
# Манифест публичных имён change add-postgis-scalar-functions (задача 6.1).
#
# Проверяет контракт spec.md «Соглашения имён и арностей» / design D2:
#   * каждое Rust-имя из нормативных таблиц spec (accessors / measures /
#     validation / output) объявлено ровно один раз в таблицах
#     src/function_macros.rs;
#   * каждое имя старого публичного API (master:src/functions.rs) объявлено
#     ровно один раз;
#   * новые имена не пересекаются со старыми;
#   * суммарное число деклараций в src/function_macros.rs равно
#     (старые + новые), посторонних деклараций нет.
#
# Успех = пустой вывод и exit 0; различия печатаются в stdout, exit 1.
#
# О числах из прозы спецификации: spec говорит «22 существующие функции» и
# «73 Rust-декларации», но собственное перечисление сценария содержит 24
# имени (в том числе несуществующее st_relate_pattern — в реальном API это
# st_relate_check), а нормативные таблицы содержат 72 строки (measures — 23
# декларации, не 24). «22» — это число различных SQL-имён legacy API
# (24 Rust-декларации, ST_Relate занимает три арности: st_relate,
# st_relate_check, st_relate_bnr). Эталон контракта — нормативные таблицы
# spec и фактический публичный API master; расхождение прозы отмечено здесь
# намеренно.
set -u

cd "$(git rev-parse --show-toplevel)" || exit 1
SPEC="openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md"
SRC="src/function_macros.rs"

status=0

# Декларации в таблицах макросов-генераторов (fn st_* ( … или fn st_*<G …>( ).
decl=$(grep -oE 'fn (st_[a-z0-9_]+)[(<]' "$SRC" | sed -E 's/^fn (st_[a-z0-9_]+)[(<]$/\1/')

# Новые имена: вторая колонка нормативных таблиц (строки "| ST_… | st_… |").
new=$(grep -E '^\|[[:space:]]*ST_[A-Za-z0-9_]+[[:space:]]*\|[[:space:]]*st_[a-z0-9_]+[[:space:]]*\|' "$SPEC" \
  | awk -F'|' '{gsub(/[[:space:]]/, "", $3); print $3}')

# Старые имена: фактический публичный API до change.
old=$(git show master:src/functions.rs \
  | grep -oE 'fn [a-z0-9_]+[<(]' | sed -E 's/^fn ([a-z0-9_]+)[<(]$/\1/')

if [ -z "$new" ] || [ -z "$old" ] || [ -z "$decl" ]; then
  echo "manifest inputs are empty (spec, master API or $SRC not parsed)"
  exit 1
fi

# Дубликаты внутри самих таблиц spec.
dups=$(printf '%s\n' "$new" | sort | uniq -d)
if [ -n "$dups" ]; then
  printf 'duplicate name in spec tables: %s\n' $dups
  status=1
fi

# Каждое имя (новое и старое) — ровно одна декларация.
for n in $(printf '%s\n%s\n' "$new" "$old" | sort -u); do
  c=$(printf '%s\n' "$decl" | grep -c "^${n}$")
  if [ "$c" -ne 1 ]; then
    printf '%s: declared %s times in %s (expected exactly 1)\n' "$n" "$c" "$SRC"
    status=1
  fi
done

# Новые имена не пересекаются со старыми.
inter=$(comm -12 <(printf '%s\n' "$old" | sort -u) <(printf '%s\n' "$new" | sort -u))
if [ -n "$inter" ]; then
  printf 'new names intersect the old public API: %s\n' $inter
  status=1
fi

# Суммарное число деклараций = старые + новые (посторонних деклараций нет).
total=$(printf '%s\n' "$decl" | wc -l)
n_old=$(printf '%s\n' "$old" | sort -u | wc -l)
n_new=$(printf '%s\n' "$new" | sort -u | wc -l)
if [ "$total" -ne "$((n_old + n_new))" ]; then
  printf 'total declarations: %s, expected %s (old %s + new %s)\n' "$total" "$((n_old + n_new))" "$n_old" "$n_new"
  status=1
fi

exit "$status"
