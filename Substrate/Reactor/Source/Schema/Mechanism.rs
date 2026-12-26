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

/// How a descriptor's surface is declared or carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mechanism {

	/// A `vscode.d.ts` API method or member.
	VscodeApi,

	/// A request/response channel call.
	ChannelCall,

	/// A one-way channel event.
	ChannelEvent,

	/// An extension-host RPC method, handler or gap row.
	ExtHostRpc,

	/// A registered command surface.
	Command,

	/// A contribution point surface.
	Contribution,

	/// An effect claim from the Rest fact table.
	EffectClaim,

	/// A runtime command descriptor.
	Descriptor,

	/// Mechanism not classified by any fact source.
	Unknown,
}

impl Mechanism {

	/// Every mechanism in declaration order.
	pub const ALL:[Mechanism; 9] = [
		Self::VscodeApi,

		Self::ChannelCall,

		Self::ChannelEvent,

		Self::ExtHostRpc,

		Self::Command,

		Self::Contribution,

		Self::EffectClaim,

		Self::Descriptor,

		Self::Unknown,
	];

	/// Stable label for reports and diagnostics.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::VscodeApi => "VscodeApi",

			Self::ChannelCall => "ChannelCall",

			Self::ChannelEvent => "ChannelEvent",

			Self::ExtHostRpc => "ExtHostRpc",

			Self::Command => "Command",

			Self::Contribution => "Contribution",

			Self::EffectClaim => "EffectClaim",

			Self::Descriptor => "Descriptor",

			Self::Unknown => "Unknown",
		}
	}

	/// Map a report label or Rest fact label to a mechanism.
	pub fn From_Label(Label:&str) -> Self {
		match Label {
			"VscodeApi" | "vscode-api" => Self::VscodeApi,

			"ChannelCall" | "channel-call" => Self::ChannelCall,

			"ChannelEvent" | "channel-event" => Self::ChannelEvent,

			"ExtHostRpc" | "ext-host-rpc" => Self::ExtHostRpc,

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
