//! # Graph::Vocabulary::Port_Kind::Parse: Port_Kind::Parse

impl Port_Kind {
	/// Parse the variant from its declared literal.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"fact" => Some(Self::Fact),

			"token" => Some(Self::Token),

			"env" => Some(Self::Env),

			"path" => Some(Self::Path),

			"attribute" => Some(Self::Attribute),

			"error" => Some(Self::Error),

			"telemetry" => Some(Self::Telemetry),

			_ => None,
		}
	}
}

use super::VocabularyPort_Kind as Port_Kind;
