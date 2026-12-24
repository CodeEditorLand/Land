//! # Lexical::Pipeline::Table::Reference: Reference

impl super::Struct {
	/// Render the lexicon reference table.
	pub fn Reference(&self) -> String {
		let mut Table = Hosted::Markdown::Table::Table::Struct::New(&[
			"ID",
			"Lexeme",
			"Parameter",
			"Composition",
		])
		.Align(&["---:", "---", "---", "---"]);

		for Each in &self.Shape {
			Table = Table.Row(&[
				Each.ID.to_string(),
				format!("`{}`", Each.Name),
				format!("`{}`", Each.Parameter.join(", ")),
				format!("`{}`", Each.Composition),
			]);
		}

		let mut Output = Hosted::Text::Builder::Struct::New();

		Output.Text(&Table.Text());

		Output.Text("\nAtom: ");

		Output.Text(
			&self
				.Atom
				.iter()
				.map(|Each| {
					match Each.Parameter.is_empty() {
						true => Each.Name.clone(),

						false => {
							format!(
								"{}({})",
								Each.Name,
								Each.Parameter.join(", ")
							)
						},
					}
				})
				.collect::<Vec<String>>()
				.join(", "),
		);

		Output.Line("");

		Output.Line("");

		Output.Line("Examples:");

		for Each in &self.Shape {
			Output.Line(&format!(
				"- `T!({}({}))`",
				Each.Name,
				Each.Parameter.join(", ")
			));
		}

		Output.Finish()
	}
}

use crate::Pipeline::Table::Atom::Struct as Atom;
use crate::Pipeline::Table::Shape::Struct as Shape;
use crate::Pipeline::Table::Struct as Table;
