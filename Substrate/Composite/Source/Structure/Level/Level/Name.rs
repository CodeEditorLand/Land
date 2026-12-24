//! # Composite::Structure::Level::Level::Name: Level::Name

use super::Enum as Level;

impl Level {
	/// The level's name.
	pub fn Name(self) -> &'static str {
		match self {
			Level::Products => "Products",

			Level::Application => "Application",

			Level::Orchestration => "Orchestration",

			Level::Assemblies => "Assemblies",

			Level::Composite => "Composite",
		}
	}
}
