//! # Composite::Foundation::Coordinate::Coordinate::Parse: Coordinate::Parse

/// Parse a slash-separated coordinate.
pub fn Fn(Text:&str) -> super::Struct {

	super::New::Fn(
		Text
			.split('/')
			.filter(|Each| !Each.is_empty())
			.map(ToString::to_string)
			.collect(),
	)
}
