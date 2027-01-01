//! # Graph::Structure::Attribute::Parse: Attribute::Parse

/// Parse an attribute row from its canonical line.
pub fn Fn(Text: &str) -> Option<super::Struct> {
	let Parts: Vec<&str> = Text.split('\t').collect();

	match Parts.as_slice() {
		["attr", Name, Value] => {
			let Out = super::New::Fn(Name, Value);

			super::Check::Fn(&Out).ok()?;

			Some(Out)
		},

		_ => None,
	}
}
