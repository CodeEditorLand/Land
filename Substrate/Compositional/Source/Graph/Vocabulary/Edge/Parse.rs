//! # Graph::Vocabulary::Edge::Parse: Edge::Parse

impl Edge {
	/// Parse the variant from its declared literal.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"requires" => Some(Self::Requires),

			"provides" => Some(Self::Provides),

			"binds" => Some(Self::Binds),

			"activates" => Some(Self::Activates),

			"guards" => Some(Self::Guards),

			"protects" => Some(Self::Protects),

			"uses" => Some(Self::Uses),

			"subscribes" => Some(Self::Subscribes),

			"emits" => Some(Self::Emits),

			"derives" => Some(Self::Derives),

			"evidences" => Some(Self::Evidences),

			"owns" => Some(Self::Owns),

			"borrows" => Some(Self::Borrows),

			"selects" => Some(Self::Selects),

			"includes" => Some(Self::Includes),

			"excludes" => Some(Self::Excludes),

			"reconciles" => Some(Self::Reconciles),

			_ => None,
		}
	}
}

use super::VocabularyEdge as Edge;
