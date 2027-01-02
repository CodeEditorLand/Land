//! # Hosted::Derivation::Drift::RowSet::Actual_Digest: digest of the rows read from the store

impl super::Struct {
	/// Digest of the rows read from the store.
	pub fn Actual_Digest(&self) -> String { Self::Digest(&self.Actual) }
}
