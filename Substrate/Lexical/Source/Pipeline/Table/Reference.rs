//! # Lexical::Pipeline::Table::Reference: Reference

/// Render the lexicon reference table.
pub fn Fn(Table:&super::PipelineTable) -> String {

	let mut Rows = Hosted::Markdown::Table::Table::TableTableRow::New(&[
		"ID",

		"Lexeme",

		"Parameter",

		"Composition",
	])
	.Align(&["---:", "---", "---", "---"]);

	for Each in &Table.Body.Shape {
		Rows = Rows.Row(&[
			Each.ID.to_string(),

			format!("`{}`", Each.Name),

			format!("`{}`", Each.Parameter.join(", ")),

			format!("`{}`", Each.Composition),
		]);
	}

	let mut Output = Hosted::Text::Builder::TextBuilderRow::New();

	Output.Text(&Rows.Text());

	Output.Text("\nAtom: ");

	Output.Text(
		&Table
			.Body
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

	for Each in &Table.Body.Shape {
		Output.Line(&format!(
			"- `T!({}({}))`",

			Each.Name,

			Each.Parameter.join(", ")
		));
	}

	Output.Finish()
}

use crate::Pipeline::Table::{
	Atom::TableAtom as Atom,
	Shape::TableShapeRow as Shape,
};
