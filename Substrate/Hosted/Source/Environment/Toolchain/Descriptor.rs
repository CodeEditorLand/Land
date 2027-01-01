//! # Hosted::Environment::Toolchain::Descriptor: one authored toolchain row
//!
//! ## Contract
//!
//! - `Descriptor`: one tool row: `Tool`, `Program`, `Alternates`, executable
//!   `Overrides`, `Version_Overrides`, `Probe_Arguments`, `Override_Arguments`,
//!   `Capability` and one-line `Docs`.
//! - `Capability::Version`: probe the program and parse its version line.
//! - `Capability::Presence`: only prove the executable exists.
//!
//! ## Limits
//!
//! - A row carries no required version; requirements live with the pinned
//!   manifest (`Maintain::Dependency::Toolchain`).

/// What a capability probe proves about one tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
	/// The executable exists and its version line can be read.
	Version,

	/// The executable exists; no version probe is run.
	Presence,
}

/// One authored toolchain descriptor row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descriptor {
	/// The tool this row describes.
	pub Tool: Tool,

	/// Default executable name.
	pub Program: &'static str,

	/// Alternate executable names tried after `Program`.
	pub Alternates: &'static [&'static str],

	/// Environment variables naming an executable (or MSVC installation root).
	pub Overrides: &'static [&'static str],

	/// Environment variables naming an observed version or channel.
	pub Version_Overrides: &'static [&'static str],

	/// Probe arguments for the default program.
	pub Probe_Arguments: &'static [&'static str],

	/// Probe arguments when an executable override is used.
	pub Override_Arguments: &'static [&'static str],

	/// What the probe proves.
	pub Capability: Capability,

	/// One-line documentation.
	pub Docs: &'static str,
}

use super::Tool::Tool;
