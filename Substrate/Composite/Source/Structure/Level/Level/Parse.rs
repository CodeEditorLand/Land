//! # Composite::Structure::Level::Level::Parse: Level::Parse

impl Level {
	/// Parse a level from its name.
	pub fn Parse(Name: &str) -> Option<Self> {
		Self::From_Str(Name)
	}
}

use super::LevelLevelEnum as Level;
