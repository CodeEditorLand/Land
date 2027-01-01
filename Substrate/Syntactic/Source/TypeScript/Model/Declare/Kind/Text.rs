//! # Syntactic::TypeScript::Model::Declare::Kind::Text: Text

impl super::DeclareKindEnum {

	/// The canonical spelling used in collision messages.
	pub fn Text(&self) -> &'static str {
		match self {
			Kind::Interface => "interface",

			Kind::TypeAlias => "type alias",

			Kind::Enum => "enum",

			Kind::Const => "const",

			Kind::Object => "const object",

			Kind::Array => "const array",

			Kind::Type => "type",

			Kind::Diagram => "diagram",

			Kind::Declare => "declare var",

			Kind::Other => "declaration",
		}
	}
}

use crate::TypeScript::Model::Declare::Kind::DeclareKindEnum as Kind;
