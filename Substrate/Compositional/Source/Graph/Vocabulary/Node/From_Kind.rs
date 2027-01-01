//! # Graph::Vocabulary::Node::From_Kind: Node::From_Kind

/// Build one node row from its kind literal and name.
pub fn Fn(Kind: &str, Name: &str) -> Option<super::Struct> {
	let Class = super::VocabularyNodeKind::From_Str(Kind)?;

	let Key = format!("{}:{Name}", Class.As_Str());

	let mut Row = super::NodeKind::Row_Of(
		Key,
		super::Body { Kind: Class, Name: Name.to_string() },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Compositional::Graph::Vocabulary::Node"),
		..Default::default()
	};

	Some(Row)
}

use ::Carrier::ContainerRow;
