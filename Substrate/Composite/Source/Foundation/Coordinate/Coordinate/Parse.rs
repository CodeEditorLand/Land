//! # Composite::Foundation::Coordinate::Coordinate::Parse: Coordinate::Parse

use super::Struct as Coordinate;

impl Coordinate {
	/// Parse a slash-separated coordinate.
	pub fn Parse(Text:&str) -> Self {
		Self {
			Segments:Text
				.split('/')
				.filter(|Each| !Each.is_empty())
				.map(ToString::to_string)
				.collect(),
		}
	}
}
