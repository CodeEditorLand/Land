//! # Syntactic::Summary::Type::New: New

/// Builds one source-file summary Container row from its typed parts with a
/// content-addressed identity and the canonical `Syntactic::Summary` origin.
pub fn Fn(
	Language:&str,

	Items:Vec<Item>,

	Imports:Vec<String>,

	Bytes:usize,
) -> super::SyntacticSummaryRow {

	let Item_Text = Items
		.iter()
		.map(|Each| format!("{}:{}", Each.Body.Kind, Each.Body.Name))
		.collect::<Vec<_>>()
		.join(",");

	let Text = format!("{Language}:{Bytes}:{Item_Text}:{}", Imports.join(","));

	let Digest = Hosted::Digest::Bytes::Fn(Text.as_bytes());

	let Body = super::Body {
		Language:Language.to_string(),

		Items,

		Imports,

		Bytes,
	};

	let mut Row = super::SummaryKind::Row_Of(format!("summary/{Digest}"), Body);

	Row.Origin = ::Carrier::OriginFields {
		Generator:String::from("Syntactic::Summary"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;

use crate::Summary::Item::SummaryItemRow as Item;
