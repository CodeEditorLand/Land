//! # Hosted::Derivation::Drift::RowSet::Expected_Digest: digest of the expected fresh rows

impl super::Struct {
	/// Digest of the expected fresh rows.
	pub fn Expected_Digest(&self) -> String { Self::Digest(&self.Expected) }
}
