//! # Composite::Foundation::Coordinate::Coordinate::Parse: Coordinate::Parse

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

use super::CoordinateCoordinate as Coordinate;
