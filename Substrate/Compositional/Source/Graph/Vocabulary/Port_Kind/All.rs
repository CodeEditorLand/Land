//! # Graph::Vocabulary::Port_Kind::All: Port_Kind::All

impl Port_Kind {
	/// Every kind.
	pub fn All() -> [Self; 7] {
		[
			Port_Kind::Fact,
			Port_Kind::Token,
			Port_Kind::Env,
			Port_Kind::Path,
			Port_Kind::Attribute,
			Port_Kind::Error,
			Port_Kind::Telemetry,
		]
	}
}

use super::VocabularyPort_Kind as Port_Kind;
