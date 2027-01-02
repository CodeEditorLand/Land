//! # Hosted::ErrorTaxonomy::Message::Field_Names: field schema names for one entry

/// Field schema names for one entry: the default template's placeholders in
/// first-seen order.
pub fn Fn(Entry: &super::super::Entry::Struct) -> Vec<&'static str> {
	super::Template_Placeholders::Fn(Entry.Message)
}
