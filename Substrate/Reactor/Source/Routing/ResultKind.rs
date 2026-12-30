//! # Reactor::Routing::ResultKind: outcome category recorded for a route

/// What happened when a selected route ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultKind {

	/// The operation completed normally.
	Delivered,

	/// The operation completed through a declared reduced path.
	Degraded,

	/// The operation failed.
	Failed,

	/// No route could be selected.
	Gap,
}

impl ResultKind {

	/// Stable label for reports and diagnostics.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Delivered => "Delivered",

			Self::Degraded => "Degraded",

			Self::Failed => "Failed",

			Self::Gap => "Gap",
		}
	}
}
