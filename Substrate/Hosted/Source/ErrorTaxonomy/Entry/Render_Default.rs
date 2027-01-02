//! # Hosted::ErrorTaxonomy::Entry::Render_Default: render one row's default message template

impl super::Struct {
	/// Render the default message template with `{Placeholder}` values.
	pub fn Render_Default(&self, Values: &[(&str, &str)]) -> String {
		super::super::Message::Render_Message::Fn(self, Values)
	}
}
