//! # Composite::Structure::Level::Level::Name: Level::Name

impl Level {
	/// The level's name.
	pub fn Name(self) -> &'static str {
		self.As_Str()
	}
}

use super::LevelLevelEnum as Level;
