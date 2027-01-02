//! # Hosted::ErrorTaxonomy::Entry::Log_Tag: structured log tag for one row

impl super::Struct {
	/// Structured log tag for this row.
	pub fn Log_Tag(&self) -> &'static str {
		super::super::Catalog::Log_Tag::Fn(self.Code)
	}
}
