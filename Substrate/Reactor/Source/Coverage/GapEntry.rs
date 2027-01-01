//! # Reactor::Coverage::GapEntry: one retained gap method with its count and route
//!
//! ## Contract
//!
//! - `method` MUST be the unhandled or unavailable method name.
//! - `route` MUST be the decision that failed to cover it.
//! - `reason` MUST be the static reason reported by the classification.
//! - `count` MUST be the number of times the method was recorded while it
//!   remained in the bounded window (at least one).
//!
//! ## Limits
//!
//! - Entries are snapshots; mutating one does not change the `GapRing`.

/// One retained gap method with its route, reason and repeat count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GapEntry {
	/// The unhandled or unavailable method name.
	pub method: String,

	/// The route that failed to cover the method.
	pub route: Decision,

	/// Why the classification produced that route.
	pub reason: &'static str,

	/// Times the method was recorded while retained.
	pub count: u64,
}

impl GapEntry {
	/// Build a gap entry snapshot.
	pub fn new(
		method: &str,

		route: Decision,

		reason: &'static str,

		count: u64,
	) -> Self {
		Self { method: method.to_string(), route, reason, count }
	}

	/// The unhandled or unavailable method name.
	pub fn method(&self) -> &str { &self.method }

	/// The route that failed to cover the method.
	pub fn route(&self) -> Decision { self.route }

	/// Why the classification produced that route.
	pub fn reason(&self) -> &'static str { self.reason }

	/// Times the method was recorded while retained.
	pub fn count(&self) -> u64 { self.count }
}

use super::Decision;
