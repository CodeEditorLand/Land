//! # Lexical::Declare::Block::New: build one declaration block row

/// Builds one declaration block Container row from its typed parts with a
/// canonical identity and the `Lexical::Declare` origin.
pub fn Fn(
	Local:bool,

	Name:Option<String>,

	Entry:Vec<Declaration>,
) -> super::DeclareBlock {

	let ID = format!(
		"block/{}/{}",

		if Local { "local" } else { "shared" },

		Name.clone().unwrap_or_else(|| String::from("lexeme"))
	);

	let mut Row = super::BlockKind::Row_Of(
		ID,

		super::DeclareBlockBody { Entry, Local, Name },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator:String::from("Lexical::Declare"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;

use crate::Declare::Block::Declaration::BlockDeclaration as Declaration;
