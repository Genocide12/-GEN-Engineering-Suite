//! GenSolid's fix preset (`core::fixes()` in GenSolid's `crates/smlib/src/core.rs`): every
//! `UpstreamFixes` flag on. A fix that is broken is fixed or removed in solidcore, never held
//! off in GenSolid.
//!
//! Other crates' tests include this file by path (`#[path]`), each using part of it.
#![allow(dead_code)] // a test helper

use solidcore::kernel::UpstreamFixes;

/// Every `UpstreamFixes` flag on, as GenSolid runs.
pub fn gensolid_fixes() -> UpstreamFixes {
    UpstreamFixes::all()
}

/// The names of the flags [`gensolid_fixes`] turns on, sorted by name (as
/// `UpstreamFixes::NAMES`).
pub fn gensolid_fix_names() -> Vec<&'static str> {
    gensolid_fixes()
        .flags()
        .filter(|&(_, on)| on)
        .map(|(name, _)| name)
        .collect()
}
