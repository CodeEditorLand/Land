//! # Composite::Vocabulary::Catalogue::Division::Name: Division::Name

impl Division {
	/// The division's name.
	pub fn Name(self) -> &'static str {
		self.As_Str()
	}
}

use super::CatalogueDivision as Division;
