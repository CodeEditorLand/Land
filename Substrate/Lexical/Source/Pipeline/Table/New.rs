//! # Lexical::Pipeline::Table::New: build one compiled lexicon table row

/// Builds one compiled lexicon table Container row from its typed parts with a
/// canonical identity and the `Lexical::Pipeline` origin.
pub fn Fn(
	Local:bool,

	Name:Option<String>,

	Atom:Vec<Atom>,

	Shape:Vec<Shape>,
) -> super::PipelineTable {

	let ID = format!(
		"table/{}/{}",

		if Local { "local" } else { "shared" },

		Name.clone().unwrap_or_else(|| String::from("lexeme"))
	);

	let mut Row = super::TableKind::Row_Of(
		ID,

		super::Body { Atom, Local, Name, Shape },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator:String::from("Lexical::Pipeline"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;

use crate::Pipeline::Table::{
	Atom::TableAtom as Atom,
	Shape::TableShapeRow as Shape,
};
