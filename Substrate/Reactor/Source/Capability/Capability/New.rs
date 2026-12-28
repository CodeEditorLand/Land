//! # Reactor::Capability::Capability::New: wrap a capability id
//!
//! ## Contract
//!
//! - `new(id) -> Self` MUST wrap `id` without allocating.
//!
//! ## Limits
//!
//! - The id is not validated; any `'static` string is accepted.

impl super::Capability {

	/// Wrap a stable capability id.
	pub const fn new(id:&'static str) -> Self { Self(id) }
}
