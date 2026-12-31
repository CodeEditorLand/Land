//! # Graph::Structure::Attribute::New: Attribute::New

impl Attribute {
	/// Build one attribute.
	pub fn New(Name:&str, Value:&str) -> Self {
		Self { Name:Name.to_string(), Value:Value.to_string() }
	}
}

use super::StructureAttribute as Attribute;
