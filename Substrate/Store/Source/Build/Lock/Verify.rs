//! # LibraryStore::Build::Lock::Verify: verify every `Lock` row against its variant's current freezes: a count or digest mismatch is an error naming the lock

/// Verify every `Lock` row against its variant's current freezes: a count or
/// digest mismatch is an error naming the lock.
pub fn Fn(Store: &std::path::Path) -> Result<(), String> {
	for Each in Read(Store)? {
		let Row = crate::Build::Freeze::For_Variant::Fn(Store, &Each.Variant)?;

		if Row.len() != Each.Count as usize {
			return Err(format!(
				"lock `{}` count {} != {} freeze(s)",
				Each.ID,
				Each.Count,
				Row.len()
			));
		}

		let Computed = crate::Build::Freeze::Set_Digest::Fn(&Row);

		if Computed != Each.Digest {
			return Err(format!(
				"lock `{}` digest is stale ({Computed})",
				Each.ID
			));
		}
	}

	Ok(())
}

use super::*;
