//! # Projective::Render::Table: render one declared plan's table
//!
//! ## Contract
//!
//! - `Fn(Plan, Revision, Rows) -> String` MUST fill each column template from
//!   the row through `Text::Fill::Fn` and render through `Render_Cells::Fn`.
//!
//! ## Limits
//!
//! - Headers come from the plan's column headers; the title from the plan.

/// Render one declared family's table from its descriptor: headers are the
/// family's field names and the title is the family's `Title`.
pub fn Fn(
	Plan:&super::super::Tables::Plan::Struct,

	Revision:&str,

	Rows:&[serde_json::Value],
) -> String {

	let Headers:Vec<&str> =
		Plan.Columns.iter().map(|Each| Each.Header).collect();

	let Table:Vec<Vec<super::Cell::Enum>> = Rows
		.iter()
		.map(|Row| {
			Plan.Columns
				.iter()
				.map(|Each| super::Text::Fill::Fn(Each.Template, Row))
				.collect()
		})
		.collect();

	super::Render_Cells::Fn(
		Plan.Element,

		Plan.Title,

		Revision,

		&Headers,

		&Table,
	)
}
