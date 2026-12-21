# Proposal

## Why

The function surface has drifted from the PostGIS 3.3 baseline (the crate's
declared minimum):

- 16 names are legacy/deprecated aliases that never shipped in a release tag
  (`v3.1.1`): 13 undocumented `FromText`/`FromWKB` aliases, `ST_Area2D`
  (deprecated in PostGIS 1.3.4), `ST_SymmetricDifference` (deprecated legacy
  wrapper), and `ST_CleanGeometry` (documented nowhere). They add maintenance
  and doc surface without user value.
- 8 simple PostGIS 3.3 functions are missing (`ST_Expand`, `ST_Letters`,
  `ST_LineMerge`, `ST_MakePoint`, `ST_MakePointM`, `ST_MemSize`,
  `ST_OffsetCurve`, `ST_Summary`) — nothing blocks them (no SRF, no new SQL
  types, no json/cstring arguments).
- `src/function_macros.rs` is a ~4,900-line single file that is hard to
  maintain, and `.ripwire_quality_acks` carries ~58 acknowledgements that
  should be fixed at the root instead of acknowledged.

## What Changes

- **Remove** the 16 legacy/deprecated names (27 declaration lines) from the
  generator tables — no `#[deprecated]` markers (never released; owner
  decision). Canonical replacements are already implemented.
- **Add** the 8 missing functions (12 declarations: 11 group-macro + 1
  hand-written `G: GeoType` generic for `ST_Summary`) per the normative table
  in design D2, with stub → test → real-name TDD per group.
- **Document** `st_subdivide`'s set-returning semantics (PostGIS `setof
  geometry`; the declaration stays scalar because Diesel cannot express SRFs;
  the function was in `v3.1.1` so it stays).
- **Split** `src/function_macros.rs` into per-group modules
  (`src/function_macros/<group>.rs`) with the public API
  (`functions::`/`functions_nullable::`) byte-identical to the release tag.
- **Resolve** the ripwire quality ack clusters (shared EWKB fast-path helper,
  dispatch macro, shared test fixtures, GeoJSON visitor macro, sub-tables,
  parity/alloc-budget dedupe) — target: ack file left with comments only.
- **Documentation policy (D7)**: no comment in `src/` or `tests/` may
  reference change artifacts (design/proposal/spec/tasks) — the 93 existing
  references are rewritten as self-contained behavior documentation; every
  new declaration ships Rust Doc with an executable doc test (the established
  wave-2 pattern: description + `SQL:` + compile-only example that runs with
  `cargo test --doc`).
- **README**: remove the removed entries and the † footnote (this also
  removes the `ST_MPolyFromText`/`ST_MultiPolygonFromText` mis-links), add the
  new functions.
- **Manifest**: `check_api_manifest.sh` refresh (new path, scans the split
  layout, expected total 285, removed names absent, new names present).

## Capabilities

### New Capabilities

(none — all changes extend the existing `postgis-sql-functions` capability)

### Modified Capabilities

- `postgis-sql-functions`: removal of 16 legacy names from the normative
  tables; addition of 8 functions (new requirement "Bounding box functions"
  for `ST_Expand`; extensions to constructors, processing, accessors);
  `ST_MakePoint`/`ST_MakePointM` join the `Point` return-typing row;
  `st_subdivide` set-returning semantics documented; generator requirement
  updated for the module split; API manifest counts and script path updated;
  new "Source documentation policy" requirement (no artifact references in
  comments; executable Rust Doc for declarations).