//! # Hosted::ErrorTaxonomy::Entry::Field_Names: field schema names for one row's default template

impl super::Struct {
	/// Field schema names for the default template.
	pub fn Field_Names(&self) -> Vec<&'static str> {
		super::super::Message::Field_Names::Fn(self)
	}
}
