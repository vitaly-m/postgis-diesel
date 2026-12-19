//! Deterministic geometry fixtures for the benches: a re-export of the
//! shared fixture module, the same physical file the allocation-budget
//! tests include via `#[path]` — fixture construction exists exactly once.
#[path = "../../tests/fixtures/mod.rs"]
mod fixtures;

pub use fixtures::*;
