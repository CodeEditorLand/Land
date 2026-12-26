//! # Reactor::Capability::Capability::As_Str: borrow the capability id
//!
//! ## Contract
//!
//! - `as_str(&self) -> &'static str` MUST return the wrapped id verbatim.
//!
//! ## Limits
//!
//! - The returned id lives for `'static`.

impl super::Capability {

	/// Return the wrapped capability id.
	pub const fn as_str(&self) -> &'static str { self.0 }
}
