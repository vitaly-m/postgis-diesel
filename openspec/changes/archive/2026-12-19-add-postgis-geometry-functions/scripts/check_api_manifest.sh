#!/usr/bin/env bash
# Contract check for add-postgis-geometry-functions (task 9.1, spec
# "Requirement: API manifest"). Run from the repository root (the script
# also locates the repo root itself):
#
#   openspec/changes/add-postgis-geometry-functions/scripts/check_api_manifest.sh
#
# Verifies:
#   1. every Rust name from the normative spec tables is present exactly once
#      in src/function_macros.rs; the two `G: GeoType` generics
#      (st_set_srid, st_intersection) do not fit the macro shape and are
#      hand-written in src/functions.rs / src/functions_nullable.rs — they
#      are checked there instead;
#   2. declaration counts: 24 legacy + 72 wave-1 + 204 wave-2 = 300
#      (wave-2 = 202 macro declarations + 2 hand-written generics);
#   3. no new (wave-2) name intersects an existing public name
#      (legacy + wave-1 declarations).
#
# Exits 0 and prints the per-group declaration counts when all checks pass.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
cd "$ROOT"

SPEC="openspec/changes/add-postgis-geometry-functions/specs/postgis-sql-functions/spec.md"
MACROS="src/function_macros.rs"
HANDWRITTEN_SRC=(src/functions.rs src/functions_nullable.rs)

LEGACY_GROUP=legacy_fns
WAVE1_GROUPS=(accessors_fns measures_fns validation_fns output_fns)
WAVE2_GROUPS=(constructors_parse_fns constructors_direct_fns linear_ref_fns
              transform_fns processing_fns predicates_fns measures2_fns)
# hand-written generics and the wave-2 group each belongs to (design D1)
GENERIC_GROUP_st_set_srid=transform_fns
GENERIC_GROUP_st_intersection=processing_fns

LEGACY_EXPECTED=24
WAVE1_EXPECTED=72
WAVE2_EXPECTED=204
TOTAL_EXPECTED=300
SPEC_UNIQUE_EXPECTED=204

fail() { echo "FAIL: $*" >&2; exit 1; }

# --- extract declarations from function_macros.rs --------------------------
# Emits "<group> <name>" per declared fn. The fn name must be followed by
# `(` or `<` so doc comments mentioning names are not counted.
macro_fns=$(awk '
  {
    if (match($0, /macro_rules![ \t]+[A-Za-z0-9_]+/)) {
      g = substr($0, RSTART, RLENGTH)
      sub(/macro_rules![ \t]+/, "", g)
      next
    }
    if (match($0, /fn st_[A-Za-z0-9_]+/)) {
      n = substr($0, RSTART + 3, RLENGTH - 3)
      c = substr($0, RSTART + RLENGTH, 1)
      if (c == "(" || c == "<") print g, n
    }
  }
' "$MACROS")

# sanity: extraction must see every declaration line in the file
decl_lines=$(grep -cE '^[[:space:]]+fn st_[A-Za-z0-9_]+[<(]' "$MACROS")
extracted=$(echo "$macro_fns" | wc -l)
[ "$extracted" -eq "$decl_lines" ] \
  || fail "extraction saw $extracted declarations but $MACROS has $decl_lines fn st_* declaration lines"

count_group() { echo "$macro_fns" | awk -v g="$1" '$1 == g' | wc -l; }
names_of_group() { echo "$macro_fns" | awk -v g="$1" '$1 == g {print $2}' | sort; }

# --- normative spec tables --------------------------------------------------
# Table rows: | SQL name | rust name | params | result |
spec_rows=$(grep -E '^\| ST_' "$SPEC" | awk -F'|' '{gsub(/ /, "", $3); print $3}')
spec_names=$(echo "$spec_rows" | sort -u)
spec_unique_count=$(echo "$spec_names" | wc -l)
[ "$spec_unique_count" -eq "$SPEC_UNIQUE_EXPECTED" ] \
  || fail "spec tables have $spec_unique_count unique Rust names, expected $SPEC_UNIQUE_EXPECTED"

GENERICS=(st_set_srid st_intersection)
is_generic() { local n; for n in "${GENERICS[@]}"; do [ "$n" = "$1" ] && return 0; done; return 1; }

# wave-2 macro names = spec names minus the two hand-written generics
wave2_macro_expected=$(echo "$spec_names" | grep -vxF -e st_set_srid -e st_intersection | sort)

# --- check 1: every spec name present exactly once --------------------------
all_macro_names=$(echo "$macro_fns" | awk '{print $2}' | sort)
for name in $spec_names; do
  if is_generic "$name"; then
    continue  # checked below in the hand-written sources
  fi
  c=$(echo "$all_macro_names" | grep -cxF "$name" || true)
  [ "$c" -eq 1 ] || fail "spec name $name occurs $c times in $MACROS, expected exactly 1"
done

# and the other direction: no wave-2 macro declaration outside the spec tables
wave2_macro_actual=$(for g in "${WAVE2_GROUPS[@]}"; do names_of_group "$g"; done | sort)
diff <(echo "$wave2_macro_expected") <(echo "$wave2_macro_actual") >/dev/null \
  || fail "wave-2 macro declarations differ from the normative spec tables"

# --- check: hand-written generics -------------------------------------------
for src in "${HANDWRITTEN_SRC[@]}"; do
  for g in "${GENERICS[@]}"; do
    c=$(grep -cE "^[[:space:]]+fn ${g}[<(]" "$src" || true)
    [ "$c" -eq 1 ] || fail "hand-written generic $g occurs $c times in $src, expected exactly 1"
  done
  for g in "${GENERICS[@]}"; do
    c=$(echo "$all_macro_names" | grep -cxF "$g" || true)
    [ "$c" -eq 0 ] || fail "generic $g must not be macro-declared in $MACROS (hand-written per design D1)"
  done
done

# --- check 3: no new name intersects an existing public name ---------------
existing_names=$(for g in "$LEGACY_GROUP" "${WAVE1_GROUPS[@]}"; do names_of_group "$g"; done | sort)
new_names=$( { echo "$wave2_macro_actual"; printf '%s\n' "${GENERICS[@]}"; } | sort )
overlap=$(comm -12 <(echo "$existing_names") <(echo "$new_names") || true)
[ -z "$overlap" ] || fail "new names intersect existing public names: $(echo "$overlap" | tr '\n' ' ')"

# --- check 2: declaration counts --------------------------------------------
legacy_count=$(count_group "$LEGACY_GROUP")
[ "$legacy_count" -eq "$LEGACY_EXPECTED" ] \
  || fail "legacy declarations: $legacy_count, expected $LEGACY_EXPECTED"

wave1_count=0
for g in "${WAVE1_GROUPS[@]}"; do
  c=$(count_group "$g"); wave1_count=$((wave1_count + c))
done
[ "$wave1_count" -eq "$WAVE1_EXPECTED" ] \
  || fail "wave-1 declarations: $wave1_count, expected $WAVE1_EXPECTED"

wave2_macro_count=$(echo "$wave2_macro_actual" | wc -l)
wave2_count=$((wave2_macro_count + ${#GENERICS[@]}))
[ "$wave2_count" -eq "$WAVE2_EXPECTED" ] \
  || fail "wave-2 declarations: $wave2_count ($wave2_macro_count macro + ${#GENERICS[@]} generics), expected $WAVE2_EXPECTED"

total_count=$(echo "$macro_fns" | wc -l)
total_count=$((total_count + ${#GENERICS[@]}))
[ "$total_count" -eq "$TOTAL_EXPECTED" ] \
  || fail "total declarations: $total_count, expected $TOTAL_EXPECTED"

# --- report ------------------------------------------------------------------
echo "API manifest OK (add-postgis-geometry-functions)"
echo
printf '%-42s %s\n' "group" "declarations"
printf '%-42s %5d\n' "legacy_fns (legacy)" "$legacy_count"
for g in "${WAVE1_GROUPS[@]}"; do
  printf '%-42s %5d\n' "$g (wave-1)" "$(count_group "$g")"
done
printf '%-42s %5d\n' "wave-1 subtotal" "$wave1_count"
for g in "${WAVE2_GROUPS[@]}"; do
  c=$(count_group "$g")
  extras=""
  for name in "${GENERICS[@]}"; do
    var="GENERIC_GROUP_$name"
    [ "${!var}" = "$g" ] && extras=" + 1 hand-written generic ($name)"
  done
  printf '%-42s %5d%s\n' "$g (wave-2)" "$c" "$extras"
done
printf '%-42s %5d\n' "wave-2 subtotal (macro + generics)" "$wave2_count"
echo
echo "legacy $LEGACY_EXPECTED + wave-1 $WAVE1_EXPECTED + wave-2 $WAVE2_EXPECTED = $TOTAL_EXPECTED declarations"