#!/usr/bin/env bash
# Contract check for cleanup-function-surface (spec
# "Requirement: API manifest"). Run from the repository root (the script
# also locates the repo root itself):
#
#   openspec/changes/cleanup-function-surface/scripts/check_api_manifest.sh
#
# Verifies:
#   1. per-group declaration counts against the design D2 breakdown
#      (twelve groups) in the generator modules (`src/function_macros.rs`
#      and, after the D4 module split, `src/function_macros/*.rs`);
#   2. declaration totals: 282 macro declarations + 3 hand-written generics
#      = 285; the three `G: GeoType` generics (st_set_srid, st_intersection,
#      st_summary) do not fit the macro shape and are hand-written in
#      src/functions.rs / src/functions_nullable.rs — they are checked
#      there instead (each of the three required in both modules);
#   3. the 27 removed legacy Rust declarations (16 SQL names, design D1)
#      are absent;
#   4. the 11 new group-macro Rust names (design D2) are present exactly
#      once;
#   5. no name intersects another (global uniqueness);
#   6. the extraction step sees every declaration line in the generator
#      modules.
#
# Group attribution: before the split the group key is the macro_rules name
# (minus the `_fns` suffix); after the split it is the module file basename
# (minus `_fns`), which stays correct even when a large table is composed
# from sub-tables (design D4/R6 — sub-table macro names differ from the
# group name).
#
# Exits 0 and prints the per-group declaration counts when all checks pass.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
cd "$ROOT"

MACROS_ROOT="src/function_macros.rs"
MACROS_DIR="src/function_macros"
HANDWRITTEN_SRC=(src/functions.rs src/functions_nullable.rs)

# --- generator module files (root file before the split, dir after) --------
MACRO_FILES=("$MACROS_ROOT")
SPLIT=0
if [ -d "$MACROS_DIR" ]; then
  SPLIT=1
  while IFS= read -r f; do MACRO_FILES+=("$f"); done \
    < <(find "$MACROS_DIR" -name '*.rs' -not -name "$(basename "$MACROS_ROOT")" | sort)
fi

# expected per-group declaration counts (design D2); group key = macro name
# or module basename with `_fns` stripped
FN_GROUPS=(legacy accessors measures validation output
           constructors_parse constructors_direct linear_ref
           transform processing predicates measures2)
EXPECTED_legacy=24
EXPECTED_accessors=20
EXPECTED_measures=23
EXPECTED_validation=3
EXPECTED_output=27
EXPECTED_constructors_parse=39
EXPECTED_constructors_direct=28
EXPECTED_linear_ref=14
EXPECTED_transform=32
EXPECTED_processing=65
EXPECTED_predicates=5
EXPECTED_measures2=2
MACRO_TOTAL_EXPECTED=282
HANDWRITTEN_TOTAL_EXPECTED=3
TOTAL_EXPECTED=285

HANDWRITTEN_NAMES=(st_set_srid st_intersection st_summary)

# removed legacy names (design D1) — must be absent
REMOVED_NAMES=(
  st_geom_coll_from_wkb st_geom_coll_from_wkb_srid
  st_m_line_from_wkb st_m_line_from_wkb_srid
  st_m_point_from_wkb st_m_point_from_wkb_srid
  st_m_poly_from_wkb st_m_poly_from_wkb_srid
  st_multi_line_from_wkb
  st_multi_line_string_from_text st_multi_line_string_from_text_srid
  st_multi_point_from_text
  st_multi_point_from_wkb st_multi_point_from_wkb_srid
  st_multi_poly_from_wkb st_multi_poly_from_wkb_srid
  st_multi_polygon_from_text st_multi_polygon_from_text_srid
  st_poly_from_text st_poly_from_text_srid
  st_poly_from_wkb st_poly_from_wkb_srid
  st_polygon_from_wkb st_polygon_from_wkb_srid
  st_symmetric_difference st_area_2d st_clean_geometry
)

# new names (design D2) — macro part; st_summary is hand-written
NEW_MACRO_NAMES=(
  st_expand st_expand_dy st_letters
  st_line_merge st_line_merge_directed
  st_make_point st_make_point_z st_make_point_zm st_make_point_m
  st_mem_size st_offset_curve
)

fail() { echo "FAIL: $*" >&2; exit 1; }

# --- extract declarations from the generator modules ------------------------
# Emits "<group> <name>" per declared fn. The fn name must be followed by
# `(` or `<` so doc comments mentioning names are not counted.
if [ "$SPLIT" -eq 1 ]; then
  # after the split: group key = module file basename (minus `_fns`)
  macro_fns=$(
    for f in "${MACRO_FILES[@]}"; do
      base=$(basename "$f" .rs); base=${base%_fns}
      awk -v g="$base" '
        match($0, /fn st_[A-Za-z0-9_]+[<(]/) {
          n = substr($0, RSTART + 3, RLENGTH - 4)
          print g, n
        }
      ' "$f"
    done
  )
else
  # before the split: group key = macro_rules name (minus `_fns`)
  macro_fns=$(
    for f in "${MACRO_FILES[@]}"; do
      awk '
        {
          if (match($0, /macro_rules![ \t]+[A-Za-z0-9_]+/)) {
            g = substr($0, RSTART, RLENGTH)
            sub(/macro_rules![ \t]+/, "", g)
            sub(/_fns$/, "", g)
            next
          }
          if (match($0, /fn st_[A-Za-z0-9_]+[<(]/)) {
            n = substr($0, RSTART + 3, RLENGTH - 4)
            print g, n
          }
        }
      ' "$f"
    done
  )
fi

# sanity: extraction must see every declaration line in the files
decl_lines=$(grep -hE '^[[:space:]]+fn st_[A-Za-z0-9_]+[<(]' "${MACRO_FILES[@]}" | wc -l)
extracted=$(echo "$macro_fns" | grep -c . || true)
[ "$extracted" -eq "$decl_lines" ] \
  || fail "extraction saw $extracted declarations but the generator modules have $decl_lines fn st_* declaration lines"

count_group() { echo "$macro_fns" | awk -v g="$1" '$1 == g' | wc -l; }
names_all()   { echo "$macro_fns" | awk '{print $2}' | sort; }

# --- per-group counts -------------------------------------------------------
echo "per-group macro declaration counts:"
for g in "${FN_GROUPS[@]}"; do
  got=$(count_group "$g")
  want=$(eval echo "\$EXPECTED_$g")
  printf "  %-22s %3d (expected %3d)\n" "$g" "$got" "$want"
  [ "$got" -eq "$want" ] || fail "group $g has $got declarations, expected $want"
done

macro_total=$(echo "$macro_fns" | grep -c .)
[ "$macro_total" -eq "$MACRO_TOTAL_EXPECTED" ] \
  || fail "macro declaration total is $macro_total, expected $MACRO_TOTAL_EXPECTED"

# --- hand-written generics --------------------------------------------------
for n in "${HANDWRITTEN_NAMES[@]}"; do
  for f in "${HANDWRITTEN_SRC[@]}"; do
    grep -qE "fn $n\b" "$f" || fail "hand-written generic $n not found in $f"
  done
done
hw_total=${#HANDWRITTEN_NAMES[@]}
[ "$hw_total" -eq "$HANDWRITTEN_TOTAL_EXPECTED" ] || fail "hand-written count mismatch"

total=$((macro_total + hw_total))
[ "$total" -eq "$TOTAL_EXPECTED" ] \
  || fail "total declaration count is $total, expected $TOTAL_EXPECTED"

# --- removed names absent ---------------------------------------------------
all_names=$(names_all; for n in "${HANDWRITTEN_NAMES[@]}"; do echo "$n"; done | sort)
for n in "${REMOVED_NAMES[@]}"; do
  echo "$all_names" | grep -qx "$n" && fail "removed name $n is still declared"
done

# --- new names present exactly once ------------------------------------------
for n in "${NEW_MACRO_NAMES[@]}"; do
  c=$(echo "$macro_fns" | awk -v n="$n" '$2 == n' | wc -l)
  [ "$c" -eq 1 ] || fail "new name $n declared $c times, expected exactly 1"
done

# --- global uniqueness -------------------------------------------------------
dups=$(echo "$all_names" | uniq -d)
[ -z "$dups" ] || fail "duplicate declarations: $dups"

echo "OK: $total declarations ($macro_total macro + $hw_total hand-written), no intersections"