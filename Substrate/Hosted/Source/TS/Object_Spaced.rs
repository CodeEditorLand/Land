//! # Hosted::TS::Object_Spaced: renders an object literal whose members are indented, comma-terminated and separated by blank lines
//!
//! ## Contract
//!
//! - `Fn(<Members>) -> String`: renders an object literal whose members are
//!   indented, comma-terminated and separated by blank lines.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an object literal whose members are indented, comma-terminated
/// and separated by blank lines.
pub fn Fn(Members:&[String]) -> String {

	if Members.is_empty() {
		return "{\n}".to_string();
	}

	let Entries:Vec<String> = Members
		.iter()
		.map(|Member| {
			let Indented = super::Indent::Fn(Member, 1);

			let mut Lines:Vec<String> =
				Indented.lines().map(|Each| Each.to_string()).collect();

			if let Some(Last) = Lines.last_mut() {
				Last.push(',');
			}

			Lines.join("\n")
		})
		.collect();

	format!("{{\n{}\n\n}}", Entries.join("\n\n"))
}
