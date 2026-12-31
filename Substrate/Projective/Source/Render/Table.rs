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

/// Render one declared plan's table from its descriptor row.
pub fn Fn(
	Plan:&super::super::Tables::Plan::RenderPlanRow,

	Revision:&str,

	Rows:&[serde_json::Value],
) -> String {
	let Headers:Vec<&str> = Plan
		.Body
		.Columns
		.iter()
		.map(|Each| Each.Body.Header.as_str())
		.collect();

	let Table:Vec<Vec<super::Cell::Struct>> = Rows
		.iter()
		.map(|Row| {
			Plan.Body
				.Columns
				.iter()
				.map(|Each| super::Text::Fill::Fn(&Each.Body.Template, Row))
				.collect()
		})
		.collect();

	super::Render_Cells::Fn(
		&Plan.Body.Element,
		&Plan.Body.Title,
		Revision,
		&Headers,
		&Table,
	)
}
