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

/// Render one family's rows as a table using the canonical Ontology TypeDescriptor projection.
pub fn Fn(
	Element:&str,

	Revision:&str,

	Family:&Descriptor,

	Rows:&[serde_json::Value],
) -> String {
	let Names = Family.Field();

	let Headers:Vec<&str> = Names.iter().map(|Each| Each.as_str()).collect();

	let Table:Vec<Vec<super::super::Cells::Cell::Struct>> = Rows
		.iter()
		.map(|Row| {
			Headers
				.iter()
				.map(|Field| super::super::Cells::Cell_Of::Fn(Row, Field))
				.collect()
		})
		.collect();

	super::super::Cells::Render_Cells::Fn(
		Element,
		&Family.Title(),
		Revision,
		&Headers,
		&Table,
	)
}

use Tabular::Record::Descriptor::RecordDescriptor as Descriptor;
