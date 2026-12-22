//! # Hosted::TS::Array: renders a multi-line array literal whose entries are comma-terminated
//!
//! ## Contract
//!
//! - `Fn(<Items>) -> String`: renders a multi-line array literal whose entries
//!   are comma-terminated.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a multi-line array literal whose entries are comma-terminated.
pub fn Fn(Items:&[String]) -> String {

	if Items.is_empty() {
		return "[]".to_string();
	}

	let Entries:Vec<String> = Items
		.iter()
		.map(|Item| {
			let Indented = super::Indent::Fn(Item, 1);

			let mut Lines:Vec<String> =
				Indented.lines().map(|Each| Each.to_string()).collect();

			if let Some(Last) = Lines.last_mut() {
				Last.push(',');
			}

			Lines.join("\n")
		})
		.collect();

	format!("[\n{}\n]", Entries.join("\n"))
}
