//! # Composite::Structure::Level::Level::Parse: Level::Parse

impl Level {

	/// Parse a level from its name.
	pub fn Parse(Name:&str) -> Option<Self> {
		Self::All().into_iter().find(|Each| Each.Name() == Name)
	}
}

use super::LevelLevelEnum as Level;

use crate::Vocabulary::Predicate::Compose::All::ComposeAll as All;
