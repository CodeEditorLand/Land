//! # Hosted::ExtensionManifest::ContributionSection::Route: whether one classified section has typed rows

impl super::Enum {
	/// Whether a typed row family exists for this section.
	pub fn Route(self) -> ContributionSectionRoute {
		match self {
			Self::Commands
			| Self::Menus
			| Self::Keybindings
			| Self::Configuration
			| Self::ConfigurationDefaults
			| Self::Views
			| Self::ViewsContainers
			| Self::Languages
			| Self::Grammars
			| Self::Themes
			| Self::IconThemes
			| Self::ProductIconThemes => ContributionSectionRoute::Typed,

			_ => ContributionSectionRoute::Stock,
		}
	}
}

use super::super::ContributionSectionRoute::Enum as ContributionSectionRoute;
