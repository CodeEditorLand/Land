//! # Lexical::Declare::Block::Declaration::New: build one declaration row

/// Builds one declaration Container row from its typed parts with a canonical
/// identity and the `Lexical::Declare` origin.
pub fn Fn(
	Is_Atom:bool,

	Name:String,

	Parameter:Vec<String>,

	Body:crate::Declare::Block::Body::BlockBodyEnumType,
) -> super::BlockDeclaration {

	let ID = format!(
		"{}/{}",

		if Is_Atom { "atom" } else { "shape" },

		Name
	);

	let mut Row = super::DeclarationKind::Row_Of(
		ID,

		super::Body { Is_Atom, Name, Parameter, Body },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator:String::from("Lexical::Declare"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
