//! # Hosted::Derivation::Drift::Test::Memory_Cache::Count: number of recorded passing identities

impl super::Struct {
	/// Number of recorded passing identities.
	pub(in super::super) fn Count(&self) -> usize {
		self.Passes.lock().expect("cache lock").len()
	}
}
