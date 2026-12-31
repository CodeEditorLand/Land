//! # Graph::Vocabulary::Edge::Name: Edge::Name

impl Edge {
	/// The variant's declared literal.
	pub fn Name(&self) -> &'static str {
		match self {
			Self::Requires => "requires",

			Self::Provides => "provides",

			Self::Binds => "binds",

			Self::Activates => "activates",

			Self::Guards => "guards",

			Self::Protects => "protects",

			Self::Uses => "uses",

			Self::Subscribes => "subscribes",

			Self::Emits => "emits",

			Self::Derives => "derives",

			Self::Evidences => "evidences",

			Self::Owns => "owns",

			Self::Borrows => "borrows",

			Self::Selects => "selects",

			Self::Includes => "includes",

			Self::Excludes => "excludes",

			Self::Reconciles => "reconciles",
		}
	}
}

use super::VocabularyEdge as Edge;
