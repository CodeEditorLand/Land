//! # Reactor::Capability::CapabilitySet::New: empty available set
//!
//! ## Contract
//!
//! - `new() -> Self` MUST return an empty set.
//!
//! ## Limits
//!
//! - An empty set means no capability is available; every requirement then
//!   resolves through its declared fallback.

impl super::CapabilitySet {
	/// Build an empty capability set.
	pub const fn new() -> Self { Self { ids: Vec::new() } }
}
