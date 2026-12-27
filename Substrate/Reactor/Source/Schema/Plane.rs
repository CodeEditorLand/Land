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

/// The surface family a descriptor was compiled from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Plane {
	/// The embedded `vscode.d.ts` API surface.
	VSCodeAPI,

	/// Main-thread renderer surfaces.
	RendererMain,

	/// Extension-host renderer surfaces.
	RendererExtHost,

	/// Extension-host RPC surfaces.
	ExtHostRPC,

	/// Wind IPC command surfaces.
	Wind,

	/// Contribution metadata surfaces.
	Contribution,

	/// State-family surfaces.
	State,

	/// Provenance not classified by any fact source.
	Unknown,
}

impl Plane {
	/// Every plane in declaration order.
	pub const ALL:[Plane; 8] = [
		Self::VSCodeAPI,
		Self::RendererMain,
		Self::RendererExtHost,
		Self::ExtHostRPC,
		Self::Wind,
		Self::Contribution,
		Self::State,
		Self::Unknown,
	];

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
	pub fn From_Label(Label:&str) -> Self {
		match Label {
			"VSCodeAPI" | "VscodeApi" | "vscode-api" => Self::VSCodeAPI,

			"RendererMain" | "renderer-main" => Self::RendererMain,

			"RendererExtHost" | "renderer-ext-host" => Self::RendererExtHost,

			"ExtHostRPC" | "ExtHostRpc" | "ext-host-rpc" => Self::ExtHostRPC,

			"Wind" | "wind" => Self::Wind,

			"Contribution" | "contribution" => Self::Contribution,

			"State" | "state" => Self::State,

			_ => Self::Unknown,
		}
	}
}
