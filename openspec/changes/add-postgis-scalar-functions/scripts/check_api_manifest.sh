#!/usr/bin/env bash
# Public-name manifest for change add-postgis-scalar-functions (task 6.1).
#
# Checks the spec.md "Naming and arity conventions" requirement / design D2:
#   * every Rust name from the normative spec tables (accessors / measures /
#     validation / output) is declared exactly once in the generator tables
#     of src/function_macros.rs;
#   * every old public API name (master:src/functions.rs) is declared exactly
#     once;
#   * new names do not intersect the old ones;
#   * the total declaration count in src/function_macros.rs equals
#     (old + new) — no foreign declarations.
#
# Success = empty output and exit 0; differences are printed to stdout, exit 1.
#
# On the numbers in the spec prose: the spec says "22 distinct SQL names /
# 24 Rust declarations" for the legacy API and "72 Rust declarations" for the
# new scope. The check is line-based and does not depend on those numbers: the
# legacy scenario listing contains 24 Rust names (three of them are arities of
# a single SQL name ST_Relate: st_relate, st_relate_check, st_relate_bnr;
# st_relate_match is a separate SQL name ST_RelateMatch), the normative tables
# contain 72 rows (measures — 23). The contract reference is the normative
# spec tables and the actual public API of master.
set -u

cd "$(git rev-parse --show-toplevel)" || exit 1
SPEC="openspec/changes/add-postgis-scalar-functions/specs/postgis-sql-functions/spec.md"
SRC="src/function_macros.rs"

status=0

# Declarations in the generator macros (fn st_* ( ... or fn st_*<G ...>( ).
decl=$(grep -oE 'fn (st_[a-z0-9_]+)[(<]' "$SRC" | sed -E 's/^fn (st_[a-z0-9_]+)[(<]$/\1/')

# New names: second column of the normative tables (rows "| ST_... | st_... |").
new=$(grep -E '^\|[[:space:]]*ST_[A-Za-z0-9_]+[[:space:]]*\|[[:space:]]*st_[a-z0-9_]+[[:space:]]*\|' "$SPEC" \
  | awk -F'|' '{gsub(/[[:space:]]/, "", $3); print $3}')

# Old names: the actual public API before the change.
old=$(git show master:src/functions.rs \
  | grep -oE 'fn [a-z0-9_]+[<(]' | sed -E 's/^fn ([a-z0-9_]+)[<(]$/\1/')

if [ -z "$new" ] || [ -z "$old" ] || [ -z "$decl" ]; then
  echo "manifest inputs are empty (spec, master API or $SRC not parsed)"
  exit 1
fi

# Duplicates inside the spec tables themselves.
dups=$(printf '%s\n' "$new" | sort | uniq -d)
if [ -n "$dups" ]; then
  printf 'duplicate name in spec tables: %s\n' $dups
  status=1
fi

# Every name (new and old) — exactly one declaration.
for n in $(printf '%s\n%s\n' "$new" "$old" | sort -u); do
  c=$(printf '%s\n' "$decl" | grep -c "^${n}$")
  if [ "$c" -ne 1 ]; then
    printf '%s: declared %s times in %s (expected exactly 1)\n' "$n" "$c" "$SRC"
    status=1
  fi
done

# New names do not intersect the old ones.
inter=$(comm -12 <(printf '%s\n' "$old" | sort -u) <(printf '%s\n' "$new" | sort -u))
if [ -n "$inter" ]; then
  printf 'new names intersect the old public API: %s\n' $inter
  status=1
fi

# Total declaration count = old + new (no foreign declarations).
total=$(printf '%s\n' "$decl" | wc -l)
n_old=$(printf '%s\n' "$old" | sort -u | wc -l)
n_new=$(printf '%s\n' "$new" | sort -u | wc -l)
if [ "$total" -ne "$((n_old + n_new))" ]; then
  printf 'total declarations: %s, expected %s (old %s + new %s)\n' "$total" "$((n_old + n_new))" "$n_old" "$n_new"
  status=1
fi

exit "$status"
