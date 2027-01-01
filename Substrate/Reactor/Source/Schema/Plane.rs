//! # Reactor::Schema::Plane: source plane a schema descriptor belongs to
//!
//! ## Contract
//!
//! - `as_str` MUST return the stable PascalCase label used by reports.
//! - `From_Label` MUST accept that label or the kebab-case Rest fact label and
//!   map any unrecognised label to `Unknown`.
//! - `ALL` MUST list every variant in declaration order so summaries are
//!   deterministic.
//!
//! ## Limits
//!
//! - A plane is provenance metadata; it does not imply routing, availability or
//!   implementation ownership.

// The surface family a descriptor was compiled from.
Carrier::Define_Closed_Enum!(
	Plane,
	VSCodeAPI,
	RendererMain,
	RendererExtHost,
	ExtHostRPC,
	Wind,
	Contribution,
	State,
	Unknown
);

impl Plane {
	/// Stable label for reports and diagnostics.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::VSCodeAPI => "VSCodeAPI",

			Self::RendererMain => "RendererMain",

			Self::RendererExtHost => "RendererExtHost",

			Self::ExtHostRPC => "ExtHostRPC",

			Self::Wind => "Wind",

			Self::Contribution => "Contribution",

			Self::State => "State",

			Self::Unknown => "Unknown",
		}
	}

	/// Map a report label or Rest fact label to a plane.
	pub fn From_Label(Label: &str) -> Self {
		match Label {
			"VSCodeAPI" | "vscode-api" => Self::VSCodeAPI,

			"RendererMain" | "renderer-main" => Self::RendererMain,

			"RendererExtHost" | "renderer-ext-host" => Self::RendererExtHost,

			"ExtHostRPC" | "ext-host-rpc" => Self::ExtHostRPC,

			"Wind" | "wind" => Self::Wind,

			"Contribution" | "contribution" => Self::Contribution,

			"State" | "state" => Self::State,

			_ => Self::Unknown,
		}
	}
}
