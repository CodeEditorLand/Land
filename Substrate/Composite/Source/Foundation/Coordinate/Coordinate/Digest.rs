//! # Composite::Foundation::Coordinate::Coordinate::Digest: Coordinate::Digest

impl Coordinate {
	/// The coordinate's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::SealDigest {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}

use super::CoordinateCoordinate as Coordinate;
use crate::Foundation::Seal::{
	Digest::SealDigest as Digest,
	Digest_Of::Fn as Digest_Of,
};
