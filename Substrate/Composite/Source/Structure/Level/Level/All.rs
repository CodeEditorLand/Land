//! # Composite::Structure::Level::Level::All: Level::All

impl Level {
	/// Every level, outer to inner.
	pub fn All() -> [Level; Level::ALL.len()] {
		Level::ALL.try_into().unwrap()
	}
}

use super::LevelLevelEnum as Level;
