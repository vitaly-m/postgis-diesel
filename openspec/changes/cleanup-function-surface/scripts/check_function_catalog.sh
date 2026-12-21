#!/usr/bin/env bash
# Consistency gate for cleanup-function-surface (spec
# "Requirement: Function catalog", design D8). Run from the repository
# root (the script also locates the repo root itself):
#
#   openspec/changes/cleanup-function-surface/scripts/check_function_catalog.sh
#
# Verifies:
#   (a) every unique #[sql_name="..."] value in src/ (generator files
#       src/function_macros.rs + src/function_macros/*.rs plus the
#       hand-written modules src/functions.rs / src/functions_nullable.rs)
#       appears exactly once as a Function link target in FUNCTIONS.md;
#   (b) the catalog table row count equals the unique-SQL-name count
#       extracted from src/ (expected 222);
#   (c) every Function link matches
#       https://postgis.net/docs/manual-3.4/<Name>.html, except
#       ST_Length2DSpheroid which carries no link (‡ — no dedicated
#       manual page);
#   (d) README.md contains no postgis.net/docs/manual-3.4/ function links
#       and does link to FUNCTIONS.md.
#
# Each check reports OK or FAIL; the script exits non-zero if any check
# fails. Exits 0 when all checks pass.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
cd "$ROOT"

CATALOG="FUNCTIONS.md"
README="README.md"
MANUAL_RE='^https://postgis\.net/docs/manual-3\.4/[A-Za-z0-9_]+\.html$'
NO_LINK_NAME="ST_Length2DSpheroid"

SRC_FILES=(src/function_macros.rs src/functions.rs src/functions_nullable.rs)
if [ -d src/function_macros ]; then
  while IFS= read -r f; do SRC_FILES+=("$f"); done \
    < <(find src/function_macros -name '*.rs' | sort)
fi

FAILURES=0

# --- extract unique SQL names from src/ -------------------------------------
# Attribute lines look like `#[sql_name="ST_X"]`; for this gate only the
# attribute values matter — the same pattern the generator/manifest
# scripts key on.
src_sql=$(
  grep -hoE '#\[sql_name="[A-Za-z0-9_]+"\]' "${SRC_FILES[@]}" 2>/dev/null \
    | sed -E 's/.*"([A-Za-z0-9_]+)".*/\1/' | sort -u
)
src_count=$(echo "$src_sql" | grep -c . || true)
expected=222
if [ "$src_count" -ne "$expected" ]; then
  echo "FAIL (src): src/ has $src_count unique SQL names, expected $expected"
  FAILURES=$((FAILURES + 1))
fi

catalog_missing=0
[ -f "$CATALOG" ] || catalog_missing=1

# --- catalog-side extractions (only meaningful when the catalog exists) -----
cat_link_names=""
cat_nolink=""
cat_links=""
cat_rows=0
if [ "$catalog_missing" -eq 0 ]; then
  # link-target names: Function cells of the form [ST_X](https://…)
  cat_link_names=$(grep -oE '^\| \[[A-Za-z0-9_]+\]\(' "$CATALOG" \
    | sed -E 's/^\| \[([A-Za-z0-9_]+)\]\($/\1/' || true)
  # no-link Function cells: rows whose Function cell is plain `NAME‡`
  cat_nolink=$(grep -oE '^\| [A-Za-z0-9_]+‡ ' "$CATALOG" \
    | sed -E 's/^\| ([A-Za-z0-9_]+)‡ /\1/' || true)
  # link URLs (any markdown link whose target is an absolute URL)
  cat_links=$(grep -oE '\[[A-Za-z0-9_]+\]\(https://[^)]+\)' "$CATALOG" \
    | sed -E 's/^\[[A-Za-z0-9_]+\]\(([^)]+)\)$/\1/' || true)
  # table data rows: "| [ST_X](…)" (linked) or "| ST_X‡" (no-link) cells;
  # header/separator rows excluded
  cat_rows=$(grep -cE '^\| (\[ST_[A-Za-z0-9_]+\]\(|ST_[A-Za-z0-9_]+‡ )' "$CATALOG" || true)
fi

# --- (a) every unique SQL name appears exactly once as a link target --------
if [ "$catalog_missing" -eq 1 ]; then
  echo "FAIL (a): $CATALOG does not exist — SQL names cannot appear as link targets"
  FAILURES=$((FAILURES + 1))
else
  all_cat_names=$( { echo "$cat_link_names"; echo "$cat_nolink"; } | grep . | sort )
  missing=""
  dupes=""
  while IFS= read -r name; do
    c=$(echo "$all_cat_names" | grep -cx "$name" || true)
    if [ "$c" -eq 0 ]; then
      missing+=" $name"
    elif [ "$c" -gt 1 ]; then
      dupes+=" $name($c)"
    fi
  done <<< "$src_sql"
  extra=$(comm -13 <(echo "$src_sql" | sort) <(echo "$all_cat_names" | sort) || true)
  if [ -n "$missing" ] || [ -n "$dupes" ] || [ -n "$extra" ]; then
    echo "FAIL (a): catalog/src mismatch — missing:$missing duplicated:$dupes not-in-src:$extra"
    FAILURES=$((FAILURES + 1))
  else
    echo "OK (a): all $src_count unique SQL names appear exactly once in $CATALOG"
  fi
fi

# --- (b) row count equals unique-SQL-name count ------------------------------
if [ "$catalog_missing" -eq 1 ]; then
  echo "FAIL (b): $CATALOG does not exist — no table rows to count"
  FAILURES=$((FAILURES + 1))
else
  if [ "$cat_rows" -ne "$src_count" ]; then
    echo "FAIL (b): $CATALOG has $cat_rows table rows, expected $src_count (unique SQL names from src/)"
    FAILURES=$((FAILURES + 1))
  else
    echo "OK (b): $CATALOG row count is $cat_rows == $src_count unique SQL names"
  fi
fi

# --- (c) link pattern + no-link exception ------------------------------------
if [ "$catalog_missing" -eq 1 ]; then
  echo "FAIL (c): $CATALOG does not exist — no Function links to verify"
  FAILURES=$((FAILURES + 1))
else
  bad_links=$(echo "$cat_links" | grep . | grep -vE "$MANUAL_RE" || true)
  nolink_ok=$(echo "$cat_nolink" | grep . | grep -cx "$NO_LINK_NAME" || true)
  if [ -n "$bad_links" ] || [ "$nolink_ok" -ne 1 ]; then
    echo "FAIL (c): bad links:$bad_links — $NO_LINK_NAME no-link cells: $nolink_ok (expected exactly 1)"
    FAILURES=$((FAILURES + 1))
  else
    echo "OK (c): every Function link matches the manual-3.4 URL pattern; $NO_LINK_NAME carries no link (‡)"
  fi
fi

# --- (d) README slim-down ----------------------------------------------------
readme_bad=0
if grep -q 'postgis\.net/docs/manual-3\.4/' "$README"; then
  echo "  (d) $README still contains postgis.net/docs/manual-3.4/ function links"
  readme_bad=1
fi
if ! grep -q '\[FUNCTIONS\.md\](FUNCTIONS\.md)' "$README"; then
  echo "  (d) $README does not link to FUNCTIONS.md"
  readme_bad=1
fi
if [ "$readme_bad" -ne 0 ]; then
  echo "FAIL (d): README not slimmed down yet"
  FAILURES=$((FAILURES + 1))
else
  echo "OK (d): $README carries no manual-3.4 function links and links to FUNCTIONS.md"
fi

if [ "$FAILURES" -ne 0 ]; then
  echo "RESULT: $FAILURES check(s) failed"
  exit 1
fi
echo "OK: function catalog consistent ($src_count unique SQL names)"