//! # Projective::Render::Render: render one projection
//!
//! ## Contract
//!
//! - `Fn(Element, Title, Revision, Headers, Rows) -> String` MUST render one
//!   projection: a header, a Markdown table, and a content digest.
//!
//! ## Limits
//!
//! - Plain string rows; typed cells go through `Render_Cells::Fn`.

/// Render one projection: a header, a Markdown table, and a content digest.
pub fn Fn(
	Element:&str,

	Title:&str,

	Revision:&str,

	Headers:&[&str],

	Rows:&[Vec<String>],
) -> String {

	let Cells:Vec<Vec<super::super::Cells::Cell::Enum>> = Rows
		.iter()
		.map(|Row| {
			Row.iter()
				.cloned()
				.map(super::super::Cells::Cell::Enum::Auto)
				.collect()
		})
		.collect();

	super::super::Cells::Render_Cells::Fn(
		Element, Title, Revision, Headers, &Cells,
	)
}
