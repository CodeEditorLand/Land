//! # Hosted::ErrorTaxonomy::Entry::NLS_Key: stable NLS key for one row's default template

impl super::Struct {
	/// Stable NLS key for this row's default template.
	pub fn NLS_Key(&self) -> String {
		super::super::Catalog::NLS_Key::Fn(self.Code)
	}
}
