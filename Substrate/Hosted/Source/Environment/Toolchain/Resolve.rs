//! # Hosted::Environment::Toolchain::Resolve: resolve, probe and version one tool
//!
//! ## Contract
//!
//! - `Fn(Tool, Requirement) -> Resolution`: resolve the executable from an
//!   override or `PATH`, run the capability probe when the row is versioned,
//!   compare the observed version and collect typed diagnostics.
//! - `Probe(Tool)`: `Fn(Tool, Requirement::Any)`.
//! - `Version_Text(Tool) -> Option<String>`: the normalized host version, from
//!   `Version_Overrides` when set, else from the probe; `None` when the tool
//!   cannot be probed.
//! - `Version_Line(Tool) -> Option<String>`: the first probe line trimmed;
//!   `None` when the tool is absent, fails or prints nothing.
//! - `Program_Path(Tool)`/`Program(Tool)`/`Has(Tool)`: executable lookup only.
//! - `MUST` run probes through `Hosted::Process` with one total deadline.
//! - `MUST NOT` read the process environment directly; `Environment::Read` is
//!   the only raw reader.
//!
//! ## Limits
//!
//! - One probe per call; no cache.
//! - A probe timeout or non-zero exit is `Probe_Failed`, not an error return.

/// The one total deadline for a capability probe.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// Resolve one tool without a version requirement.
pub fn Probe(Tool: Tool) -> Resolution { Fn(Tool, Requirement::Any) }

/// Resolve one tool and check its required version.
pub fn Fn(Tool: Tool, Required: Requirement) -> Resolution {
	let Row = match Table::Find(Tool) {
		Some(Row) => Row,

		None => {
			return Resolution {
				Tool,

				Program: None,

				Source: Source::Unresolved,

				Version: None,

				Line: None,

				Required,

				Capability: Capability::Presence,

				Status: Status::Missing,

				Diagnostics: vec![Diagnostic::Missing(Tool, "?", &[])],
			};
		},
	};

	let (Found, mut Diagnostics) = Locate(Row);

	let (Program, Source) = match Found {
		Some((Program, Source)) => (Program, Source),

		None => {
			Diagnostics.push(Diagnostic::Missing(
				Tool,
				Row.Program,
				Row.Overrides,
			));

			return Resolution {
				Tool,

				Program: None,

				Source: Source::Unresolved,

				Version: None,

				Line: None,

				Required,

				Capability: Row.Capability,

				Status: Status::Missing,

				Diagnostics,
			};
		},
	};

	if Row.Capability == Capability::Presence {
		let Status = match Required {
			Requirement::Any => Status::Present,

			_ => {
				Diagnostics.push(Diagnostic::Version_Mismatch(
					Tool,
					"presence-only",
					Required,
				));

				Status::Version_Mismatch
			},
		};

		return Resolution {
			Tool,

			Program: Some(Program),

			Source,

			Version: None,

			Line: None,

			Required,

			Capability: Row.Capability,

			Status,

			Diagnostics,
		};
	}

	let Arguments = Probe_Arguments(Row, Source);

	let (Success, Stdout, Stderr) = match Run_Probe(&Program, Arguments) {
		Ok(Outcome) => Outcome,

		Err(Detail) => {
			Diagnostics.push(Diagnostic::Probe_Failed(
				Tool,
				&Program.display().to_string(),
				&Detail,
			));

			return Resolution {
				Tool,

				Program: Some(Program),

				Source,

				Version: None,

				Line: None,

				Required,

				Capability: Row.Capability,

				Status: Status::Probe_Failed,

				Diagnostics,
			};
		},
	};

	let Line = Stdout.lines().next().unwrap_or("").trim().to_string();

	if !Success || Line.is_empty() {
		let Detail = match Success {
			true => String::from("empty version output"),

			false => format!("non-zero exit; stderr: {}", Stderr.trim()),
		};

		Diagnostics.push(Diagnostic::Probe_Failed(
			Tool,
			&Program.display().to_string(),
			&Detail,
		));

		return Resolution {
			Tool,

			Program: Some(Program),

			Source,

			Version: None,

			Line: None,

			Required,

			Capability: Row.Capability,

			Status: Status::Probe_Failed,

			Diagnostics,
		};
	}

	let Observed = match Version::Parse(&Line) {
		Some(Parsed) => Parsed.Text(),

		None => Line.clone(),
	};

	let Status = match Required.Satisfies(&Observed) {
		true => Status::Present,

		false => {
			Diagnostics
				.push(Diagnostic::Version_Mismatch(Tool, &Observed, Required));

			Status::Version_Mismatch
		},
	};

	Resolution {
		Tool,

		Program: Some(Program),

		Source,

		Version: Some(Observed),

		Line: Some(Line),

		Required,

		Capability: Row.Capability,

		Status,

		Diagnostics,
	}
}

/// The normalized host version text for one tool.
pub fn Version_Text(Tool: Tool) -> Option<String> {
	let Row = Table::Find(Tool)?;

	for Name in Row.Version_Overrides {
		if let Some(Value) = Read::String(*Name) {
			let Normalized = Value.trim().trim_start_matches('v').to_string();

			if !Normalized.is_empty() {
				return Some(Normalized);
			}
		}
	}

	if Row.Capability == Capability::Presence {
		return None;
	}

	let (Found, _) = Locate(Row);

	let (Program, Source) = Found?;

	let Arguments = Probe_Arguments(Row, Source);

	let (Success, Stdout, _) = Run_Probe(&Program, Arguments).ok()?;

	if !Success {
		return None;
	}

	let Line = Stdout.lines().next()?.trim().to_string();

	if Line.is_empty() {
		return None;
	}

	Some(Version::Parse(&Line).map(|Each| Each.Text()).unwrap_or(Line))
}

/// The first trimmed line of one tool's version probe.
pub fn Version_Line(Tool: Tool) -> Option<String> {
	let Row = Table::Find(Tool)?;

	if Row.Capability == Capability::Presence {
		return None;
	}

	let (Found, _) = Locate(Row);

	let (Program, Source) = Found?;

	let Arguments = Probe_Arguments(Row, Source);

	let (Success, Stdout, _) = Run_Probe(&Program, Arguments).ok()?;

	if !Success {
		return None;
	}

	let Line = Stdout.lines().next()?.trim().to_string();

	match Line.is_empty() {
		true => None,

		false => Some(Line),
	}
}

/// The resolved executable path for one tool.
pub fn Program_Path(Tool: Tool) -> Option<PathBuf> {
	let Row = Table::Find(Tool)?;

	Locate(Row).0.map(|(Program, _)| Program)
}

/// The resolved executable spelling, else the row's default program.
pub fn Program(Tool: Tool) -> String {
	match Program_Path(Tool) {
		Some(Path) => Path.to_string_lossy().into_owned(),

		None => {
			match Table::Find(Tool) {
				Some(Row) => Row.Program.to_string(),

				None => String::new(),
			}
		},
	}
}

/// Whether one tool's executable resolves.
pub fn Has(Tool: Tool) -> bool { Program_Path(Tool).is_some() }

/// Locate one row's executable, collecting override diagnostics.
fn Locate(
	Row: &Descriptor,
) -> (Option<(PathBuf, Source)>, Vec<super::Diagnostic::Diagnostic>) {
	let mut Diagnostics = Vec::new();

	for Name in Row.Overrides {
		let Some(Value) = Read::String(*Name) else {
			continue;
		};

		let Value = Value.trim();

		if Value.is_empty() {
			continue;
		}

		match Search::Override(Row, Value) {
			Some(Program) => {
				return (Some((Program, Source::Override(Name))), Diagnostics);
			},

			None => {
				Diagnostics
					.push(Diagnostic::Override_Invalid(Row.Tool, *Name, Value));
			},
		}
	}

	for Candidate in
		std::iter::once(Row.Program).chain(Row.Alternates.iter().copied())
	{
		if let Some(Program) = Search::Path(Candidate) {
			return (Some((Program, Source::Search_Path)), Diagnostics);
		}
	}

	(None, Diagnostics)
}

/// The probe arguments appropriate to the executable source.
fn Probe_Arguments(
	Row: &Descriptor,

	Source: Source,
) -> &'static [&'static str] {
	match Source {
		Source::Override(_) => Row.Override_Arguments,

		_ => Row.Probe_Arguments,
	}
}

/// Run one bounded capability probe.
fn Run_Probe(
	Program: &Standard_Path,

	Arguments: &[&str],
) -> Result<(bool, String, String), String> {
	let Specification = Specification::New(Program.to_path_buf())
		.With_Arguments(Arguments.iter().copied())
		.With_Timeout(PROBE_TIMEOUT);

	let Cancel = Cancellation::New();

	let Outcome = Run::Block(&Specification, &Cancel)
		.map_err(|Cause| Cause.to_string())?;

	Ok((Outcome.Success, Outcome.Stdout.Text(), Outcome.Stderr.Text()))
}

use std::{
	path::{Path as Standard_Path, PathBuf},
	time::Duration,
};

use super::{
	super::Read,
	Descriptor::{Capability, Descriptor},
	Diagnostic,
	Requirement::Requirement,
	Resolution::{Resolution, Source, Status},
	Search,
	Table,
	Tool::Tool,
	Version::Version,
};
use crate::{
	Process::{Run, Specification::Specification},
	Time::Scope::Scope as Cancellation,
};
