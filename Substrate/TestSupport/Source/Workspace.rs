//! # TestSupport::Workspace: repository-root resolution for tests
//!
//! ## Contract
//!
//! - Declares `Root`: resolves the Land repository root above the caller
//!   manifest directory so per-target tests share one resolver instead of
//!   repeating `env!("CARGO_MANIFEST_DIR")` joins.
//!
//! ## Limits
//!
//! - Reads only ancestor workspace manifests; never writes.

pub mod Root;
