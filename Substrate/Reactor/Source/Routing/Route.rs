//! # Reactor::Routing::Route: execution layer selected for a surface

/// The execution layer that serves a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Route {

	/// An in-process native reactor or proactor implementation.
	Native,

	/// Normalize the surface onto another wire prefix.
	Alias(&'static str),

	/// A generic registry-backed proxy.
	Generic,

	/// Delegate to another runtime, typically the extension host.
	Delegate,

	/// The pre-existing dispatcher path.
	Legacy,

	/// Acknowledge without doing work; only valid for declared notifications
	/// and events.
	DiscardAck,

	/// No implementation can serve the surface.
	Unavailable,
}

impl Route {

	/// Stable label for reports and diagnostics.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Native => "Native",

			Self::Alias(_) => "Alias",

			Self::Generic => "Generic",

			Self::Delegate => "Delegate",

			Self::Legacy => "Legacy",

			Self::DiscardAck => "DiscardAck",

			Self::Unavailable => "Unavailable",
		}
	}

	/// Whether this route is a structured gap rather than an implementation.
	pub const fn is_unavailable(self) -> bool {
		matches!(self, Self::Unavailable)
	}

	/// Whether this route performs no work.
	pub const fn is_discard(self) -> bool { matches!(self, Self::DiscardAck) }
}

impl From<crate::Coverage::Decision> for Route {

	fn from(decision:crate::Coverage::Decision) -> Self {
		match decision {
			crate::Coverage::Decision::Native => Self::Native,

			crate::Coverage::Decision::Alias(target) => Self::Alias(target),

			crate::Coverage::Decision::Generic => Self::Generic,

			crate::Coverage::Decision::Delegate => Self::Delegate,

			crate::Coverage::Decision::DiscardAck => Self::DiscardAck,

			crate::Coverage::Decision::Unavailable => Self::Unavailable,
		}
	}
}
