//! # Hosted::TS::Object: renders an object literal whose members are indented and comma-terminated
//!
//! ## Contract
//!
//! - `Fn(<Members>) -> String`: renders an object literal whose members are
//!   indented and comma-terminated.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an object literal whose members are indented and comma-terminated.
pub fn Fn(Members:&[String]) -> String {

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

	format!("{{\n{}\n}}", Entries.join("\n"))
}
