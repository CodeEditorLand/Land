//! # Hosted::File::Reads::Canonical::Reserved: reserved DOS device names
//!
//! ## Contract
//!
//! - `Fn(<OsStr>) -> bool`: whether a component stem is a reserved DOS device
//!   name.
//!
//! ## Limits
//!
//! - Windows only.

/// Whether a component stem is a reserved DOS device name.
pub(super) fn Fn(Name: &std::ffi::OsStr) -> bool {
	const Names: [&str; 22] = [
		"AUX", "NUL", "PRN", "CON", "COM1", "COM2", "COM3", "COM4", "COM5",
		"COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5",
		"LPT6", "LPT7", "LPT8", "LPT9",
	];

	let Some(Text) = Name.to_str() else {
		return false;
	};

	// Windows reserves the name before the first dot, not only before the
	// last one: `CON.tar.gz` names the console device just like `CON`.
	let Stem = Text.split('.').next().unwrap_or(Text);

	let Trimmed = Stem.trim_end_matches([' ', '.']);

	Trimmed.len() <= 4
		&& Names.iter().any(|Each| Trimmed.eq_ignore_ascii_case(Each))
}
