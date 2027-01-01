//! # Composite::Structure::Level::Level::Depth: Level::Depth

impl Level {

	/// Distance from the pure layer (Composite = 0).
	pub fn Depth(self) -> u8 {
		match self {
			Level::Composite => 0,

			Level::Assemblies => 1,

			Level::Orchestration => 2,

			Level::Application => 3,

			Level::Products => 4,
		}
	}
}

use super::LevelLevelEnum as Level;
