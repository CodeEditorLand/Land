//! # Hosted::Derivation::Drift::Test::Memory_Cache::New: build one empty memory cache

impl super::Struct {
	/// Build one empty memory cache.
	pub(in super::super) fn New() -> Self {
		Self { Passes: std::sync::Mutex::new(Vec::new()) }
	}
}
