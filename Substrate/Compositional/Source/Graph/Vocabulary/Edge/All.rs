//! # Graph::Vocabulary::Edge::All: Edge::All

impl Edge {

	/// Every edge kind.
	pub fn All() -> [Self; 17] {
		[
			Edge::Requires,

			Edge::Provides,

			Edge::Binds,

			Edge::Activates,

			Edge::Guards,

			Edge::Protects,

			Edge::Uses,

			Edge::Subscribes,

			Edge::Emits,

			Edge::Derives,

			Edge::Evidences,

			Edge::Owns,

			Edge::Borrows,

			Edge::Selects,

			Edge::Includes,

			Edge::Excludes,

			Edge::Reconciles,
		]
	}
}

use super::Enum as Edge;
