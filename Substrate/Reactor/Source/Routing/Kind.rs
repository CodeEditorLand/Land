//! # Reactor::Routing::Kind: request, notification, event or stream semantics

/// The observable interaction shape of a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {

	/// A caller awaits a result or error.
	Request,

	/// Fire-and-forget delivery where the caller does not await a result.
	Notification,

	/// A one-way broadcast to subscribers.
	Event,

	/// A request whose result is a stream of values.
	Stream,

	/// Shape not yet classified; conservative routing rules apply.
	Unknown,
}

impl Kind {

	/// Whether a policy may explicitly discard this shape.
	pub const fn may_discard(self) -> bool {
		matches!(self, Self::Notification | Self::Event)
	}

	/// Stable label for reports and diagnostics.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Request => "Request",

			Self::Notification => "Notification",

			Self::Event => "Event",

			Self::Stream => "Stream",

			Self::Unknown => "Unknown",
		}
	}
}
