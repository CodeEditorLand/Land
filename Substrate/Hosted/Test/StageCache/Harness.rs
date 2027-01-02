//! Hosted::Test::StageCache::Harness: shared fixtures and environment restore guard
//!
//! ## Contract
//!
//! - `EnvironmentRestore`: restore the observed environment value when the
//!   guard drops.
//! - `IdentityOf`: one `test-stage` identity in slot `slot` for the given
//!   generator, input and configuration.
//! - `ManagerOf`: one persistent stage-cache manager rooted at
//!   `<Root>/cache`.
//! - `MarkerOf`: one `Test.Stage` marker over the canonical output digest and
//!   output rows.
//! - `OutputAt`: one recorded output row for a path and digest.
//! - `Temporary`: one fresh `land-stage-cache` scratch directory keyed by
//!   name and counter.
//! - `ZeroGraceLimits`: zero capacity, no age or byte cap and zero temp
//!   grace.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Harness/EnvironmentRestore.rs"]
pub mod EnvironmentRestore;

#[path = "Harness/IdentityOf.rs"]
pub mod IdentityOf;

#[path = "Harness/ManagerOf.rs"]
pub mod ManagerOf;

#[path = "Harness/MarkerOf.rs"]
pub mod MarkerOf;

#[path = "Harness/OutputAt.rs"]
pub mod OutputAt;

#[path = "Harness/Temporary.rs"]
pub mod Temporary;

#[path = "Harness/ZeroGraceLimits.rs"]
pub mod ZeroGraceLimits;
