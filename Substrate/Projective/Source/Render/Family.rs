//! # Projective::Render::Family: render one family's rows
//!
//! ## Contract
//!
//! - `Fn(Element, Revision, Family, Rows) -> String` MUST render one family's
//!   rows as a table using the family's field list and title.
//!
//! ## Limits
//!
//! - Reads the family descriptor only; no store access.

/// Render one family's rows as a table using the family's field list and title.
pub fn Fn(
	Element:&str,

	Revision:&str,

	Family:&Descriptor,

	Rows:&[serde_json::Value],
) -> String {

	let Headers:Vec<&str> = Family.Field.to_vec();

	let Table:Vec<Vec<super::super::Cells::Cell::Enum>> = Rows
		.iter()
		.map(|Row| {
			Family
				.Field
				.iter()
				.map(|Field| super::super::Cells::Cell_Of::Fn(Row, Field))
				.collect()
		})
		.collect();

	super::super::Cells::Render_Cells::Fn(
		Element,

		Family.Title,

		Revision,

		&Headers,

		&Table,
	)
}

use Tabular::Record::Descriptor::Struct as Descriptor;
