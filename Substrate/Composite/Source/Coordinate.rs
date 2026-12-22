//! # Composite::Coordinate: structural, parametric and operational coordinates
//!
//! ## Contract
//!
//! - `Coordinate` is one address in Composite's three-address model; `Parse`
//!   splits on `/` and drops empty segments; `Validate` refuses an empty or
//!   non-canonical segment; `Digest` hashes the canonical text.
//!
//! ## Limits
//!
//! - Pure value type; no I/O.

/// One address in Composite's three-address model.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Coordinate {

	/// Path segments from the root to the addressed material.
	pub Segments:Vec<String>,
}

impl Coordinate {

	/// Whether two coordinates share the same path.
	pub fn Equals(&self, Other:&Coordinate) -> bool {
		self.Segments == Other.Segments
	}

	/// Number of path segments.
	pub fn Len(&self) -> usize { self.Segments.len() }

	/// Whether the coordinate is the root.
	pub fn Is_Root(&self) -> bool { self.Segments.is_empty() }

	/// The coordinate's stable digest over its text form.
	pub fn Digest(&self) -> crate::Seal::Digest {
		crate::Seal::Digest_Of(&self.Text())
	}

	/// Build a coordinate from segments.
	pub fn New(Segments:Vec<String>) -> Self { Self { Segments } }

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

	/// Render the coordinate as slash-separated text.
	pub fn Text(&self) -> String { self.Segments.join("/") }

	/// Number of segments.
	pub fn Depth(&self) -> usize { self.Segments.len() }

	/// Whether the coordinate addresses nothing.
	pub fn Is_Empty(&self) -> bool { self.Segments.is_empty() }

	/// A child coordinate with one segment appended.
	pub fn Join(&self, Segment:&str) -> Self {
		let mut Segments = self.Segments.clone();

		Segments.push(Segment.to_string());

		Self { Segments }
	}

	/// The parent coordinate, or `None` for the root.
	pub fn Parent(&self) -> Option<Self> {
		if self.Segments.len() <= 1 {
			return None;
		}

		Some(Self {
			Segments:self.Segments[..self.Segments.len() - 1].to_vec(),
		})
	}

	/// Whether this coordinate begins with every segment of a prefix.
	pub fn Starts_With(&self, Prefix:&Coordinate) -> bool {
		self.Segments.len() >= Prefix.Segments.len()

			&& Prefix
				.Segments
				.iter()
				.zip(self.Segments.iter())
				.all(|(Left, Right)| Left == Right)
	}

	/// Check that no segment is empty or contains a slash or line break.
	pub fn Validate(&self) -> Result<(), String> {
		for Segment in &self.Segments {
			if Segment.is_empty() {
				return Err(String::from(
					"materia coordinate has an empty segment",
				));
			}

			if Segment.contains('/') {
				return Err(format!(
					"materia coordinate segment `{Segment}` contains a \
					 slash"
				));
			}

			if !Evidential::Single_Line(Segment) {
				return Err(format!(
					"materia coordinate segment `{Segment}` contains a \
					 line break or tab"
				));
			}
		}

		Ok(())
	}
}
