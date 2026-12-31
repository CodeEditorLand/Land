//! # Graph::Structure::Attribute::Parse: Attribute::Parse

impl Attribute {
	/// Parse an attribute from its canonical line.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.split('\t').collect();

		match Parts.as_slice() {
			["attr", Name, Value] => {
				let Out = Self::New(Name, Value);

				Out.Check().ok()?;

				Some(Out)
			},

			_ => None,
		}
	}
}

use super::StructureAttribute as Attribute;
