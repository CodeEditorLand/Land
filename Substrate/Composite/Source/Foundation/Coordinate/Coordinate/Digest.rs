//! # Composite::Foundation::Coordinate::Coordinate::Digest: Coordinate::Digest

/// The coordinate's stable digest over its text form.
pub fn Fn(
	Coordinate: &super::Struct,
) -> crate::Foundation::Seal::Digest::SealDigest {
	crate::Foundation::Seal::Digest_Of::Fn(&super::Text::Fn(Coordinate))
}
