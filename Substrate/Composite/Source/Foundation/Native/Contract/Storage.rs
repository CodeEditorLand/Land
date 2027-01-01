//! # Composite::Foundation::Native::Contract::Storage: Storage

/// Storage supplied by the host.
pub trait ContractStorage {
	/// Read one path.
	fn Read(&self, Path: &str) -> Result<Vec<u8>, String>;

	/// Write one path.
	fn Write(&self, Path: &str, Bytes: &[u8]) -> Result<(), String>;
}
