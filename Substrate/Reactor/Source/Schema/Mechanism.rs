//! # Reactor::Schema::Mechanism: transport or generation mechanism of a descriptor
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
//! - A mechanism names where the surface is declared, not how it is routed or
//!   which implementation serves it.

// How a descriptor's surface is declared or carried.
Carrier::Define_Closed_Enum!(
	Mechanism,
	VSCodeAPI,
	ChannelCall,
	ChannelEvent,
	ExtHostRPC,
	Command,
	Contribution,
	EffectClaim,
	Descriptor,
	Unknown
);

impl Mechanism {
	/// Stable label for reports and diagnostics.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::VSCodeAPI => "VSCodeAPI",

			Self::ChannelCall => "ChannelCall",

			Self::ChannelEvent => "ChannelEvent",

			Self::ExtHostRPC => "ExtHostRPC",

			Self::Command => "Command",

			Self::Contribution => "Contribution",

			Self::EffectClaim => "EffectClaim",

			Self::Descriptor => "Descriptor",

			Self::Unknown => "Unknown",
		}
	}

	/// Map a report label or Rest fact label to a mechanism.
	pub fn From_Label(Label: &str) -> Self {
		match Label {
			"VSCodeAPI" | "vscode-api" => Self::VSCodeAPI,

			"ChannelCall" | "channel-call" => Self::ChannelCall,

			"ChannelEvent" | "channel-event" => Self::ChannelEvent,

			"ExtHostRPC" | "ext-host-rpc" => Self::ExtHostRPC,

			"Command" | "command" => Self::Command,

			"Contribution" | "contribution" => Self::Contribution,

			"EffectClaim" | "effect-claim" | "effectClaims" => {
				Self::EffectClaim
			},

			"Descriptor" | "descriptor" => Self::Descriptor,

			_ => Self::Unknown,
		}
	}
}
