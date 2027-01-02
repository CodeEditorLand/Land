//! Hosted::Test::StageCache::Sweep: object and manifest sweeps
//!
//! ## Contract
//!
//! - `SweepObjectsRemovesOnlyOldUnreferencedCanonicalAndTempFiles`:
//!   `Sweep_Objects` keeps referenced and young objects, removes old
//!   unreferenced objects and stale atomic-write temp files, and leaves
//!   non-canonical names untouched.
//! - `SweepTreesRemovesOnlyOldUnreferencedManifests`: `Sweep_Trees` keeps
//!   referenced and young manifests, removes old unreferenced manifests and
//!   stale temp files, and leaves non-canonical names untouched.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Sweep/SweepObjectsRemovesOnlyOldUnreferencedCanonicalAndTempFiles.rs"]
pub mod SweepObjectsRemovesOnlyOldUnreferencedCanonicalAndTempFiles;

#[path = "Sweep/SweepTreesRemovesOnlyOldUnreferencedManifests.rs"]
pub mod SweepTreesRemovesOnlyOldUnreferencedManifests;
