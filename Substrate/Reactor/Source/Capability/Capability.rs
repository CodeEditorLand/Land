//! # Reactor::Capability::Capability: stable identifier for one logical capability
//!
//! ## Contract
//!
//! - `Capability::new(id)` MUST wrap a `'static` id without allocating.
//! - `as_str()` MUST return the wrapped id; `Display` MUST print it verbatim.
//! - Ordering and hashing MUST follow the id string so sorted sets and binary
//!   search are deterministic.
//!
//! ## Limits
//!
//! - IDs are caller-defined strings; the substrate assigns no meaning to them.
//! - Two capabilities are equal only when their ids are byte-identical.

#[path = "Capability/As_Str.rs"]
pub mod As_Str;

#[path = "Capability/New.rs"]
pub mod New;

/// A logical capability or feature identified by a stable `'static` id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Capability(&'static str);

impl std::fmt::Display for Capability {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter.write_str(self.0)
	}
}

impl From<&'static str> for Capability {
	fn from(id: &'static str) -> Self { Self::new(id) }
}
