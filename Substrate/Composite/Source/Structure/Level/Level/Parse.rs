//! # Composite::Structure::Level::Level::Parse: Level::Parse

use super::Enum as Level;
use crate::Vocabulary::Predicate::Compose::All::Struct as All;

impl Level {
	/// Parse a level from its name.
	pub fn Parse(Name:&str) -> Option<Self> {
		Self::All().into_iter().find(|Each| Each.Name() == Name)
	}
}
