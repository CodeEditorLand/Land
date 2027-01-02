//! # Hosted::ErrorTaxonomy::Message::Field_Required: whether a template requires one field name

/// Whether a template requires one field name.
pub fn Fn(Template: &str, Name: &str) -> bool {
	Template.contains(&format!("{{{Name}}}"))
}
