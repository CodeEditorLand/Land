//! # Reactor::Capability::Coverage::Is_Complete: full native coverage query
//!
//! ## Contract
//!
//! - `is_complete() -> bool` MUST return `true` exactly when `missing == 0`.
//!
//! ## Limits
//!
//! - A complete plan only means every planned capability was available; it says
//!   nothing about capabilities that were never required.

impl super::Coverage {
	/// Return whether every planned requirement resolved to `Route::Native`.
	pub fn is_complete(&self) -> bool {
		self.missing == Carrier::ContainerCount::Zero()
	}
}
