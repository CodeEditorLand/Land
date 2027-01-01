//! # Composite::Structure::Level::Level::All: Level::All

impl Level {

	/// Every level, outer to inner.
	pub fn All() -> [Self; 5] {
		[
			Level::Products,

			Level::Application,

			Level::Orchestration,

			Level::Assemblies,

			Level::Composite,
		]
	}
}

use super::LevelLevelEnum as Level;

use crate::Vocabulary::Predicate::Compose::All::ComposeAll as All;
