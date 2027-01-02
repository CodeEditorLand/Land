//! # Hosted::Watch::Event: one watch change
//!
//! ## Contract
//!
//! - `Struct`: `Path` and `Kind`; ordered by `Path` then `Kind` so ready
//!   batches are deterministic.
//!
//! ## Limits
//!
//! - Carries no timestamp or backend token; the coalescer reads the injected
//!   clock uptime separately.

use std::path::PathBuf;

use super::Kind::Kind;

/// One filesystem change delivered to a watch session.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Event {
	/// The changed path.
	pub Path: PathBuf,

	/// What happened to the path.
	pub Kind: Kind,
}
