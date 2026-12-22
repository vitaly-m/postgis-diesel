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
#       and does link to FUNCTIONS.md;
#   (e) every catalog row's Since cell equals the verified per-function
#       dataset (sql_name, since_cell, evidence/notes) exactly. The dataset
#       is embedded inline below so this gate survives change archiving —
#       it never reads the TSV by its (pre-archive) change path. Mismatches
#       are reported as `name: catalog='X' dataset='Y'`.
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

# --- (e) Since cells equal the verified dataset -----------------------------
# Verified per-function Since dataset (columns: sql_name, since_cell,
# evidence/notes; source of truth: data/function-since.tsv, design D8).
# Embedded inline via heredoc so the gate keeps working after the change is
# archived — reading the TSV by its change path broke an archived script
# once (the §11.2 lesson).
SINCE_DATASET=$(cat <<'SINCE_DATASET_EOF'
ST_3DClosestPoint	2.0.0	manual-3.4: Availability: 2.0.0
ST_3DDFullyWithin	2.0.0	manual-3.4: Availability: 2.0.0
ST_3DDistance	2.0.0	manual-3.4: Availability: 2.0.0
ST_3DDWithin	2.0.0	manual-3.4: Availability: 2.0.0
ST_3DIntersects	2.0.0	manual-3.4: Availability: 2.0.0
ST_3DLength	≤1.4	manual-1.4 page exists (probe 200); no availability line; documented as ST_Length3D from manual-1.5; current name from manual-2.0 (renamed 2.0.0 per Changed line)
ST_3DLineInterpolatePoint	3.0.0	manual-3.4: Availability: 3.0.0
ST_3DLongestLine	2.0.0	manual-3.4: Availability: 2.0.0
ST_3DMaxDistance	2.0.0	manual-3.4: Availability: 2.0.0
ST_3DPerimeter	≤1.4	manual-1.4 page exists (probe 200); no availability line; documented as ST_Perimeter3D from manual-1.5; current name from manual-2.0 (renamed 2.0.0 per Changed line)
ST_3DShortestLine	2.0.0	manual-3.4: Availability: 2.0.0
ST_AddMeasure	1.5.0	manual-3.4: Availability: 1.5.0
ST_AddPoint	1.1.0	manual-3.4: Availability: 1.1.0
ST_Affine	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Angle	2.5.0	manual-3.4: Availability: 2.5.0
ST_Area	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_AsBinary	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_AsEncodedPolyline	2.2.0	manual-3.4: Availability: 2.2.0
ST_AsEWKB	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_AsEWKT	≤1.4 (precision: 3.1)	manual-1.4 page exists (probe 200); no availability line
ST_AsGeoJSON	1.3.4	manual-3.4: Availability: 1.3.4
ST_AsGML	1.3.2	manual-3.4: Availability: 1.3.2
ST_AsHEXEWKB	1.2.2	manual-3.4: Availability: 1.2.2
ST_AsKML	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_AsLatLonText	2.0	manual-3.4: Availability: 2.0
ST_AsSVG	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_AsText	≤1.4 (precision: 2.5)	manual-1.4 page exists (probe 200); no availability line
ST_Azimuth	1.1.0	manual-3.4: Availability: 1.1.0
ST_Boundary	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_BoundingDiagonal	2.2.0	manual-3.4: Availability: 2.2.0
ST_Buffer	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_BuildArea	1.1.0	manual-3.4: Availability: 1.1.0
ST_Centroid	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_ChaikinSmoothing	2.5.0	manual-3.4: Availability: 2.5.0
ST_ClosestPoint	1.5.0	manual-3.4: Availability: 1.5.0
ST_Collect	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_CollectionExtract	1.5.0	manual-3.4: Availability: 1.5.0
ST_CollectionHomogenize	2.0.0	manual-3.4: Availability: 2.0.0
ST_ConcaveHull	2.0.0	manual-3.4: Availability: 2.0.0
ST_Contains	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_ContainsProperly	1.4.0	manual-3.4: Availability: 1.4.0
ST_ConvexHull	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_CoordDim	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_CoveredBy	1.2.2	manual-3.4: Availability: 1.2.2
ST_Covers	1.2.2	manual-3.4: Availability: 1.2.2
ST_Crosses	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_DelaunayTriangles	2.1.0	manual-3.4: Availability: 2.1.0
ST_DFullyWithin	1.5.0	manual-3.4: Availability: 1.5.0
ST_Difference	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Dimension	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Disjoint	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Distance	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_DistanceSphere	≤1.4	manual-1.4 page exists (probe 200); no availability line; documented as ST_Distance_Sphere from manual-1.5; current name from manual-2.2 (renamed 2.2.0 per Changed line); non-point geometry types supported from 1.5 ('Prior versions only work with points')
ST_DistanceSpheroid	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_DWithin	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_EndPoint	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Envelope	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Equals	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Expand	≤1.4 (multi-axis: 2.3)	manual-1.4 page exists (probe 200); no availability line
ST_ExteriorRing	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_FilterByM	2.5.0	manual-3.4: Availability: 2.5.0
ST_FlipCoordinates	2.0.0	manual-3.4: Availability: 2.0.0
ST_Force2D	≤1.4	manual-1.4 page exists (probe 200); no availability line; documented as ST_Force_2D from manual-1.5; current name from manual-2.2 (renamed 2.1.0 per Changed line)
ST_Force3D	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Force3DM	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Force3DZ	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Force4D	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_ForceCollection	1.2.2	manual-3.4: Availability: 1.2.2; page prose: prior to 1.3.4 this function will crash with Curves. This is fixed in 1.3.4+
ST_ForcePolygonCCW	2.4.0	manual-3.4: Availability: 2.4.0
ST_ForcePolygonCW	2.4.0	manual-3.4: Availability: 2.4.0
ST_ForceRHR	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_ForceSFS	2.1	first documented in manual-2.1 (index; no availability line)
ST_FrechetDistance	2.4.0	manual-3.4: Availability: 2.4.0; previous catalog marked 3.2; manual-3.4 states Availability: 2.4.0; densifyFrac parameter has no documented version
ST_GeneratePoints	2.3.0 (seed: 3.0)	manual-3.4: Availability: 2.3.0
ST_GeogFromText	1.5	first documented in manual-1.5 (manual-1.4 probe 404)
ST_GeogFromWKB	1.5	first documented in manual-1.5 (manual-1.4 probe 404)
ST_GeographyFromText	1.5	first documented in manual-1.5 (manual-1.4 probe 404)
ST_GeoHash	1.4.0	manual-3.4: Availability: 1.4.0
ST_GeomCollFromText	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_GeometricMedian	2.3.0	manual-3.4: Availability: 2.3.0
ST_GeometryFromText	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_GeometryN	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_GeometryType	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_GeomFromEWKB	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_GeomFromEWKT	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_GeomFromGeoHash	2.1.0	manual-3.4: Availability: 2.1.0
ST_GeomFromGeoJSON	2.0.0	manual-3.4: Availability: 2.0.0
ST_GeomFromGML	1.5 (default srid: 2.0)	manual-3.4: Availability: 1.5
ST_GeomFromKML	1.5	manual-3.4: Availability: 1.5
ST_GeomFromText	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_GeomFromWKB	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_HausdorffDistance	1.5.0	manual-3.4: Availability: 1.5.0
ST_Hexagon	3.1.0	manual-3.4: Availability: 3.1.0
ST_InteriorRingN	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_InterpolatePoint	2.0.0	manual-3.4: Availability: 2.0.0
ST_Intersection	≤1.4 (gridSize: 3.1)	manual-1.4 page exists (probe 200); no availability line
ST_Intersects	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_IsClosed	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_IsCollection	2.0	first documented in manual-2.0 (index; no availability line)
ST_IsEmpty	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_IsPolygonCCW	2.4.0	manual-3.4: Availability: 2.4.0
ST_IsPolygonCW	2.4.0	manual-3.4: Availability: 2.4.0
ST_IsRing	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_IsSimple	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_IsValid	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_IsValidReason	1.4	manual-3.4: Availability: 1.4
ST_Length2D	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Length	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_LengthSpheroid	1.2.2	manual-3.4: Availability: 1.2.2
ST_Letters	3.3.0	manual-3.4: Availability: 3.3.0
ST_LineCrossingDirection	1.4	manual-3.4: Availability: 1.4
ST_LineFromEncodedPolyline	2.2.0	manual-3.4: Availability: 2.2.0
ST_LineFromMultiPoint	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_LineFromText	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_LineFromWKB	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_LineInterpolatePoint	0.8.2	manual-3.4: Availability: 0.8.2; page prose: Z and M supported added in 1.1.1; documented as ST_Line_Interpolate_Point from manual-1.5; current name from manual-2.1 (renamed 2.1.0 per Changed line); Availability 0.8.2 is a pre-1.x version as documented in manual-3.4 (raw HTML verified); Z/M support added 1.1.1
ST_LineInterpolatePoints	2.5.0	manual-3.4: Availability: 2.5.0
ST_LineLocatePoint	1.1.0	manual-3.4: Availability: 1.1.0; documented as ST_Line_Locate_Point from manual-1.5; current name from manual-2.1 (renamed 2.1.0 per Changed line)
ST_LineMerge	1.1.0 (directed: 3.3)	manual-3.4: Availability: 1.1.0
ST_LinestringFromWKB	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_LineSubstring	1.1.0	manual-3.4: Availability: 1.1.0; page prose: Z and M supported added in 1.1.1; documented as ST_Line_Substring from manual-1.5; current name from manual-2.1 (renamed 2.1.0 per Changed line)
ST_LocateAlong	1.1.0	manual-3.4: Availability: 1.1.0; page: by old name ST_Locate_Along_Measure; documented as ST_Locate_Along_Measure from manual-1.5; current name from manual-2.0 (renamed 2.0.0 per Changed line)
ST_LocateBetweenElevations	1.4.0	manual-3.4: Availability: 1.4.0
ST_LocateBetween	1.1.0	manual-3.4: Availability: 1.1.0; page: by old name ST_Locate_Between_Measures; documented as ST_Locate_Between_Measures from manual-1.5; current name from manual-2.0 (renamed 2.0.0 per Changed line)
ST_LongestLine	1.5.0	manual-3.4: Availability: 1.5.0
ST_MakeEnvelope	1.5	manual-3.4: Availability: 1.5
ST_MakeLine	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_MakePoint	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_MakePointM	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_MakePolygon	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_MakeValid	2.0.0 (options: 3.2)	manual-3.4: Availability: 2.0.0; algorithm options ('linework'/'structure') require GEOS >= 3.10.0
ST_MaxDistance	1.5.0	manual-3.4: Availability: 1.5.0
ST_MemSize	≤1.4	manual-1.4 page exists (probe 200); no availability line; documented as ST_Mem_Size from manual-1.5; current name from manual-2.2
ST_M	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_MinimumBoundingCircle	1.4.0	manual-3.4: Availability: 1.4.0
ST_MinimumClearance	2.3.0	manual-3.4: Availability: 2.3.0
ST_MinimumClearanceLine	2.3.0	manual-3.4: Availability: 2.3.0
ST_MLineFromText	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_MPointFromText	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_MPolyFromText	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Multi	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_NDims	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Node	2.0.0	manual-3.4: Availability: 2.0.0
ST_Normalize	2.3.0	manual-3.4: Availability: 2.3.0
ST_NPoints	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_NRings	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_NumGeometries	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_NumInteriorRing	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_NumInteriorRings	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_NumPatches	2.0.0	manual-3.4: Availability: 2.0.0
ST_NumPoints	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_OffsetCurve	2.0	manual-3.4: Availability: 2.0
ST_OrderingEquals	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_OrientedEnvelope	2.5.0	manual-3.4: Availability: 2.5.0
ST_Overlaps	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_PatchN	2.0.0	manual-3.4: Availability: 2.0.0
ST_Perimeter2D	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Perimeter	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_PointFromGeoHash	2.1.0	manual-3.4: Availability: 2.1.0
ST_PointFromText	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_PointFromWKB	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Point	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_PointInsideCircle	1.2	manual-3.4: Availability: 1.2; documented as ST_Point_Inside_Circle from manual-1.5; current name from manual-3.0 (renamed 2.2.0 per Changed line)
ST_PointM	3.2	first documented in manual-3.2 (index; no availability line)
ST_PointN	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_PointOnSurface	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Points	2.3.0	manual-3.4: Availability: 2.3.0
ST_PointZ	3.2	first documented in manual-3.2 (index; no availability line)
ST_PointZM	3.2	first documented in manual-3.2 (index; no availability line)
ST_PolygonFromText	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Polygon	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Project	2.0.0	manual-3.4: Availability: 2.0.0
ST_QuantizeCoordinates	2.5.0	manual-3.4: Availability: 2.5.0
ST_ReducePrecision	3.1.0	manual-3.4: Availability: 3.1.0
ST_Relate	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_RelateMatch	2.0.0	manual-3.4: Availability: 2.0.0
ST_RemovePoint	1.1.0	manual-3.4: Availability: 1.1.0
ST_RemoveRepeatedPoints	2.0	manual-2.0 index+page (page claims 2.2.0; contradiction); manual-3.4 page claims Availability: 2.2.0, but the function is fully documented from manual-2.0 — oldest archive wins
ST_Reverse	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Rotate	≤1.4 (origin parameters: 2.0)	manual-1.4 page exists (probe 200); no availability line
ST_RotateX	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_RotateY	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_RotateZ	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Scale	1.1.0	manual-3.4: Availability: 1.1.0
ST_Scroll	3.2.0	manual-3.4: Availability: 3.2.0
ST_Segmentize	1.2.2	manual-3.4: Availability: 1.2.2
ST_SetEffectiveArea	2.2.0	manual-3.4: Availability: 2.2.0
ST_SetPoint	1.1.0	manual-3.4: Availability: 1.1.0
ST_SetSRID	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_SharedPaths	2.0.0	manual-3.4: Availability: 2.0.0
ST_ShiftLongitude	≤1.4	manual-1.4 page exists (probe 200); no availability line; documented as ST_Shift_Longitude from manual-1.5; current name from manual-3.2
ST_ShortestLine	1.5.0	manual-3.4: Availability: 1.5.0
ST_Simplify	1.2.2	manual-3.4: Availability: 1.2.2
ST_SimplifyPolygonHull	3.3.0	manual-3.4: Availability: 3.3.0
ST_SimplifyPreserveTopology	1.3.3	manual-3.4: Availability: 1.3.3
ST_SimplifyVW	2.2.0	manual-3.4: Availability: 2.2.0
ST_Snap	2.0.0	manual-3.4: Availability: 2.0.0
ST_SnapToGrid	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Split	2.0.0	manual-3.4: Availability: 2.0.0
ST_Square	3.1.0	manual-3.4: Availability: 3.1.0
ST_SRID	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_StartPoint	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Subdivide	2.2.0	manual-3.4: Availability: 2.2.0
ST_Summary	1.2.2	manual-3.4: Availability: 1.2.2
ST_SymDifference	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_TileEnvelope	3.0.0	manual-3.4: Availability: 3.0.0
ST_Touches	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Transform	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Translate	1.2.2	manual-3.4: Availability: 1.2.2
ST_TransScale	1.1.0	manual-3.4: Availability: 1.1.0
ST_TriangulatePolygon	3.3.0	manual-3.4: Availability: 3.3.0
ST_UnaryUnion	2.0.0	manual-3.4: Availability: 2.0.0
ST_Union	≤1.4 (gridSize: 3.1)	manual-1.4 page exists (probe 200); no availability line
ST_VoronoiLines	2.3.0	manual-3.4: Availability: 2.3.0
ST_VoronoiPolygons	2.3.0	manual-3.4: Availability: 2.3.0
ST_Within	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_WrapX	2.3.0	manual-3.4: Availability: 2.3.0
ST_X	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Y	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Z	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Zmflag	≤1.4	manual-1.4 page exists (probe 200); no availability line
ST_Length2DSpheroid	3.0‡	no dedicated manual page in any archived version (‡); binding verified on PostGIS 3.3.4
SINCE_DATASET_EOF
)

if [ "$catalog_missing" -eq 1 ]; then
  echo "FAIL (e): $CATALOG does not exist — no Since cells to verify"
  FAILURES=$((FAILURES + 1))
else
  # catalog-side "name<TAB>since-cell" per data row (same row pattern as (b));
  # Function cell is `[NAME](url)` (linked) or `NAME‡` (no-link exception)
  cat_since=$(grep -E '^\| (\[ST_[A-Za-z0-9_]+\]\(|ST_[A-Za-z0-9_]+‡ )' "$CATALOG" \
    | awk -F'|' '
        {
          cell = $2; gsub(/^[ \t]+/, "", cell); gsub(/[ \t]+$/, "", cell)
          since = $4; gsub(/^[ \t]+/, "", since); gsub(/[ \t]+$/, "", since)
          if (substr(cell, 1, 1) == "[")
            name = substr(cell, 2, index(cell, "]") - 2)
          else {
            name = cell
            sub(/‡.*$/, "", name)
            gsub(/[ \t]+$/, "", name)
          }
          printf "%s\t%s\n", name, since
        }' || true)

  if [ -z "$cat_since" ]; then
    echo "FAIL (e): no catalog rows extracted for Since verification"
    FAILURES=$((FAILURES + 1))
  else
    # one awk pass over "embedded dataset lines, sentinel, catalog rows":
    # dataset rows feed the lookup table, catalog rows are compared against
    # it; leftover dataset rows (never reached from the catalog) are reported
    # too. Output: one `name: catalog='X' dataset='Y'` line per mismatch,
    # then a MISMATCHES=<n> summary line.
    e_report=$(printf '%s\n---CATALOG-ROWS---\n%s\n' "$SINCE_DATASET" "$cat_since" \
      | awk -F'\t' '
          BEGIN { q = sprintf("%c", 39) }
          $0 == "---CATALOG-ROWS---" { phase = 1; next }
          phase != 1 { ds[$1] = $2; ds_order[++n_ds] = $1; next }
          NF < 2 { next }
          {
            name = $1; since = $2
            seen[name] = 1; n_cat++
            if (!(name in ds)) {
              printf "%s: catalog=%s%s%s dataset=%s%s%s\n", name, q, since, q, q, "<no row>", q
              bad++
            } else if (ds[name] != since) {
              printf "%s: catalog=%s%s%s dataset=%s%s%s\n", name, q, since, q, q, ds[name], q
              bad++
            }
          }
          END {
            for (i = 1; i <= n_ds; i++) {
              k = ds_order[i]
              if (!(k in seen)) {
                printf "%s: catalog=%s%s%s dataset=%s%s%s\n", k, q, "<no row>", q, q, ds[k], q
                bad++
              }
            }
            printf "MISMATCHES=%d CHECKED=%d DATASET=%d\n", bad + 0, n_cat + 0, n_ds + 0
          }')
    e_bad=$(echo "$e_report" | sed -nE 's/^MISMATCHES=([0-9]+) CHECKED=([0-9]+) DATASET=([0-9]+)$/\1/p')
    e_checked=$(echo "$e_report" | sed -nE 's/^MISMATCHES=[0-9]+ CHECKED=([0-9]+) DATASET=[0-9]+$/\1/p')
    e_ds=$(echo "$e_report" | sed -nE 's/^MISMATCHES=[0-9]+ CHECKED=[0-9]+ DATASET=([0-9]+)$/\1/p')
    e_lines=$(echo "$e_report" | grep -v '^MISMATCHES=' || true)
    if [ -n "$e_lines" ]; then
      echo "$e_lines"
      echo "FAIL (e): $e_bad of $e_checked Since cells differ from the verified dataset ($e_ds dataset rows)"
      FAILURES=$((FAILURES + 1))
    else
      echo "OK (e): all $e_checked Since cells equal the verified dataset ($e_ds dataset rows)"
    fi
  fi
fi

if [ "$FAILURES" -ne 0 ]; then
  echo "RESULT: $FAILURES check(s) failed"
  exit 1
fi
echo "OK: function catalog consistent ($src_count unique SQL names)"