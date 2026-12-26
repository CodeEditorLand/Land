//! # Reactor::Coverage::Decision: the route chosen for one method
//!
//! ## Contract
//!
//! - `Native` executes the in-process native implementation.
//! - `Alias(target)` normalizes the method onto another wire prefix named by
//!   `target`.
//! - `Generic` runs a generic safe proxy.
//! - `Delegate` hands the method to another runtime (for example an extension
//!   host).
//! - `DiscardAck` answers with a fast acknowledgement and performs no work.
//! - `Unavailable` answers with a structured unavailable result.
//! - `required_implementation` MUST return the default implementation id a
//!   route needs, or `None` for routes that need no implementation
//!   (`DiscardAck`, `Unavailable`).
//!
//! ## Limits
//!
//! - A decision carries no handler and no error text; it is a route label.

/// The route chosen for one method.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Decision {

	/// The in-process native implementation handles the method.
	Native,

	/// Normalize the method onto the wire prefix named by the target.
	Alias(&'static str),

	/// A generic safe proxy handles the method.
	Generic,

	/// Hand the method to another runtime (for example an extension host).
	Delegate,

	/// Answer with a fast acknowledgement and do no work.
	DiscardAck,

	/// Answer with a structured unavailable result.
	Unavailable,
}

impl Decision {

	/// The default implementation id this route needs, if any.
	pub fn required_implementation(&self) -> Option<&'static str> {
		match self {
			Self::Native => Some("native"),

			Self::Alias(_) => Some("alias"),

			Self::Generic => Some("generic"),

			Self::Delegate => Some("delegate"),

			Self::DiscardAck | Self::Unavailable => None,
		}
	}

	/// Whether the route needs no implementation and is always available.
	pub fn is_always_available(&self) -> bool {
		self.required_implementation().is_none()
	}

	/// Whether the route covers the method (everything except `Unavailable`).
	pub fn is_covered(&self) -> bool { !matches!(self, Self::Unavailable) }

	/// A stable label for logs, reports and error messages.
	pub fn as_str(&self) -> &'static str {
		match self {
			Self::Native => "Native",

			Self::Alias(_) => "Alias",

			Self::Generic => "Generic",

			Self::Delegate => "Delegate",

			Self::DiscardAck => "DiscardAck",

			Self::Unavailable => "Unavailable",
		}
	}

	/// The alias target prefix when this decision is `Alias`.
	pub fn alias_target(&self) -> Option<&'static str> {
		match self {
			Self::Alias(target) => Some(target),

			_ => None,
		}
	}
}
