//! # Hosted::ErrorTaxonomy::Message::Render_Message: fill one entry's default message template

/// Fill one entry's default message template; missing names stay verbatim.
pub fn Fn(
	Entry: &super::super::Entry::Struct,
	Values: &[(&str, &str)],
) -> String {
	super::Render_Template::Fn(Entry.Message, Values)
}
