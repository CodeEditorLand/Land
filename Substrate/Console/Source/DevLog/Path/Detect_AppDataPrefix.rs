//! # DevLog::Path::Detect_AppDataPrefix: detect the app-data prefix once
//!
//! ## Contract
//!
//! - `Fn() -> Option<String>`: scans the platform app-data base directory for a
//!   `land.editor.*mountain*` entry and returns its full path, or `None`.
//! - `In(<Base>) -> Option<String>`: the same scan of one explicit base
//!   directory, sorted by entry name so the choice is deterministic.
//! - `MUST` use `$HOME/Library/Application Support` on macOS, `%APPDATA%` on
//!   Windows, and `$XDG_DATA_HOME` (falling back to `$HOME/.local/share`) on
//!   other Unix systems.
//!
//! ## Limits
//!
//! - The base directory is read once per process by `AppDataPrefix::Fn`.
//! - A base directory that cannot be read is skipped.

pub(in crate::DevLog) fn Fn() -> Option<String> {
	for Base in Bases() {
		if let Some(Found) = In(&Base) {
			return Some(Found);
		}
	}

	None
}

/// Scan one explicit app-data base directory for the Mountain entry.
pub(crate) fn In(Base: &str) -> Option<String> {
	let Entries = std::fs::read_dir(Base).ok()?;

	let mut Names: Vec<String> = Entries
		.flatten()
		.filter_map(|Entry| {
			let Name = Entry.file_name().to_string_lossy().to_string();

			(Name.starts_with("land.editor.") && Name.contains("mountain"))
				.then_some(Name)
		})
		.collect();

	Names.sort();

	Names.first().map(|Name| {
		std::path::Path::new(Base).join(Name).to_string_lossy().into_owned()
	})
}

fn Bases() -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	#[cfg(target_os = "macos")]
	{
		if let Some(Home) = Hosted::Environment::Typed::ReadHomeDirectory() {
			Out.push(format!("{Home}/Library/Application Support"));
		}
	}

	#[cfg(windows)]
	{
		if let Some(Base) = Hosted::Environment::Typed::ReadAppDataDirectory() {
			if !Base.is_empty() {
				Out.push(Base);
			}
		}
	}

	#[cfg(all(unix, not(target_os = "macos")))]
	{
		if let Some(Base) = Hosted::Environment::Typed::ReadXDGDataHome() {
			if !Base.is_empty() {
				Out.push(Base);
			}
		}

		if let Some(Home) = Hosted::Environment::Typed::ReadHomeDirectory() {
			Out.push(format!("{Home}/.local/share"));
		}
	}

	Out
}
