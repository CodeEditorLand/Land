//! # Hosted::Environment::Toolchain::Resolution: one tool resolution result
//!
//! ## Contract
//!
//! - `Source`: where the executable came from: an override variable, the search
//!   path or unresolved.
//! - `Status`: present (requirement satisfied), missing executable, failed
//!   probe or version mismatch.
//! - `Resolution`: the tool, program path, source, normalized version, probe
//!   line, required version, capability kind, status and diagnostics.
//! - `Satisfied`/`Summary`: one predicate and one stable summary line.
//!
//! ## Limits
//!
//! - A result is a point-in-time probe; it is not cached.

/// Where a resolved executable came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {

	/// An environment override variable named the path.
	Override(&'static str),

	/// The executable was found on `PATH`.
	Search_Path,

	/// No executable was found.
	Unresolved,
}

impl Source {

	/// Stable lowercase source word.
	pub fn As_Str(self) -> &'static str {
		match self {
			Source::Override(_) => "override",

			Source::Search_Path => "search-path",

			Source::Unresolved => "unresolved",
		}
	}
}

/// The outcome of one tool resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {

	/// The executable exists and the requirement is satisfied.
	Present,

	/// No executable was found.
	Missing,

	/// The executable exists but its capability probe failed.
	Probe_Failed,

	/// The observed version does not satisfy the requirement.
	Version_Mismatch,
}

impl Status {

	/// Stable lowercase status word.
	pub fn As_Str(self) -> &'static str {
		match self {
			Status::Present => "present",

			Status::Missing => "missing",

			Status::Probe_Failed => "probe-failed",

			Status::Version_Mismatch => "version-mismatch",
		}
	}
}

/// One complete tool resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution {

	/// The resolved tool.
	pub Tool:Tool,

	/// The resolved executable path, when found.
	pub Program:Option<PathBuf>,

	/// Where the executable came from.
	pub Source:Source,

	/// The normalized observed version, when probed or overridden.
	pub Version:Option<String>,

	/// The first probe line trimmed, when probed.
	pub Line:Option<String>,

	/// The required version this resolution checked.
	pub Required:Requirement,

	/// The capability kind of the tool row.
	pub Capability:Capability,

	/// The resolution outcome.
	pub Status:Status,

	/// Every diagnostic produced while resolving.
	pub Diagnostics:Vec<Diagnostic>,
}

impl Resolution {

	/// Whether the tool is present and satisfies its requirement.
	pub fn Satisfied(&self) -> bool { self.Status == Status::Present }

	/// One stable summary line for logs and reports.
	pub fn Summary(&self) -> String {
		let Program = match &self.Program {
			Some(Path) => Path.display().to_string(),

			None => String::from("-"),
		};

		let Version = self.Version.as_deref().unwrap_or("-");

		format!(
			"tool={} status={} source={} version={} required={} program={}",

			self.Tool.As_Str(),

			self.Status.As_Str(),

			self.Source.As_Str(),

			Version,

			self.Required.Text(),

			Program
		)
	}
}

use std::path::PathBuf;

use super::{
	Descriptor::Capability,
	Diagnostic::Diagnostic,
	Requirement::Requirement,
	Tool::Tool,
};
