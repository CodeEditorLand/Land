//! # Composite::Foundation::Coordinate::Coordinate: Coordinate

/// One address in Composite's three-address model.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CoordinateCoordinate {
	/// Path segments from the root to the addressed material.
	pub Segments:Vec<String>,
}

pub mod Depth;

pub mod Digest;

pub mod Equals;

pub mod Is_Empty;

pub mod Is_Root;

pub mod Join;

pub mod Len;

pub mod New;

pub mod Parent;

pub mod Parse;

pub mod Starts_With;

pub mod Text;

pub mod Validate;
