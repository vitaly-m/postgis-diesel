# Design

## Context

`postgis-diesel` binds PostGIS SQL geometry functions to Rust/Diesel. The
baseline is PostGIS 3.3 (`docker-compose.yml` service `postgis`, image
`postgis/postgis:15-3.3`; spec requirement "Minimum PostGIS version"). All
230 unique SQL names / 300 declarations (24 legacy + 72 wave-1 + 204 wave-2)
are generated from group macros in `src/function_macros.rs` (298 macro
declarations + 2 hand-written `G: GeoType` generics) and re-exported through
`functions::` / `functions_nullable::`.

Ground-truth audit for this change (PostGIS 3.3, not the latest docs):

- Last release tag `v3.1.1` (fb02d43) predates wave-1/wave-2: 20 src files, no
  `function_macros.rs`, none of the 16 names removed here, and
  `st_subdivide` already present in `functions.rs`/`functions_nullable.rs`.
- `stable-3.3` sources (`postgis.sql.in`, `legacy.sql.in`) and `pg_proc` of
  `postgis/postgis:15-3.3`:
  - `ST_Area2D` carries "-- Deprecation in 1.3.4" and its body is a wrapper
    over `ST_Area`;
  - `ST_SymmetricDifference` is a SQL wrapper `SELECT ST_SymDifference(g1,
    g2, -1.0)` (legacy name deprecated in 1.2.3 per `legacy.sql.in`);
  - `ST_CleanGeometry` exists ("Availability: 2.0.0") but has no page in
    manual-3.3 and no page in the current docs;
  - the 13 legacy `FromText`/`FromWKB` aliases marked † in the README have no
    manual-3.3 page (404);
  - `ST_MPointFromText`/`ST_MPolyFromText` ARE documented (manual-3.3 pages
    exist) and carry no deprecation marker anywhere — they stay;
  - `ST_Force3D`/`ST_Force3DM`/`ST_Force3DZ`/`ST_Force4D`/`ST_ForceCollection`/
    `ST_ShiftLongitude`/`ST_DistanceSpheroid`/`ST_LengthSpheroid`/
    `ST_Length2DSpheroid`/`ST_Zmflag` are the ACTUAL 3.3 names in `pg_proc`
    (the underscore/case variants in the latest docs do not exist in 3.3) —
    they stay unchanged;
  - `ST_Subdivide` is `RETURNS setof geometry` (`proretset = t`), signature
    `(geom, max_vertices DEFAULT 256, gridsize DEFAULT -1)`; no PostGIS
    variant returns a geometry collection.
- `.ripwire_quality_acks` holds ~58 acknowledgements across 8 root causes
  (cluster table in D5).
- The wave-2 change `add-postgis-geometry-functions` is archived
  (`2026-12-19-…`) and synced into the main spec; the tables modified here
  are the synced ones.

## Goals / Non-Goals

**Goals:**

1. Remove the 16 unreleased legacy/deprecated names (27 declaration lines)
   WITHOUT `#[deprecated]` attributes — they never shipped in a release tag,
   so there is no API contract to honor (owner decision, 2026-12-19).
2. Add the 8 missing simple PostGIS 3.3 functions (12 declarations) per the
   normative table in D2, following the wave-2 stub → real-name TDD pattern.
3. Keep `st_subdivide` and document its set-returning semantics (D3).
4. Split `src/function_macros.rs` into per-group modules without changing the
   public API (D4).
5. Resolve the ripwire quality acks at the root instead of acknowledging them
   (D5); target: `.ripwire_quality_acks` left with comments only.
6. Refresh README (remove the removed entries and the † footnote; the
   `ST_MPolyFromText`/`ST_MultiPolygonFromText` mis-links disappear with the
   entries) and the API manifest contract (D6).

**Non-Goals:**

- No SRF mechanism (Dump*/HexagonGrid/SquareGrid/FromFlatGeobuf stay out;
  future-change candidate).
- No Box2D/Box3D types, aggregates, window functions, or record returns
  (issue #50 territory).
- No curve/trajectory/CPA/niche-format functions (wave-2 D6 exclusions stand).
- No PostGIS version bump; baseline stays 3.3.
- No behavior change to existing bindings other than the removals.

## Decisions

### D1. Removal without deprecation markers

Rationale: none of the 16 names shipped in any release tag (verified against
`v3.1.1`), so removing them breaks no released API; the owner explicitly
decided to remove the names outright, without adding explicit deprecation
markers — no `#[deprecated]` attribute, no rename shims.

Removal list — 16 SQL names, 27 declaration lines in `src/function_macros.rs`:

| Removed SQL name | Rust declarations | lines | group | replacement (already implemented) |
|---|---|---|---|---|
| ST_GeomCollFromWKB | st_geom_coll_from_wkb, st_geom_coll_from_wkb_srid | 2 | constructors_parse_fns | ST_GeomFromWKB |
| ST_MLineFromWKB | st_m_line_from_wkb, st_m_line_from_wkb_srid | 2 | constructors_parse_fns | ST_GeomFromWKB |
| ST_MPointFromWKB | st_m_point_from_wkb, st_m_point_from_wkb_srid | 2 | constructors_parse_fns | ST_GeomFromWKB |
| ST_MPolyFromWKB | st_m_poly_from_wkb, st_m_poly_from_wkb_srid | 2 | constructors_parse_fns | ST_GeomFromWKB |
| ST_MultiLineFromWKB | st_multi_line_from_wkb | 1 | constructors_parse_fns | ST_GeomFromWKB |
| ST_MultiLineStringFromText | st_multi_line_string_from_text, …_srid | 2 | constructors_parse_fns | ST_GeomFromText |
| ST_MultiPointFromText | st_multi_point_from_text | 1 | constructors_parse_fns | ST_GeomFromText |
| ST_MultiPointFromWKB | st_multi_point_from_wkb, …_srid | 2 | constructors_parse_fns | ST_GeomFromWKB |
| ST_MultiPolyFromWKB | st_multi_poly_from_wkb, …_srid | 2 | constructors_parse_fns | ST_GeomFromWKB |
| ST_MultiPolygonFromText | st_multi_polygon_from_text, …_srid | 2 | constructors_parse_fns | ST_GeomFromText |
| ST_PolyFromText | st_poly_from_text, …_srid | 2 | constructors_parse_fns | ST_GeomFromText |
| ST_PolyFromWKB | st_poly_from_wkb, …_srid | 2 | constructors_parse_fns | ST_GeomFromWKB |
| ST_PolygonFromWKB | st_polygon_from_wkb, …_srid | 2 | constructors_parse_fns | ST_GeomFromWKB |
| ST_SymmetricDifference | st_symmetric_difference | 1 | processing_fns | ST_SymDifference |
| ST_Area2D | st_area_2d | 1 | measures2_fns | ST_Area |
| ST_CleanGeometry | st_clean_geometry | 1 | processing_fns | (none — undocumented in PostGIS manuals) |

Evidence per group: the 13 aliases have no manual-3.3 page (404) and are the
README † list; `ST_Area2D` is explicitly deprecated in the 3.3 sources;
`ST_SymmetricDifference` is a deprecated legacy wrapper; `ST_CleanGeometry`
exists in 3.3 but is documented nowhere (owner decision to remove).

Kept despite looking "old" (do NOT remove): `ST_MPointFromText`,
`ST_MPolyFromText` (documented, no marker), `ST_Length2DSpheroid` (no
replacement exists in 3.3), and the whole `ST_Force3D`/`ST_ShiftLongitude`/
`*Spheroid`/`ST_Zmflag` family — these spellings ARE the 3.3 names in
`pg_proc`; the newer-docs variants (underscores, `ST_ZMFlag`) do not exist in
3.3 and renaming them would break the baseline.

README: drop the 13 † parsing entries and the † footnote (line ~29); drop the
`ST_SymmetricDifference†`, `ST_CleanGeometry‡`, `ST_Area2D‡` entries; the
`ST_MPolyFromText` self-link and the `ST_MultiPolygonFromText → ST_MPolyFromText`
mis-link disappear with the removed entries (typo fix = removal). Add the 8
new functions under their manual-3.3 categories.

### D2. Eight new functions — normative table

12 declarations (11 group-macro + 1 hand-written generic), naming per the
existing "Naming and arity conventions" requirement (base name = canonical
arity, suffixes named after the first additional parameter, cumulative; SQL
`DEFAULT` values not exposed — callers pass explicit arguments):

| SQL | Rust | Arguments | Declared result | Load class (mapping) | macro group | manual-3.3 category |
|---|---|---|---|---|---|---|
| ST_Expand | st_expand | geom: Geometry, dx: Float8 | Geometry | GeometryContainer | processing_fns | 8.17 Bounding Box |
| ST_Expand | st_expand_dy | geom: Geometry, dx: Float8, dy: Float8, dz: Float8, dm: Float8 | Geometry | GeometryContainer | processing_fns | 8.17 Bounding Box |
| ST_Letters | st_letters | p1: Text | Geometry | GeometryContainer | constructors_direct_fns | 8.3 Constructors |
| ST_LineMerge | st_line_merge | p1: Geometry | Geometry | GeometryContainer | processing_fns | 8.14 Processing |
| ST_LineMerge | st_line_merge_directed | p1: Geometry, p2: Bool | Geometry | GeometryContainer | processing_fns | 8.14 Processing |
| ST_MakePoint | st_make_point | p1: Float8, p2: Float8 | Geometry | Point | constructors_direct_fns | 8.3 Constructors |
| ST_MakePoint | st_make_point_z | p1: Float8, p2: Float8, p3: Float8 | Geometry | Point | constructors_direct_fns | 8.3 Constructors |
| ST_MakePoint | st_make_point_zm | p1: Float8, p2: Float8, p3: Float8, p4: Float8 | Geometry | Point | constructors_direct_fns | 8.3 Constructors |
| ST_MakePointM | st_make_point_m | p1: Float8, p2: Float8, p3: Float8 | Geometry | Point | constructors_direct_fns | 8.3 Constructors |
| ST_MemSize | st_mem_size | geom: Geometry | Integer | — (scalar) | accessors_fns | 8.4 Accessors |
| ST_OffsetCurve | st_offset_curve | p1: Geometry, p2: Float8, p3: Text | Geometry | GeometryContainer | processing_fns | 8.14 Processing |
| ST_Summary | st_summary | geog: `G: GeoType` | Text | — (scalar) | hand-written generic | 8.4 Accessors |

Notes:

- `pg_proc` 3.3 signatures verified live: `ST_Expand` geometry overloads are
  2-arg `(geom, dx)` (square, dy = dx) and 5-arg `(geom, dx, dy, dz DEFAULT
  0, dm DEFAULT 0)` — there is no 3-arg overload, so the extended declaration
  is the full 5-arg form, suffix `_dy` per the cumulative convention.
- `ST_MakePointM` has a single 3-float8 overload in 3.3 (`POINT M (1 2 3)`
  verified live); the 4-arg call does not exist. Pinned by an integration
  test.
- `ST_Letters` json overload (`font json DEFAULT NULL`) is NOT declared —
  wave-2 D6 excludes json/jsonb overloads; the 1-arg base call uses the SQL
  default.
- `ST_OffsetCurve` declared at full arity `(line, distance, params)` following
  the `ST_TileEnvelope` precedent (defaults not exposed).
- `ST_Summary` is a hand-written `G: GeoType` generic (like `st_set_srid`,
  declared in both `functions.rs` and `functions_nullable.rs`) because it has
  geometry AND geography overloads and returns `Text`.
- Declared result types follow the existing declarations: geometry-returning
  functions use `$crate::sql_types::Geometry`; the mapping table's "Rust
  result" column is the guaranteed LOAD class (`ST_MakePoint`,
  `ST_MakePointM` join the `Point` row; the removed alias names leave the
  row).
- Spec placement: `ST_Expand` gets its own ADDED requirement "Bounding box
  functions" (manual 8.17); the rest extend the existing requirements
  (constructors direct+grid, processing, accessors). Macro placement follows
  implementation cohesion (`ST_Expand` lives in `processing_fns`).
- TDD pattern (wave-2 house style): Preparation adds the declarations with
  `__stub_<SQL>` names so tests compile and fail on behavior; Test tasks add
  the integration tests (red); Implementation swaps in the real SQL names
  (green).
- Counts after the change: macro declarations 298 − 27 + 11 = 282, plus 3
  hand-written generics (`st_set_srid`, `st_intersection`, `st_summary`) =
  285 total; unique SQL names 230 − 16 + 8 = 222. Per-group macro counts:
  legacy 24, accessors 20, measures 23, validation 3, output 27,
  constructors_parse 39, constructors_direct 28, linear_ref 14, transform 32,
  processing 65, predicates 5, measures2 2.

### D3. ST_Subdivide — keep, document set-returning semantics

`st_subdivide` shipped in `v3.1.1` (release-tag condition for removal not
met). In PostGIS 3.3 it is `RETURNS setof geometry` (`proretset = t`); the
function IS the collection-splitter — there is no PostGIS variant that returns
a single geometry collection. `diesel::define_sql_function!` cannot express
set-returning functions; the current scalar declaration (3-arg, result
`Geometry`) compiles, and PostgreSQL expands the SRF in the SELECT list so
each output row carries one sub-geometry that decodes as `Geometry`
(integration tests green). Decision: keep the declaration; document the
semantics in the generated rustdoc and in the spec (new scenario "Set-returning
semantics of st_subdivide" under "Existing public API preserved"). A real SRF
mechanism (or a collection-returning wrapper) is out of scope — future-change
candidate.

### D4. Split `src/function_macros.rs` into per-group modules

Layout: `src/function_macros.rs` remains the module root (mod declarations,
`geo_nul!`, the dual-null generator); each group macro moves to
`src/function_macros/<group>.rs` (12 files: accessors, constructors_parse,
constructors_direct, linear_ref, transform, processing, predicates, measures2,
measures, validation, output, legacy). `#[macro_export]` macros stay
root-anchored (macro_rules export semantics are path-independent). The
`pub use crate::function_macros::*::*;` re-export lines in
`functions.rs`/`functions_nullable.rs` are the bridge to the public API:
the public paths `functions::`/`functions_nullable::` are preserved — a
re-export line changes only when a new name joins an existing list or a
new hand-written generic block is appended (owner requirement: exports
remain where v3.1.1 had them). Proof obligations:
`tests/legacy_api_compat_probe.rs` green, manifest green, `cargo test
--all-features --no-run`, clippy clean. The large tables
(`transform_fns`, `processing_fns`) are split into sub-tables composed by the
group macro (ack cluster R6) — this lands naturally with the module split.
Base branch: `master` (contains the synced wave-2 spec).

### D5. Resolve the ripwire quality acks at the root

Target: `.ripwire_quality_acks` ends with explanatory comments only; every
fix is verified by a ripwire quality re-run plus the existing test suites.
Clusters (ack lines → root cause → resolution → verification):

| # | ack lines | root cause | resolution | verification |
|---|---|---|---|---|
| R1 | ~10 | "shared fast-path shape" duplicated across the LineString/MultiPoint/Polygon/MultiLineString EWKB read fast paths (complexity 5fb7/746b, nesting ×2, verbosity ×2, duplication 78dfe/e7845/8f621b2/e80f0f3, churn ×2) | extract one shared bounds-checked point-decode fast-path helper (single implementation, thin per-type glue) used by all four `read_body` fast paths | EWKB parity tests + criterion transform bench + alloc budget + ripwire |
| R2 | ~10 | 7-variant dispatch repeated across `ewkb_len`/`dimension`/`geometry_type`/`srid` (write_to_read_from_sql.rs:48, geometrycollection.rs:149 ×3 kinds, geometrycontainer.rs:12, alloc_budget_test.rs:357/465/468) | one macro generating all four trait matches from a single variant table (the ack text itself proposes this) | compile + unit tests + ripwire |
| R3 | ~18 | alloc_budget_test inline fixtures duplicate the benches/common builders (dead-code ×6, duplication ×10); benches/common/mod.rs:51 | shared fixture module included by BOTH tests and benches via `#[path]`; supersedes the wave-2 "tests/ self-contained" decision (measurement semantics of the alloc-budget tests must not change) | alloc budget tests green + ripwire |
| R4 | ~9 | fixture boilerplate duplicated across geom_*_test.rs (linear_ref ×5, transform, constructors_direct) | `tests/common/mod.rs` with connection/init/table helpers; migrate the named files | the named test files green + ripwire |
| R5 | ~3 | manual per-shape GeoJSON Deserialize visitors (geojson.rs:628, 940; geojson_parity_test.rs:223) | macro generating the seven Deserialize impls from (type name, target type, seed); generated code byte-equivalent | geojson parity test + ripwire |
| R6 | ~2 | `transform_fns`/`processing_fns` table length (function_macros.rs:2056, 2441) | sub-table composition (lands with the D4 split) | manifest + compile + ripwire |
| R7 | ~2 | in-crate parity characterization duplicates the integration parity tests (geojson.rs:756, 763) | dedupe: integration tests are the source of truth; collapse the in-crate ones into a data-driven table or remove | geojson tests + ripwire |
| R8 | ~1 | alloc-budget rows intentionally parallel the spec scenarios (alloc_budget_test.rs:268) | data-driven rows generated from the transform-performance spec table | alloc budget green + ripwire |

Sequencing: R2 → R6/D4 → R1 → R5 → R7 → R3/R4 → R8 (independent and
low-risk first; the shared-fixture refactor last because it touches the
measurement tests).

### D6. API manifest contract refresh

Script moves to `openspec/changes/cleanup-function-surface/scripts/check_api_manifest.sh`
and scans `src/function_macros.rs` + `src/function_macros/*.rs` (works before
AND after the D4 split). Expected values: TOTAL 285 (282 macro + 3
hand-written generics); per-group counts from D2; the 27 removed legacy Rust
declarations (16 SQL names) absent; the 11 new group-macro Rust names
present exactly once plus the hand-written `st_summary`; no name intersects
another. The "API manifest" requirement is MODIFIED accordingly.

### D7. Documentation policy: no artifact references in comments; executable Rust Doc

93 comments in `src/` and `tests/` reference change artifacts (`design.md`,
`design D<n>`, `specs/postgis-sql-functions/spec.md:<lines>`,
`openspec/changes/...`): 18 in `src/` (module docs of the group macros, four
declaration docs — `function_macros.rs:546,614,734,3519` — and `geojson.rs`),
52 across 15 test files. These leak planning context into the code and the
generated rustdoc and go stale as the change evolves.

The established documentation pattern (wave-2): a declaration's Rust Doc is
behavior description + `SQL: <name>.` + a doc test that only builds the
expression (`let _expr = st_x(...)`) — it compiles and runs with
`cargo test --doc`, no database. 202 of the 298 current macro declarations
already follow it (the wave-2 set); the legacy/wave-1 declarations carry
description-only rustdoc.

Decisions:

1. Remove all 93 artifact references from `src/` and `tests/` comments,
   rewriting each site as self-contained behavior documentation. Normative
   content survives (e.g. "`ST_IsValid` `flags` arity is a separate Rust
   function `st_is_valid_flags`" stays; the "per design D2" citation goes).
2. The 12 new declarations (D2) ship the full pattern from the Preparation
   stage: description + `SQL:` + doc test. Doc tests compile against stub SQL
   names (expression builders do not touch the database), so they land with
   the stubs and stay green through Implementation.
3. The `st_subdivide` rustdoc note (D3) is written as behavior
   documentation (set-returning expansion in the SELECT list), not as a spec
   citation.
4. Gate: the grep pattern of the spec requirement
   (`//.*(design\.md|design D[0-9]|proposal|spec\.md|specs/|tasks\.md|openspec)`)
   over `src/` + `tests/` finds nothing, and `cargo test --all-features`
   (doc tests included) passes. Landed by tasks 2.3, 4.1, 5.2, 8.1.
5. Scope: `.ripwire_quality_acks` is a ripwire ledger, not code
   documentation — outside the gate; its design/task citations mostly leave
   with the D5 resolutions anyway.

### D8. Function catalog — `FUNCTIONS.md` and README slim-down

**Decision:** move the per-function listing out of `README.md` into a new
root-level `FUNCTIONS.md` — the single catalog of the supported SQL
functions. The README keeps only usage-oriented content (intro, usage
example, generated-schema-types removal, test instructions, benchmarking)
plus a pointer to the catalog.

- **File name:** `FUNCTIONS.md` at the repository root. Rejected
  alternatives: `SUPPORTED_FUNCTIONS.md` (verbose), `docs/functions.md`
  (hidden from the root; no other docs justify a `docs/` tree).
- **Groups:** the thirteen categories of the current README listing are
  kept as-is — they mirror the PostGIS manual grouping and the generator's
  macro groups.
- **Format:** every group is a table `| Function | Rust | Since |
  Description |`: *Function* — the SQL name linked to its PostGIS 3.4
  manual page (existing URLs are reused); *Rust* — all Rust declaration
  names of that SQL name, comma-separated, extracted mechanically from the
  `#[sql_name="…"]` ↔ `fn st_…` pairs (hand-typing is error-prone: the
  mapping is not naive snake_case, e.g. `ST_Force3D` → `st_force3_d`);
  *Since* — the PostGIS version the function became available, verified
  against the official documentation, never guessed and never the crate
  floor: (1) an explicit introduction stated by the function's manual-3.4
  page ("Availability: X.Y[.Z]" as the function's availability — e.g.
  `ST_MakeValid` 2.0.0, `ST_LineMerge` 1.1.0, `ST_Summary` 1.2.2,
  `ST_FrechetDistance` 2.4.0, `ST_Hexagon`/`ST_Square`/`ST_ReducePrecision`
  3.1.0, `ST_Scroll` 3.2.0, `ST_Letters`/`ST_SimplifyPolygonHull`/
  `ST_TriangulatePolygon` 3.3.0); an Availability line about a sub-feature
  ("1.5.0 geography support was introduced") is NOT an introduction
  version; (2) otherwise the oldest archived manual documenting the
  function (postgis.net/docs/manual-{1.4,1.5,2.0,…,3.4}/reference.html) —
  a function documented in manual-1.4, the oldest archived manual, gets
  "≤1.4"; (3) pages with rename notes are probed under the old name too
  (`ST_LineLocatePoint` was `ST_Line_Locate_Point` up to 2.0.x;
  `ST_MemSize` renamed in 2.2.0); (4) a page tying a parameter/arity to a
  newer version gets an arity note in the cell (`ST_LineMerge` 1.1.0,
  directed arity 3.3; `ST_Expand` multi-axis arity 2.3); (5) when an
  archived manual documents the function under any identity form (old
  name, underscore variant) earlier than the manual-3.4 page's
  Availability claim, the oldest archive wins and the contradiction is
  noted (`ST_RemoveRepeatedPoints`: the page claims 2.2.0, the function
  is fully documented from manual-2.0).
  `ST_Length2DSpheroid` keeps the ‡ footnote (no dedicated manual page in
  any archived version; the binding is verified on PostGIS 3.3.4). Known
  correction: the catalog's first Since pass inherited the README
  asterisks and marked `ST_FrechetDistance` as ≥ 3.2, but the
  documentation establishes 2.4.0 (absent from manual-2.0, documented
  from manual-2.4, page states "Availability: 2.4.0") — the catalog
  follows the documentation. The verified per-function dataset —
  sql_name, Since cell, evidence/notes — lives at
  `openspec/changes/cleanup-function-surface/data/function-since.tsv`;
  the catalog gate embeds it inline so the check survives change
  archiving. The crate floor ("minimum supported PostGIS
  version 3.0") stays a preamble-level statement, not a per-function Since
  value; *Description* — one line per function taken from the official
  PostGIS 3.4 manual (fetched and curated; no invented behavior claims).
- **Coverage:** all **222** unique SQL names declared by the crate, each
  exactly once (285 Rust declarations — arity variants share their SQL
  name's row; the preamble note explains the suffixes as the README does
  today).
- **Consistency gate:**
  `openspec/changes/cleanup-function-surface/scripts/check_function_catalog.sh`
  — every unique `#[sql_name="…"]` value in `src/` appears exactly once as
  a Function link target; the row count equals the unique-SQL-name count;
  every Function link matches the manual-3.4 URL pattern except the ‡
  exception; the README carries no function links and links to
  `FUNCTIONS.md`.

## Risks / Trade-offs

- R1 touches performance-critical EWKB read code → mitigated by the criterion
  bench, alloc-budget tests, and EWKB parity tests; revertable per file.
- R5 must keep byte-pinned GeoJSON output → parity test gates it; generated
  code reviewed for identity before the ack lines are dropped.
- R3/R4 supersede the wave-2 self-contained-test decision → the alloc-budget
  tests themselves verify that measurement semantics did not change.
- `ST_MakePointM` arity surprise (3 args in 3.3, not 4) → pinned by an
  integration test before the ack/manifest tasks run.
- Manifest count drift → the script prints actual counts; the contract task
  verifies them against the tree before writing the expected values.