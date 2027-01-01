//! # LibraryStore::Build::Generation::Effect::Apply::Stage: the single write stage the interpreter drives

/// The single write stage the interpreter drives.
pub trait ApplyStageTrait {
	/// Form and write `Bytes` at `At` under `Producer`; answer whether the
	/// file changed.
	///
	/// # Errors
	///
	/// Returns the stage's refusal (parse or write).
	fn Write(
		&self,

		At: &Path,

		Bytes: &[u8],

		Producer: &str,
	) -> Result<bool, String>;

	/// Form `Bytes` at `At` under `Producer` and compare with the file on disk
	/// without writing; answer whether the bytes differ.
	///
	/// # Errors
	///
	/// Returns the stage's refusal (parse or read).
	fn Changed(
		&self,

		At: &Path,

		Bytes: &[u8],

		Producer: &str,
	) -> Result<bool, String>;

	/// Remove `At`; answer whether it existed.
	///
	/// # Errors
	///
	/// Returns the stage's refusal.
	fn Delete(&self, At: &Path) -> Result<bool, String>;
}

use super::*;
