//! # Hosted::ErrorTaxonomy::Entry::Into_Container: wrap one taxonomy row in its canonical Container row

impl super::Struct {
	/// Wraps this taxonomy row in one canonical Container row with its
	/// identity.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> super::Container::Type {
		super::Container::Type::From_Body(NoticeID.into(), *self)
	}
}
