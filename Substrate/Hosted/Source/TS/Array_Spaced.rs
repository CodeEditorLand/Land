//! # Hosted::TS::Array_Spaced: renders a multi-line array literal with blank lines between entries
//!
//! ## Contract
//!
//! - `Fn(<Items>) -> String`: renders a multi-line array literal with blank
//!   lines between entries.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a multi-line array literal with blank lines between entries.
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

	format!("[\n{}\n\n]", Entries.join("\n\n"))
}
