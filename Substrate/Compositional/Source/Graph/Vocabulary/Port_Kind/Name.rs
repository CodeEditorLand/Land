//! # Graph::Vocabulary::Port_Kind::Name: Port_Kind::Name

impl Port_Kind {
	/// The variant's declared literal.
	pub fn Name(&self) -> &'static str {
		match self {
			Self::Fact => "fact",

			Self::Token => "token",

			Self::Env => "env",

			Self::Path => "path",

			Self::Attribute => "attribute",

			Self::Error => "error",

			Self::Telemetry => "telemetry",
		}
	}
}

use super::VocabularyPort_Kind as Port_Kind;
