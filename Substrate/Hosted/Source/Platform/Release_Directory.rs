//! # Hosted::Platform::Release_Directory: release directory handles before removal
//!
//! ## Contract
//!
//! - `Read(<Path>) -> io::Result<Vec<PathBuf>>`: reads every entry path into a
//!   vector and drops the `ReadDir` iterator before returning, so the OS
//!   directory handle is closed before the caller removes or renames `<Path>`.
//! - `Release(<Path>) -> io::Result<()>`: when the process current directory is
//!   `<Path>` or inside it (raw or canonical spelling), switches the current
//!   directory to `<Path>`'s parent (or the OS temporary directory when there
//!   is no parent); does nothing when the current directory is outside.
//! - `Remove(<Path>) -> io::Result<()>`: returns `Ok` when `<Path>` is already
//!   absent, releases the current directory first, then runs
//!   `std::fs::remove_dir_all` under `Retry_Lock::Fn` with `Is_Transient` and
//!   the default policy.
//!
//! ## Limits
//!
//! - Cannot close handles owned by other threads or processes; callers must
//!   drop their own open files before calling. `Release` mutates process-wide
//!   current-directory state, so concurrent readers of the current directory
//!   must coordinate with the caller.
//! - `Remove` removes a directory tree recursively and follows no symlink
//!   specially beyond `std::fs::remove_dir_all` semantics.

/// Reads entry paths and closes the directory handle before returning.
pub fn Read(At: &Path) -> std::io::Result<Vec<PathBuf>> {
	let mut Entries = Vec::new();

	let mut Listing = std::fs::read_dir(At)?;

	for Each in Listing.by_ref() {
		Entries.push(Each?.path());
	}

	drop(Listing);

	Ok(Entries)
}

/// Moves the process current directory out of `At` when it is inside.
pub fn Release(At: &Path) -> std::io::Result<()> {
	let Current = std::env::current_dir()?;

	if !Inside(&Current, At) {
		return Ok(());
	}

	let Outside = At
		.parent()
		.filter(|Each| !Each.as_os_str().is_empty())
		.map(Path::to_path_buf)
		.unwrap_or_else(std::env::temp_dir);

	std::env::set_current_dir(Outside)
}

/// Removes `At` and its contents, releasing the current directory and
/// retrying transient locks.
pub fn Remove(At: &Path) -> std::io::Result<()> {
	if !At.exists() {
		return Ok(());
	}

	Release(At)?;

	match super::Retry_Lock::Fn(
		|| std::fs::remove_dir_all(At),
		super::Retry_Lock::Is_Transient,
		super::Retry_Lock::Policy::default(),
	) {
		Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => Ok(()),

		Other => Other,
	}
}

/// Whether `Current` is `At` or below it, by raw or canonical spelling.
fn Inside(Current: &Path, At: &Path) -> bool {
	if Current.starts_with(At) {
		return true;
	}

	let Real_Current = crate::File::Reads::Canonical::Fn(Current);

	let Real_At = crate::File::Reads::Canonical::Fn(At);

	!Real_At.as_os_str().is_empty() && Real_Current.starts_with(&Real_At)
}

use std::path::{Path, PathBuf};
